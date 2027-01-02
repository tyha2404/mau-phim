//! Ảnh thử như Canon EOS M3 với lens 15-45mm ghi ra: có thông tin chụp, và bị méo.
//!
//! Độ méo được viết lại ở đây, không dùng code của app, để hai bên kiểm nhau.
#![allow(dead_code)]

use std::{fs, path::Path};

use image::{Rgb, RgbImage};

pub const LENS: &str = "EF-M15-45mm f/3.5-6.3 IS STM";
/// Ảnh JPEG nhỏ nhất mà M3 ghi ra, nên test chạy nhanh.
pub const SMALL: (u32, u32) = (720, 480);
/// Như cả 190 ảnh mẫu: máy đã sửa tối góc và viền màu, chưa sửa méo.
pub const USUAL: Option<[i32; 3]> = Some([1, 1, 0]);

#[derive(Clone, Copy)]
pub struct Shot {
    pub lens: &'static str,
    pub focal: u32,
    /// Phần mười.
    pub aperture: u32,
    /// Máy đã sửa tối góc, viền màu, méo. `None` là không ghi gì.
    pub done: Option<[i32; 3]>,
    pub orientation: u32,
    /// Vùng máy lấy nét: cỡ ảnh, rồi (x, y, rộng, cao) tính từ tâm, y dương hướng xuống.
    pub focus: Option<((u32, u32), [i32; 4])>,
}

impl Default for Shot {
    fn default() -> Self {
        Self { lens: LENS, focal: 15, aperture: 35, done: USUAL, orientation: 1, focus: None }
    }
}

struct Entry {
    tag: u16,
    kind: u16,
    count: u32,
    data: Vec<u8>,
}

fn ascii(tag: u16, text: &str) -> Entry {
    let data = [text.as_bytes(), b"\0"].concat();
    Entry { tag, kind: 2, count: data.len() as u32, data }
}

fn ratio(tag: u16, top: u32, bottom: u32) -> Entry {
    Entry { tag, kind: 5, count: 1, data: [top.to_le_bytes(), bottom.to_le_bytes()].concat() }
}

/// Một IFD nằm ở `at`; phần dài hơn 4 byte nằm ngay sau nó.
fn ifd(at: usize, entries: &[Entry]) -> Vec<u8> {
    let mut rest = at + 2 + entries.len() * 12 + 4;
    let (mut head, mut tail) = ((entries.len() as u16).to_le_bytes().to_vec(), Vec::new());
    for entry in entries {
        head.extend(entry.tag.to_le_bytes());
        head.extend(entry.kind.to_le_bytes());
        head.extend(entry.count.to_le_bytes());
        if entry.data.len() <= 4 {
            head.extend(entry.data.iter().copied().chain([0; 4]).take(4));
        } else {
            head.extend((rest as u32).to_le_bytes());
            rest += entry.data.len();
            tail.extend(&entry.data);
        }
    }
    head.extend([0; 4]);
    [head, tail].concat()
}

/// AFInfo3 với một điểm lấy nét đã khoá.
fn af_info(((width, height), [x, y, w, h]): ((u32, u32), [i32; 4])) -> Entry {
    let (width, height) = (width as i32, height as i32);
    let mut values = [0, 2, 1, 1, width, height, width, height, w, h, x, y, 1, 0];
    values[0] = values.len() as i32 * 2;
    let data = values.iter().flat_map(|v| (*v as i16).to_le_bytes()).collect();
    Entry { tag: 0x3c, kind: 3, count: values.len() as u32, data }
}

/// Khối EXIF của một ảnh.
pub fn tiff(shot: &Shot) -> Vec<u8> {
    let first = |exif: usize| {
        let long = |tag, value: u32| Entry { tag, kind: 4, count: 1, data: value.to_le_bytes().to_vec() };
        let turn = Entry { tag: 0x0112, kind: 3, count: 1, data: (shot.orientation as u16).to_le_bytes().to_vec() };
        ifd(8, &[ascii(0x0110, "Canon EOS M3"), turn, long(0x8769, exif as u32)])
    };
    let exif = 8 + first(0).len();
    let entries = |note: Vec<u8>| {
        let note = Entry { tag: 0x927c, kind: 7, count: note.len() as u32, data: note };
        let mut entries = vec![ratio(0x829d, shot.aperture, 10), ratio(0x920a, shot.focal, 1)];
        entries.extend((shot.done.is_some() || shot.focus.is_some()).then_some(note));
        entries.push(ascii(0xa434, shot.lens));
        entries
    };
    let note = |at: usize| {
        let [corners, fringe, bend] = shot.done.unwrap_or_default();
        let data = [32, 0, 1, 0, 1, corners, fringe, bend].iter().flat_map(|v: &i32| v.to_le_bytes()).collect();
        let mut entries = vec![];
        entries.extend(shot.done.map(|_| Entry { tag: 0x4016, kind: 9, count: 8, data }));
        entries.extend(shot.focus.map(af_info));
        ifd(at, &entries)
    };
    // Vị trí trong MakerNote tính từ đầu khối TIFF: sau IFD và hai phân số.
    let at = exif + 2 + entries(Vec::new()).len() * 12 + 4 + 16;
    [b"II*\0\x08\0\0\0".to_vec(), first(exif), ifd(exif, &entries(note(at)))].concat()
}

pub fn write(path: &Path, image: &RgbImage, shot: &Shot) {
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 95).encode_image(image).unwrap();
    let tiff = tiff(shot);
    let size = (tiff.len() as u16 + 8).to_be_bytes();
    fs::write(path, [&jpeg[..2], b"\xff\xe1", &size, b"Exif\0\0", &tiff, &jpeg[2..]].concat()).unwrap();
}

/// Méo của lens (a, b, c), chép tay từ Lensfun.
pub fn bend(focal: u32) -> [f64; 3] {
    match focal {
        15 => [0.035139, -0.115139, 0.078461],
        45 => [-0.005422, 0.019679, -0.035102],
        _ => panic!("chưa chép số của {focal}mm"),
    }
}

/// Chỗ thật của một điểm trên ảnh bị méo; đơn vị là nửa cạnh ngắn, gốc ở tâm.
pub fn unbent([x, y]: [f64; 2], [a, b, c]: [f64; 3]) -> [f64; 2] {
    let seen = x.hypot(y);
    if seen < 1e-9 {
        return [x, y];
    }
    let bent = |r: f64| a * r.powi(4) + b * r.powi(3) + c * r * r + (1.0 - a - b - c) * r;
    let (mut low, mut high) = (0.0, 3.0);
    for _ in 0..40 {
        let middle = (low + high) / 2.0;
        if bent(middle) < seen { low = middle } else { high = middle }
    }
    [x * low / seen, y * low / seen]
}

/// Ảnh của `scene` như lens nhìn thấy.
pub fn seen((width, height): (u32, u32), focal: u32, scene: impl Fn([f64; 2]) -> [u8; 3]) -> RgbImage {
    let half = width.min(height) as f64 / 2.0;
    let place = |v: u32, side: u32| (v as f64 - (side as f64 - 1.0) / 2.0) / half;
    RgbImage::from_fn(width, height, |x, y| Rgb(scene(unbent([place(x, width), place(y, height)], bend(focal)))))
}

/// Lưới đen trên nền sáng, mỗi ô bằng một phần tư nửa cạnh ngắn.
pub fn grid([x, y]: [f64; 2]) -> [u8; 3] {
    let away = |v: f64| ((v * 4.0).round() / 4.0 - v).abs();
    let ink = (1.0 - (away(x).min(away(y)) / 0.012).powi(2)).max(0.0);
    [(210.0 - 170.0 * ink) as u8; 3]
}

/// Đường ngang thứ ba tính từ tâm lên cong bao nhiêu, theo phần của bề rộng ảnh.
pub fn wobble(image: &RgbImage) -> f64 {
    let (width, height) = image.dimensions();
    let (middle, reach) = (height as f64 / 8.0, height as f64 * 0.045);
    let cell = height as f64 / 8.0;
    let mut found = Vec::new();
    for x in width / 25..width * 24 / 25 {
        // Bỏ các cột nằm trên đường dọc.
        let across = (x as f64 - width as f64 / 2.0) / cell;
        if (across - across.round()).abs() < 0.3 {
            continue;
        }
        let (mut sum, mut weight) = (0.0, 0.0);
        for y in (middle - reach) as u32..=(middle + reach) as u32 {
            let ink = (190.0 - image.get_pixel(x, y).0[1] as f64).max(0.0);
            sum += ink * y as f64;
            weight += ink;
        }
        found.push(if weight > 0.0 { sum / weight } else { 0.0 });
    }
    let (low, high) = found.iter().fold((f64::MAX, f64::MIN), |(low, high), v| (low.min(*v), high.max(*v)));
    (high - low) / width as f64
}

/// Bản sao của một file CR2 với tên lens, tiêu cự và khẩu độ khác. IFD mới nằm ở cuối file.
pub fn write_raw(from: &Path, to: &Path, shot: &Shot) {
    let mut data = fs::read(from).expect("chạy scripts/fetch-sample.sh");
    let u16_at = |data: &[u8], at: usize| u16::from_le_bytes(data[at..at + 2].try_into().unwrap()) as usize;
    let u32_at = |data: &[u8], at: usize| u32::from_le_bytes(data[at..at + 4].try_into().unwrap()) as usize;
    let first = u32_at(&data, 4);
    let link = (0..u16_at(&data, first)).map(|i| first + 2 + 12 * i).find(|&at| u16_at(&data, at) == 0x8769).unwrap();
    let old = u32_at(&data, link + 8);
    let mut entries: Vec<Vec<u8>> =
        (0..u16_at(&data, old)).map(|i| data[old + 2 + 12 * i..old + 14 + 12 * i].to_vec()).collect();
    for new in [ratio(0x829d, shot.aperture, 10), ratio(0x920a, shot.focal, 1), ascii(0xa434, shot.lens)] {
        entries.retain(|entry| u16_at(entry, 0) != new.tag as usize);
        let at = data.len() as u32;
        data.extend(&new.data);
        data.resize(data.len().next_multiple_of(2), 0);
        let head = [&new.tag.to_le_bytes()[..], &new.kind.to_le_bytes(), &new.count.to_le_bytes(), &at.to_le_bytes()];
        entries.push(head.concat());
    }
    entries.sort_by_key(|entry| u16_at(entry, 0));
    let at = data.len() as u32;
    data[link + 8..link + 12].copy_from_slice(&at.to_le_bytes());
    data.extend((entries.len() as u16).to_le_bytes());
    data.extend(entries.concat());
    data.extend([0; 4]);
    fs::write(to, data).unwrap();
}

/// Phần ánh sáng còn lại ở 15mm f/3.5, chép tay từ Lensfun; `at` tính như `unbent`.
pub fn dimmed([x, y]: [f64; 2]) -> f64 {
    let r2 = (x * x + y * y) / 3.25;
    1.0 - 0.6962 * r2 + 0.6492 * r2 * r2 - 0.2979 * r2 * r2 * r2
}

/// Tường xám chụp ở 15mm f/3.5: bốn góc tối đi.
pub fn wall((width, height): (u32, u32)) -> RgbImage {
    let half = width.min(height) as f64 / 2.0;
    let place = |v: u32, side: u32| (v as f64 - (side as f64 - 1.0) / 2.0) / half;
    RgbImage::from_fn(width, height, |x, y| {
        let light = 0.25 * dimmed([place(x, width), place(y, height)]);
        Rgb([((1.055 * light.powf(1.0 / 2.4) - 0.055) * 255.0).round() as u8; 3])
    })
}

/// Độ sáng trung bình của góc trên trái và của giữa ảnh, theo ánh sáng thật.
pub fn corner_and_middle(image: &RgbImage) -> (f64, f64) {
    let (width, height) = image.dimensions();
    let side = height / 20;
    let mean = |left: u32, top: u32| {
        let all = (0..side * side).map(|i| image.get_pixel(left + i % side, top + i / side).0[1] as f64 / 255.0);
        all.map(|v| ((v + 0.055) / 1.055).powf(2.4)).sum::<f64>() / (side * side) as f64
    };
    (mean(0, 0), mean((width - side) / 2, (height - side) / 2))
}
