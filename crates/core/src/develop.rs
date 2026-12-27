//! Từ ảnh đã đọc và thông số tới điểm ảnh để xem hoặc xuất.

use image::{ImageEncoder, RgbImage, codecs::jpeg::JpegEncoder};
use rayon::prelude::*;

use crate::{Error, Result, edits::Params, film, photo::Photo};

pub fn develop(photo: &Photo, params: &Params) -> RgbImage {
    let gains = white_balance(params).map(|k| photo.gain * params.exposure.exp2() * k);
    let tones = gains.map(|gain| Curve::new(|v| shape(encode(compress(v, gain)), params)));
    let strength = params.strength / 100.0;
    let film = film::by_id(&params.film).filter(|_| strength > 0.0);
    let look = (film.is_some() || params.saturation != 0.0).then(|| {
        Cube::new(|p| {
            let filmed = film.map_or(p, |film| mix(p, film.colour(p), strength));
            film::saturate(filmed, params.saturation / 100.0)
        })
    });
    let grain = (params.grain > 0.0).then(|| Grain::new(photo, params.grain));
    let mut bytes = vec![0u8; photo.pixels.len() * 3];
    let rows = bytes.par_chunks_exact_mut(photo.width * 3).zip(photo.pixels.par_chunks_exact(photo.width));
    rows.enumerate().for_each(|(y, (line, pixels))| {
        for (x, (out, pixel)) in line.as_chunks_mut::<3>().0.iter_mut().zip(pixels).enumerate() {
            let mut colour = [0, 1, 2].map(|c| tones[c].at(pixel[c]));
            if let Some(look) = &look {
                colour = look.at(colour);
            }
            if let Some(grain) = &grain {
                let shift = grain.at(x, y, luma(colour));
                colour = colour.map(|v| (v + shift).clamp(0.0, 1.0));
            }
            *out = colour.map(|v| (v * 255.0 + 0.5) as u8);
        }
    });
    RgbImage::from_raw(photo.width as u32, photo.height as u32, bytes).expect("đủ điểm ảnh")
}

/// Hệ số cho đỏ, lục, lam: đổi màu ánh sáng mà không đổi độ sáng chung.
fn white_balance(params: &Params) -> [f32; 3] {
    let (warm, pink) = (params.temperature / 100.0, params.tint / 100.0);
    let k = [0.45 * warm + 0.14 * pink, -0.32 * pink, -0.6 * warm + 0.14 * pink].map(f32::exp2);
    let light = luma(k);
    k.map(|v| v / light)
}

/// Vùng tối, vùng sáng rồi tương phản, trên độ sáng hiển thị. Đen và trắng đứng yên, và mọi mức
/// giữ đúng thứ tự: các hệ số được chọn để đường cong không bao giờ đi xuống.
fn shape(y: f32, params: &Params) -> f32 {
    let lift = |amount: f32| if amount > 0.0 { amount * 2.2 } else { amount * 0.95 };
    let (shadows, highlights) = (params.shadows / 100.0, params.highlights / 100.0);
    let dark = lift(shadows) * y * (1.0 - y).powi(4);
    let bright = -lift(-highlights) * (1.0 - y) * y.powi(4);
    let y = (y + dark + bright).clamp(0.0, 1.0);
    y + params.contrast / 100.0 * 0.9 * y * (1.0 - y) * (2.0 * y - 1.0)
}

/// Hạt phim: nhiễu xám tính từ vị trí điểm ảnh, nên lần nào cũng giống nhau.
struct Grain {
    amount: f32,
    /// Cỡ một hạt theo điểm ảnh, tỷ lệ với ảnh để bản xem trước và ảnh xuất trông như nhau.
    cell: f32,
}

impl Grain {
    fn new(photo: &Photo, amount: f32) -> Self {
        Self { amount: amount / 100.0 * 0.22, cell: (photo.width.max(photo.height) as f32 / 1500.0).max(1.0) }
    }

    fn at(&self, x: usize, y: usize, light: f32) -> f32 {
        let (x, y) = (x as f32 / self.cell, y as f32 / self.cell);
        let (left, top) = (x as u32, y as u32);
        let (tx, ty) = (x - left as f32, y - top as f32);
        let across = |row: u32| noise(left, row) * (1.0 - tx) + noise(left + 1, row) * tx;
        let value = across(top) * (1.0 - ty) + across(top + 1) * ty;
        // Như trên phim: rõ nhất ở vùng trung bình, tắt dần về đen và trắng.
        value * self.amount * (4.0 * light * (1.0 - light)).max(0.0).sqrt()
    }
}

/// Giá trị giả ngẫu nhiên −0,5..0,5 của một ô.
fn noise(x: u32, y: u32) -> f32 {
    let mut h = x.wrapping_mul(0x9E37_79B1) ^ y.wrapping_mul(0x85EB_CA77);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    (h ^ (h >> 15)) as f32 / u32::MAX as f32 - 0.5
}

/// Ảnh xem trước. Màu được áp ở cỡ đầy đủ rồi mới thu nhỏ: thu nhỏ trước sẽ làm mịn nhiễu,
/// và ở ảnh ISO cao màu đậm lệch hẳn so với ảnh xuất ra.
pub fn preview(photo: &Photo, params: &Params, long_edge: u32) -> RgbImage {
    shrink(&develop(photo, params), long_edge)
}

/// Thu nhỏ với cạnh dài `long_edge`; ảnh đã nhỏ hơn thì giữ nguyên.
pub fn shrink(image: &RgbImage, long_edge: u32) -> RgbImage {
    let (w, h) = image.dimensions();
    let long = w.max(h);
    if long <= long_edge {
        return image.clone();
    }
    let scaled = |side: u32| ((side * long_edge + long / 2) / long).max(1);
    let (width, height) = (scaled(w), scaled(h));
    let source = image.as_raw();
    let mut bytes = vec![0u8; (width * height * 3) as usize];
    bytes.par_chunks_exact_mut(width as usize * 3).enumerate().for_each(|(y, row)| {
        let y = y as u32;
        let rows = y * h / height..(y + 1) * h / height;
        for (x, out) in row.as_chunks_mut::<3>().0.iter_mut().enumerate() {
            let x = x as u32;
            let columns = x * w / width..(x + 1) * w / width;
            let mut sum = [0u32; 3];
            for r in rows.clone() {
                let line = &source[((r * w + columns.start) * 3) as usize..((r * w + columns.end) * 3) as usize];
                line.as_chunks::<3>().0.iter().for_each(|p| (0..3).for_each(|c| sum[c] += p[c] as u32));
            }
            let count = (rows.len() * columns.len()) as u32;
            (0..3).for_each(|c| out[c] = ((sum[c] + count / 2) / count) as u8);
        }
    });
    RgbImage::from_raw(width, height, bytes).expect("đủ điểm ảnh")
}

pub fn to_jpeg(image: &RgbImage, quality: u8) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    JpegEncoder::new_with_quality(&mut bytes, quality)
        .write_image(image, image.width(), image.height(), image::ExtendedColorType::Rgb8)
        .map_err(|e| Error::Other(e.to_string()))?;
    Ok(bytes)
}

fn mix(from: [f32; 3], to: [f32; 3], amount: f32) -> [f32; 3] {
    [0, 1, 2].map(|c| from[c] + (to[c] - from[c]) * amount)
}

/// Hàm màu -> màu được tính sẵn trên một lưới, nội suy ở giữa.
struct Cube(Vec<[f32; 3]>);

impl Cube {
    const SIDE: usize = 33;

    fn new(f: impl Fn([f32; 3]) -> [f32; 3] + Sync) -> Self {
        let step = |i: usize| i as f32 / (Self::SIDE - 1) as f32;
        let n = Self::SIDE;
        Self((0..n * n * n).into_par_iter().map(|i| f([step(i / (n * n)), step(i / n % n), step(i % n)])).collect())
    }

    fn at(&self, p: [f32; 3]) -> [f32; 3] {
        let n = Self::SIDE;
        let x = p.map(|v| v.clamp(0.0, 1.0) * (n - 1) as f32);
        let low = x.map(|v| (v as usize).min(n - 2));
        let part = [0, 1, 2].map(|c| x[c] - low[c] as f32);
        let corner = |r: usize, g: usize, b: usize| self.0[((low[0] + r) * n + low[1] + g) * n + low[2] + b];
        let edge = |r, g| mix(corner(r, g, 0), corner(r, g, 1), part[2]);
        let side = |r| mix(edge(r, 0), edge(r, 1), part[1]);
        mix(side(0), side(1), part[0])
    }
}

/// Hàm một biến 0..1 được tính sẵn. Chỉ số theo căn bậc hai để vùng tối đủ mịn.
pub struct Curve(Vec<f32>);

impl Curve {
    const STEPS: usize = 4096;

    pub fn new(f: impl Fn(f32) -> f32) -> Self {
        let point = |i: usize| f((i as f32 / Self::STEPS as f32).powi(2)).clamp(0.0, 1.0);
        Self((0..=Self::STEPS).map(point).collect())
    }

    pub fn at(&self, v: f32) -> f32 {
        let x = v.clamp(0.0, 1.0).sqrt() * Self::STEPS as f32;
        let i = (x as usize).min(Self::STEPS - 1);
        self.0[i] + (self.0[i + 1] - self.0[i]) * (x - i as f32)
    }
}

/// Tăng sáng `gain` lần mà vùng sáng dồn dần về trắng thay vì bị cắt. Với `gain` = 1 thì giữ nguyên.
pub fn compress(v: f32, gain: f32) -> f32 {
    let x = v * gain;
    let white = gain.max(1.0);
    x * (1.0 + x / (white * white)) / (1.0 + x)
}

/// Mức `gain` đưa độ sáng `from` tới `to` sau khi nén.
pub fn gain_to_match(from: f32, to: f32) -> f32 {
    let (mut low, mut high) = (1.0f32, 16.0f32);
    for _ in 0..30 {
        let middle = (low + high) / 2.0;
        if compress(from, middle) < to { low = middle } else { high = middle }
    }
    low
}

pub fn luma([r, g, b]: [f32; 3]) -> f32 {
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// sRGB hiển thị -> tuyến tính.
pub fn decode(v: f32) -> f32 {
    if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}

/// Tuyến tính -> sRGB hiển thị.
pub fn encode(v: f32) -> f32 {
    if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dải xám 64 mức, mỗi mức một ô 8×8.
    fn ramp(gain: f32) -> Photo {
        let pixels = (0..64 * 8 * 8).map(|i| [decode((i % 512 / 8) as f32 / 63.0); 3]).collect();
        Photo { width: 512, height: 8, pixels, gain }
    }

    fn shown(photo: &Photo, params: Params) -> Vec<[u8; 3]> {
        develop(photo, &params).pixels().take(512).step_by(8).map(|p| p.0).collect()
    }

    fn one(rgb: [f32; 3], params: Params) -> [f32; 3] {
        let photo = Photo { width: 1, height: 1, pixels: vec![rgb.map(decode)], gain: 1.0 };
        develop(&photo, &params).get_pixel(0, 0).0.map(f32::from)
    }

    #[test]
    fn exposure_only_brightens() {
        for photo in [ramp(1.0), ramp(2.5)] {
            let mut before = shown(&photo, Params { exposure: -3.0, ..Params::default() });
            for step in -5..=6 {
                let after = shown(&photo, Params { exposure: step as f32 / 2.0, ..Params::default() });
                assert!(before.iter().zip(&after).all(|(b, a)| a[0] >= b[0]), "bước {step}");
                assert!(after[20][0] > before[20][0] + 3, "bước {step} phải sáng lên thấy rõ");
                assert!(after.windows(2).all(|w| w[1][0] >= w[0][0]), "không đảo sáng tối");
                before = after;
            }
        }
        for contrast in [-100.0, 100.0] {
            let plain = shown(&ramp(1.0), Params::default());
            let after = shown(&ramp(1.0), Params { contrast, ..Params::default() });
            let wider = |i: usize| (after[i][0] as f32 - plain[i][0] as f32) * contrast;
            assert!(wider(16) < 0.0 && wider(48) > 0.0, "tương phản {contrast}");
            assert!(after.windows(2).all(|w| w[1][0] >= w[0][0]));
        }
    }

    #[test]
    fn temperature_goes_both_ways() {
        let grey = [0.5; 3];
        let [r, g, b] = one(grey, Params { temperature: 50.0, ..Params::default() });
        assert!(r > g + 5.0 && g > b + 5.0, "ấm: {r} {g} {b}");
        let [r, g, b] = one(grey, Params { temperature: -50.0, ..Params::default() });
        assert!(b > g + 5.0 && g > r + 5.0, "lạnh: {r} {g} {b}");
        let [r, g, b] = one(grey, Params { tint: 50.0, ..Params::default() });
        assert!(g + 5.0 < r.min(b), "hồng: {r} {g} {b}");
        let [r, g, b] = one(grey, Params { tint: -50.0, ..Params::default() });
        assert!(g > r.max(b) + 5.0, "xanh lá: {r} {g} {b}");
        for (temperature, tint) in [(100.0, 0.0), (-100.0, 0.0), (0.0, 100.0), (0.0, -100.0)] {
            let after = luma(one(grey, Params { temperature, tint, ..Params::default() }).map(|v| decode(v / 255.0)));
            assert!((after / decode(0.5) - 1.0).abs() < 0.12, "đổi màu chứ không đổi độ sáng: {after}");
        }
    }

    #[test]
    fn tones_stay_in_their_range() {
        let plain = shown(&ramp(1.0), Params::default());
        let moved = |params: Params| -> Vec<f32> {
            let after = shown(&ramp(1.0), params);
            assert!(after.windows(2).all(|w| w[1][0] >= w[0][0]), "không đảo sáng tối");
            assert_eq!((after[0], after[63]), ([0; 3], [255; 3]), "giữ đen và trắng");
            after.iter().zip(&plain).map(|(a, p)| a[0] as f32 - p[0] as f32).collect()
        };
        for amount in [-100.0, 100.0] {
            let shadows = moved(Params { shadows: amount, ..Params::default() });
            let highlights = moved(Params { highlights: amount, ..Params::default() });
            assert!(shadows[12] * amount.signum() > 10.0, "vùng tối đổi: {}", shadows[12]);
            assert!(shadows[48].abs() < 4.0, "vùng sáng gần như giữ nguyên: {}", shadows[48]);
            assert!(highlights[51] * amount.signum() > 10.0, "vùng sáng đổi: {}", highlights[51]);
            assert!(highlights[15].abs() < 4.0, "vùng tối gần như giữ nguyên: {}", highlights[15]);
        }
    }

    #[test]
    fn saturation_has_a_neutral_zero() {
        let red = [0.7, 0.3, 0.25];
        let depth = |p: [f32; 3]| p[0] - p[2];
        let at = |saturation: f32| one(red, Params { saturation, ..Params::default() });
        assert!((0..3).all(|c| (at(0.0)[c] - red[c] * 255.0).abs() <= 1.0), "0 giữ nguyên: {:?}", at(0.0));
        let [r, g, b] = at(-100.0);
        assert!(r == g && g == b, "hết màu: {r} {g} {b}");
        assert!(depth(at(-50.0)) < depth(at(0.0)) * 0.7 && depth(at(50.0)) > depth(at(0.0)) * 1.15);
        let film = Params { film: "provia".into(), saturation: -100.0, ..Params::default() };
        let [r, g, b] = one(red, film);
        assert!(r == g && g == b);
    }

    #[test]
    fn grain_is_repeatable() {
        let flat = |v: f32, w: usize| Photo { width: w, height: w, pixels: vec![[decode(v); 3]; w * w], gain: 1.0 };
        let grainy = |v: f32, w: usize, grain: f32| develop(&flat(v, w), &Params { grain, ..Params::default() });
        assert!(grainy(0.5, 300, 60.0) == grainy(0.5, 300, 60.0));
        assert!(grainy(0.5, 300, 0.0).pixels().all(|p| p.0[0].abs_diff(128) <= 1));
        let spread = |image: &RgbImage| {
            let all: Vec<f32> = image.pixels().map(|p| p.0[1] as f32).collect();
            let mean = all.iter().sum::<f32>() / all.len() as f32;
            ((all.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / all.len() as f32).sqrt(), mean)
        };
        let (weak, strong) = (spread(&grainy(0.5, 300, 30.0)), spread(&grainy(0.5, 300, 100.0)));
        assert!(weak.0 > 1.0 && strong.0 > weak.0 * 2.0, "{weak:?} {strong:?}");
        assert!((strong.1 - 128.0).abs() < 1.5, "hạt không làm sáng hay tối ảnh: {strong:?}");
        // Hạt to theo ảnh, nên ở bản xem trước vẫn thấy.
        let large = grainy(0.5, 3000, 100.0);
        assert!(spread(&shrink(&large, 1000)).0 > strong.0 * 0.4, "{:?}", spread(&shrink(&large, 1000)));
        assert!(grainy(0.5, 50, 100.0).pixels().all(|p| p.0[0] == p.0[1] && p.0[1] == p.0[2]), "hạt không có màu");
    }
}
