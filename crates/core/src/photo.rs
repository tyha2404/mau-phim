//! Đọc ảnh CR2 và JPEG thành điểm ảnh RGB tuyến tính.

use std::{
    fs,
    io::{BufReader, Cursor},
    panic,
    path::Path,
};

use image::RgbImage;
use rawler::{
    decoders::RawDecodeParams,
    imgop::{
        develop::{Intermediate, ProcessingStep, RawDevelop},
        xyz::Illuminant,
    },
    rawsource::RawSource,
};
use rayon::prelude::*;

use crate::{
    Error, Result,
    colours::{self, Match},
    develop,
    focus::{self, Focus},
    lens::{self, Done, Fix, Help},
};

/// Ảnh đã đọc: sRGB tuyến tính, đã xoay đúng chiều.
#[derive(Clone)]
pub struct Photo {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<[f32; 3]>,
    /// Độ sáng gốc: 1 với JPEG, và với RAW là mức làm ảnh sáng như JPEG máy tự tạo.
    pub gain: f32,
    /// Cách sửa ống kính cho ảnh này. Ảnh đã nắn thì không còn, để không nắn hai lần.
    pub lens: Option<Fix>,
    /// Cách đưa màu RAW về màu như máy ảnh; `None` với JPEG, hoặc khi không học được.
    pub colours: Option<Match>,
}

pub fn is_raw(path: &Path) -> bool {
    has_extension(path, &["cr2"])
}

pub fn is_jpeg(path: &Path) -> bool {
    has_extension(path, &["jpg", "jpeg"])
}

fn has_extension(path: &Path, names: &[&str]) -> bool {
    path.extension().is_some_and(|e| names.iter().any(|name| e.eq_ignore_ascii_case(name)))
}

pub fn open(path: &Path) -> Result<Photo> {
    let data = fs::read(path)?;
    let exif = read_exif(&data);
    let (turn, info) = (orientation(exif.as_ref()), info_of(exif.as_ref()));
    let raw = is_raw(path);
    let mut photo = if raw { read_raw(data)? } else { read_jpeg(&data)? };
    photo.lens = lens::find(&info, (photo.width, photo.height), raw).0;
    Ok(photo.turned(turn))
}

/// Ảnh nhỏ với cạnh dài `long_edge`. Với RAW thì lấy JPEG máy ảnh lưu trong file, nên nhanh.
/// Thu nhỏ ngay khi còn 8 bit: đổi cả ảnh 24 MP sang số thực tốn 288 MB cho mỗi ảnh trong dải.
/// Trả kèm bề rộng và bề cao của ảnh trước khi thu nhỏ, đã đúng chiều.
pub fn open_small(path: &Path, long_edge: u32) -> Result<(Photo, (usize, usize))> {
    let data = fs::read(path)?;
    let exif = read_exif(&data);
    let (turn, info) = (orientation(exif.as_ref()), info_of(exif.as_ref()));
    let image = if is_raw(path) { read_camera_jpeg(data)? } else { decode_jpeg(&data)? };
    let small = develop::shrink(&image, long_edge);
    let (width, height) = (image.width() as usize, image.height() as usize);
    drop(image);
    let whole = if turn >= 5 { (height, width) } else { (width, height) };
    // JPEG trong file RAW cũng do máy dựng, nên phần máy đã sửa được ghi như ở ảnh JPEG.
    let lens = lens::find(&info, whole, false).0;
    Ok((Photo { lens, ..from_image(&small) }.turned(turn), whole))
}

/// Ảnh như máy ảnh đã ghi, chưa xoay, và nó có phải ảnh dọc không. Với RAW là JPEG cất trong file.
pub fn open_shown(path: &Path) -> Result<(RgbImage, bool)> {
    let data = fs::read(path)?;
    let turned = orientation(read_exif(&data).as_ref()) >= 5;
    let image = if is_raw(path) { read_camera_jpeg(data)? } else { decode_jpeg(&data)? };
    let tall = (image.height() > image.width()) != turned;
    Ok((image, tall))
}

fn read_camera_jpeg(data: Vec<u8>) -> Result<RgbImage> {
    let find = move || {
        let source = RawSource::new_from_slice(&data);
        let image = rawler::get_decoder(&source)
            .and_then(|decoder| decoder.preview_image(&source, &RawDecodeParams::default()))
            .map_err(|e| Error::Unreadable(e.to_string()))?;
        image.map(|i| i.into_rgb8()).ok_or_else(|| Error::Unreadable("no preview in this file".into()))
    };
    panic::catch_unwind(find).unwrap_or_else(|_| Err(Error::Unreadable("rawler stopped on this file".into())))
}

fn read_jpeg(data: &[u8]) -> Result<Photo> {
    Ok(from_image(&decode_jpeg(data)?))
}

fn decode_jpeg(data: &[u8]) -> Result<RgbImage> {
    Ok(image::load_from_memory(data).map_err(|e| Error::Unreadable(e.to_string()))?.into_rgb8())
}

fn from_image(image: &RgbImage) -> Photo {
    let linear: Vec<f32> = (0..=255).map(|v| develop::decode(v as f32 / 255.0)).collect();
    let pixels = image.as_raw().par_chunks_exact(3).map(|p| [0, 1, 2].map(|c| linear[p[c] as usize])).collect();
    Photo {
        width: image.width() as usize,
        height: image.height() as usize,
        pixels,
        gain: 1.0,
        lens: None,
        colours: None,
    }
}

fn read_raw(data: Vec<u8>) -> Result<Photo> {
    // rawler có thể dừng đột ngột khi file hỏng: coi đó cũng là file không đọc được.
    panic::catch_unwind(move || decode_raw(data))
        .unwrap_or_else(|_| Err(Error::Unreadable("rawler stopped on this file".into())))
}

/// File CR2 có đủ mọi khối dữ liệu mà nó khai báo không. rawler không báo khi file bị chép dở.
fn is_whole(data: &[u8]) -> bool {
    let u16_at = |at: usize| Some(u16::from_le_bytes(data.get(at..at + 2)?.try_into().ok()?) as usize);
    let u32_at = |at: usize| Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?) as usize);
    let walk = || {
        let mut ifd = u32_at(4)?;
        for _ in 0..8 {
            if ifd == 0 {
                break;
            }
            let (mut start, mut length) = (0, 0);
            let count = u16_at(ifd)?;
            for entry in (0..count).map(|i| ifd + 2 + 12 * i) {
                match u16_at(entry)? {
                    0x0111 | 0x0201 => start = u32_at(entry + 8)?,
                    0x0117 | 0x0202 => length = u32_at(entry + 8)?,
                    _ => {}
                }
            }
            data.get(start..start + length)?;
            ifd = u32_at(ifd + 2 + 12 * count)?;
        }
        Some(())
    };
    walk().is_some()
}

fn decode_raw(data: Vec<u8>) -> Result<Photo> {
    if !is_whole(&data) {
        return Err(Error::Unreadable("the file is incomplete".into()));
    }
    let unreadable = |e: rawler::RawlerError| Error::Unreadable(e.to_string());
    let source = RawSource::new_from_slice(&data);
    let decoder = rawler::get_decoder(&source).map_err(unreadable)?;
    let params = RawDecodeParams::default();
    let raw = decoder.raw_image(&source, &params, false).map_err(unreadable)?;
    let camera = decoder.preview_image(&source, &params).map_err(unreadable)?;

    use ProcessingStep::*;
    let steps = [Rescale, Demosaic, CropActiveArea, CropDefault];
    let Intermediate::ThreeColor(sensor) =
        RawDevelop::new_with(&steps).develop_intermediate(&raw).map_err(unreadable)?
    else {
        return Err(Error::Unreadable("not an RGB sensor".into()));
    };
    let matrix = raw
        .color_matrix_find_first([Illuminant::D65])
        .filter(|(_, m)| m.len() == 9)
        .ok_or_else(|| Error::Unreadable("no colour matrix for this camera".into()))?
        .1;
    let to_srgb = camera_to_srgb(&matrix);
    let [r, g, b, _] = raw.wb_coeffs;
    let wb = if r.is_finite() && g > 0.0 && b.is_finite() { [r / g, 1.0, b / g] } else { [1.0; 3] };

    let size = sensor.dim();
    let pixels: Vec<[f32; 3]> = sensor
        .data
        .par_iter()
        .map(|&p| {
            let c = balance(p, wb);
            to_srgb.map(|row| (row[0] * c[0] + row[1] * c[1] + row[2] * c[2]).clamp(0.0, 1.0))
        })
        .collect();
    let camera = camera.map(|jpeg| jpeg.into_rgb8());
    let gain = camera.as_ref().map_or(2.0, |jpeg| develop::gain_to_match(median(&pixels), median_of(jpeg)));
    let colours = camera.and_then(|jpeg| Match::learn(&colours::pairs(&pixels, size.w, size.h, &jpeg), gain));
    Ok(Photo { width: size.w, height: size.h, pixels, gain, lens: None, colours })
}

/// Cân bằng trắng cho một điểm ảnh của cảm biến (0..1). Kênh nào đã bão hoà thì không còn tin được,
/// nên mọi kênh dừng ở cùng một mức: vùng cháy sáng ra trắng, không ám hồng.
fn balance(sensor: [f32; 3], wb: [f32; 3]) -> [f32; 3] {
    [0, 1, 2].map(|c| (sensor[c] * wb[c]).clamp(0.0, 1.0))
}

const SRGB_TO_XYZ: [[f32; 3]; 3] =
    [[0.4124564, 0.3575761, 0.1804375], [0.2126729, 0.7151522, 0.072175], [0.0193339, 0.119192, 0.9503041]];

/// Từ màu của cảm biến (đã cân bằng trắng) sang sRGB tuyến tính, giữ nguyên màu xám.
fn camera_to_srgb(xyz_to_camera: &[f32]) -> [[f32; 3]; 3] {
    let mut m = [[0.0; 3]; 3];
    for (i, row) in m.iter_mut().enumerate() {
        for (j, cell) in row.iter_mut().enumerate() {
            *cell = (0..3).map(|k| xyz_to_camera[i * 3 + k] * SRGB_TO_XYZ[k][j]).sum();
        }
        let sum: f32 = row.iter().sum();
        row.iter_mut().for_each(|cell| *cell /= sum);
    }
    invert(m)
}

fn invert(m: [[f32; 3]; 3]) -> [[f32; 3]; 3] {
    let minor = |r: usize, c: usize| {
        let (r1, r2, c1, c2) = ((r + 1) % 3, (r + 2) % 3, (c + 1) % 3, (c + 2) % 3);
        m[r1][c1] * m[r2][c2] - m[r1][c2] * m[r2][c1]
    };
    let det: f32 = (0..3).map(|c| m[0][c] * minor(0, c)).sum();
    [0, 1, 2].map(|r| [0, 1, 2].map(|c| minor(c, r) / det))
}

fn median(pixels: &[[f32; 3]]) -> f32 {
    let mut all: Vec<f32> = pixels.iter().step_by(23).map(|&p| develop::luma(p)).collect();
    if all.is_empty() {
        return 0.0;
    }
    let middle = all.len() / 2;
    *all.select_nth_unstable_by(middle, f32::total_cmp).1
}

fn median_of(image: &RgbImage) -> f32 {
    let pixels: Vec<[f32; 3]> =
        image.pixels().step_by(23).map(|p| p.0.map(|v| develop::decode(v as f32 / 255.0))).collect();
    median(&pixels)
}

/// Thông tin chụp để hiện cạnh ảnh; thiếu gì thì để trống.
#[derive(Default)]
pub struct Info {
    pub camera: Option<String>,
    pub lens: Option<String>,
    pub taken: Option<String>,
    pub shot: Shot,
    /// Phần ống kính mà máy đã sửa trong ảnh JPEG; `None` khi ảnh không ghi.
    pub done: Option<Done>,
    /// Vùng máy đã lấy nét.
    pub focus: Option<Focus>,
}

/// Máy đã đặt thế nào khi chụp.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shot {
    /// Giây.
    pub shutter: Option<f32>,
    pub aperture: Option<f32>,
    pub iso: Option<u32>,
    /// Milimét, như ghi trên ống kính.
    pub focal: Option<f32>,
}

pub fn info(path: &Path) -> Info {
    let file = fs::File::open(path).ok();
    info_of(file.and_then(|file| exif::Reader::new().read_from_container(&mut BufReader::new(file)).ok()).as_ref())
}

/// Ảnh ở `path`, cỡ `width`×`height`, sửa ống kính được không.
pub fn lens_help(path: &Path, width: usize, height: usize) -> Help {
    lens::find(&info(path), (width, height), is_raw(path)).1
}

fn read_exif(data: &[u8]) -> Option<exif::Exif> {
    exif::Reader::new().read_from_container(&mut Cursor::new(data)).ok()
}

fn info_of(read: Option<&exif::Exif>) -> Info {
    let Some(read) = read else { return Info::default() };
    let text = |tag| {
        let shown = read.get_field(tag, exif::In::PRIMARY)?.display_value().to_string();
        let shown = shown.trim_matches(['"', ' ']);
        (!shown.is_empty()).then(|| shown.to_string())
    };
    // Máy ghi 0 khi không biết, như với ống kính gắn qua ngàm chuyển.
    let number = |tag| match &read.get_field(tag, exif::In::PRIMARY)?.value {
        exif::Value::Rational(values) => values.first().map(|v| v.to_f32()).filter(|v| v.is_finite() && *v > 0.0),
        _ => None,
    };
    let iso = read.get_field(exif::Tag::PhotographicSensitivity, exif::In::PRIMARY);
    let camera = text(exif::Tag::Model);
    let note = match read.get_field(exif::Tag::MakerNote, exif::In::PRIMARY).map(|field| &field.value) {
        Some(exif::Value::Undefined(_, at)) => Some(*at as usize),
        _ => None,
    };
    Info {
        camera: camera.clone(),
        lens: text(exif::Tag::LensModel),
        taken: text(exif::Tag::DateTimeOriginal),
        shot: Shot {
            shutter: number(exif::Tag::ExposureTime),
            aperture: number(exif::Tag::FNumber),
            iso: iso.and_then(|field| field.value.get_uint(0)).filter(|iso| *iso > 0),
            focal: number(exif::Tag::FocalLength),
        },
        done: note.and_then(|at| lens::read_done(read.buf(), at)),
        focus: note.and_then(|at| focus::read(read.buf(), at, camera.as_deref())),
    }
}

/// Thẻ hướng EXIF (1..8); không có hoặc không đọc được thì coi như ảnh đã đúng chiều.
fn orientation(read: Option<&exif::Exif>) -> u32 {
    read.and_then(|e| e.get_field(exif::Tag::Orientation, exif::In::PRIMARY)?.value.get_uint(0)).unwrap_or(1)
}

impl Photo {
    /// Bản nháp nhỏ để kéo thanh cho nhanh. Ảnh để xem kỹ thì dùng `develop::preview`.
    pub fn shrink(&self, long_edge: usize) -> Self {
        let step = self.width.max(self.height).div_ceil(long_edge);
        if step <= 1 {
            return self.clone();
        }
        let (width, height) = ((self.width / step).max(1), (self.height / step).max(1));
        let mut pixels = vec![[0.0; 3]; width * height];
        pixels.par_chunks_exact_mut(width).enumerate().for_each(|(y, row)| {
            for (x, pixel) in row.iter_mut().enumerate() {
                let (mut sum, mut count) = ([0.0; 3], 0.0);
                for line in self.pixels.chunks_exact(self.width).skip(y * step).take(step) {
                    for source in line.iter().skip(x * step).take(step) {
                        // Căn bậc hai gần với độ sáng mắt thấy, nên vùng tối nhiều nhiễu không bị sáng lên.
                        (0..3).for_each(|c| sum[c] += source[c].sqrt());
                        count += 1.0;
                    }
                }
                *pixel = sum.map(|v: f32| (v / count).powi(2));
            }
        });
        Self { width, height, pixels, gain: self.gain, lens: self.lens, colours: self.colours }
    }

    fn turned(self, orientation: u32) -> Self {
        let (w, h) = (self.width, self.height);
        let (width, height) = if orientation >= 5 { (h, w) } else { (w, h) };
        let from: fn(usize, usize, usize, usize) -> (usize, usize) = match orientation {
            2 => |x, y, w, _| (w - 1 - x, y),
            3 => |x, y, w, h| (w - 1 - x, h - 1 - y),
            4 => |x, y, _, h| (x, h - 1 - y),
            5 => |x, y, _, _| (y, x),
            6 => |x, y, _, h| (y, h - 1 - x),
            7 => |x, y, w, h| (w - 1 - y, h - 1 - x),
            8 => |x, y, w, _| (w - 1 - y, x),
            _ => return self,
        };
        let mut pixels = vec![[0.0; 3]; w * h];
        pixels.par_chunks_exact_mut(width).enumerate().for_each(|(y, row)| {
            for (x, pixel) in row.iter_mut().enumerate() {
                let (sx, sy) = from(x, y, w, h);
                *pixel = self.pixels[sy * w + sx];
            }
        });
        Self { width, height, pixels, gain: self.gain, lens: self.lens, colours: self.colours }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const M3: [f32; 3] = [1.394, 1.0, 2.611];

    #[test]
    fn clipped_light_is_neutral() {
        for sensor in [[1.0, 1.0, 1.0], [0.8, 1.0, 0.5]] {
            let [r, g, b] = balance(sensor, M3);
            assert_eq!((r, g, b), (1.0, 1.0, 1.0), "{sensor:?}");
        }
        let grey = balance([0.2 / M3[0], 0.2, 0.2 / M3[2]], M3);
        assert!(grey.iter().all(|c| (c - 0.2).abs() < 1e-5), "màu thường không bị đổi: {grey:?}");
    }
}
