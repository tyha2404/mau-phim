//! Khử nhiễu, nét và rõ: những phần cần nhìn các điểm ảnh xung quanh.

use rayon::prelude::*;

use crate::{develop::luma, photo::Photo};

/// Số hàng mỗi luồng làm một lượt: đủ nhỏ để không tốn bộ nhớ.
const STRIP: usize = 96;

/// Trung bình trong ô vuông bán kính `r`; ở mép thì chỉ tính phần nằm trong.
fn box_mean(plane: &[f32], width: usize, r: usize) -> Vec<f32> {
    let height = plane.len() / width;
    let mut across = vec![0.0f32; plane.len()];
    for (line, out) in plane.chunks_exact(width).zip(across.chunks_exact_mut(width)) {
        let mut sum: f32 = line[..r.min(width)].iter().sum();
        for x in 0..width {
            if x + r < width {
                sum += line[x + r];
            }
            if x > r {
                sum -= line[x - r - 1];
            }
            out[x] = sum / ((x + r).min(width - 1) - x.saturating_sub(r) + 1) as f32;
        }
    }
    let mut made = vec![0.0f32; plane.len()];
    let mut sums = vec![0.0f32; width];
    let row = |y: usize| &across[y * width..(y + 1) * width];
    for y in 0..r.min(height) {
        sums.iter_mut().zip(row(y)).for_each(|(sum, v)| *sum += v);
    }
    for y in 0..height {
        if y + r < height {
            sums.iter_mut().zip(row(y + r)).for_each(|(sum, v)| *sum += v);
        }
        if y > r {
            sums.iter_mut().zip(row(y - r - 1)).for_each(|(sum, v)| *sum -= v);
        }
        let count = ((y + r).min(height - 1) - y.saturating_sub(r) + 1) as f32;
        made[y * width..(y + 1) * width].iter_mut().zip(&sums).for_each(|(out, sum)| *out = sum / count);
    }
    made
}

fn product(a: &[f32], b: &[f32]) -> Vec<f32> {
    a.iter().zip(b).map(|(a, b)| a * b).collect()
}

/// Hệ số của bộ lọc có dẫn hướng: kết quả là `a * guide + b`. Chỗ `guide` có cạnh thì cạnh được giữ.
fn guided(guide: &[f32], plane: &[f32], width: usize, r: usize, eps: f32) -> (Vec<f32>, Vec<f32>) {
    let (mean_guide, mean) = (box_mean(guide, width, r), box_mean(plane, width, r));
    let squares = box_mean(&product(guide, guide), width, r);
    let both = box_mean(&product(guide, plane), width, r);
    let mut a = squares;
    for (i, a) in a.iter_mut().enumerate() {
        let variance = *a - mean_guide[i] * mean_guide[i];
        *a = (both[i] - mean_guide[i] * mean[i]) / (variance.max(0.0) + eps);
    }
    let b: Vec<f32> = (0..a.len()).map(|i| mean[i] - a[i] * mean_guide[i]).collect();
    (box_mean(&a, width, r), box_mean(&b, width, r))
}

fn filtered(guide: &[f32], plane: &[f32], width: usize, r: usize, eps: f32) -> Vec<f32> {
    let (a, b) = guided(guide, plane, width, r, eps);
    (0..plane.len()).map(|i| a[i] * guide[i] + b[i]).collect()
}

/// Khử nhiễu. `amount` 0..100; `scale` là cỡ đang xử lý so với cỡ thật của ảnh, 0..1.
///
/// Làm trên căn bậc hai của ánh sáng, nơi nhiễu của cảm biến mạnh gần như nhau ở mọi độ sáng.
pub fn clean(photo: &Photo, amount: f32, scale: f32) -> Photo {
    let amount = amount / 100.0;
    let radius = |full: f32| ((full * scale).round() as usize).max(1);
    let (fine, wide) = (radius(3.0), radius(9.0));
    // Đốm màu khó chịu hơn hạt sáng tối, nên được xoá trước và mạnh hơn.
    let (light_eps, tint_eps, tint_part) = ((0.07 * amount).powi(2), 0.03f32.powi(2), (amount * 1.6).min(1.0));
    let (width, height) = (photo.width, photo.height);
    let mut pixels = vec![[0.0f32; 3]; photo.pixels.len()];
    pixels.par_chunks_mut(width * STRIP).enumerate().for_each(|(at, out)| {
        let first = at * STRIP;
        let margin = 2 * (fine + wide);
        let (top, bottom) = (first.saturating_sub(margin), (first + STRIP + margin).min(height));
        let source = &photo.pixels[top * width..bottom * width];
        let roots: Vec<[f32; 3]> = source.iter().map(|p| p.map(|v| (v * photo.gain).max(0.0).sqrt())).collect();
        let light: Vec<f32> = roots.iter().map(|p| luma(*p)).collect();
        let smooth = filtered(&light, &light, width, fine, light_eps);
        let tint = |c: usize| {
            let plane: Vec<f32> = roots.iter().zip(&light).map(|(p, l)| p[c] - l).collect();
            let soft = filtered(&smooth, &plane, width, wide, tint_eps);
            plane.iter().zip(soft).map(|(p, s)| p + (s - p) * tint_part).collect::<Vec<_>>()
        };
        let (red, blue) = (tint(0), tint(2));
        let skip = (first - top) * width;
        for (i, out) in out.iter_mut().enumerate() {
            let i = i + skip;
            let (r, b) = (smooth[i] + red[i], smooth[i] + blue[i]);
            let g = (smooth[i] - 0.2126 * r - 0.0722 * b) / 0.7152;
            *out = [r, g, b].map(|v| v.max(0.0).powi(2) / photo.gain);
        }
    });
    Photo { width, height, pixels, gain: photo.gain, lens: photo.lens, colours: photo.colours }
}

/// Nền sáng tối của ảnh, tính ở cỡ nhỏ rồi trải ra. Rõ là làm chi tiết tách khỏi nền này.
pub struct Base {
    width: usize,
    height: usize,
    /// Hệ số của bộ lọc có dẫn hướng tại từng điểm của bản nhỏ.
    parts: Vec<[f32; 2]>,
    amount: f32,
    /// Từ điểm ảnh sang bản nhỏ.
    step: (f32, f32),
}

impl Base {
    /// Bản nhỏ có cạnh dài chừng này.
    const LONG: usize = 750;

    /// `shown` cho độ sáng hiển thị của một màu tuyến tính ở điểm (x, y).
    pub fn new(photo: &Photo, amount: f32, shown: impl Fn(usize, usize, [f32; 3]) -> f32 + Sync) -> Self {
        let cell = (photo.width.max(photo.height) / Self::LONG).max(1);
        let (width, height) = (photo.width.div_ceil(cell), photo.height.div_ceil(cell));
        let light: Vec<f32> = (0..width * height)
            .into_par_iter()
            .map(|i| {
                let (left, top) = (i % width * cell, i / width * cell);
                let (right, bottom) = ((left + cell).min(photo.width), (top + cell).min(photo.height));
                let mut sum = [0.0; 3];
                for y in top..bottom {
                    for pixel in &photo.pixels[y * photo.width + left..y * photo.width + right] {
                        (0..3).for_each(|c| sum[c] += pixel[c]);
                    }
                }
                shown((left + right) / 2, (top + bottom) / 2, sum.map(|v| v / ((right - left) * (bottom - top)) as f32))
            })
            .collect();
        let radius = (width.max(height) / 55).max(2);
        let (a, b) = guided(&light, &light, width, radius, 0.09f32.powi(2));
        let parts = a.into_iter().zip(b).map(|(a, b)| [a, b]).collect();
        let step = (1.0 / cell as f32, 1.0 / cell as f32);
        Self { width, height, parts, amount: amount / 100.0, step }
    }

    /// Phần cộng thêm cho độ sáng `light` ở điểm (x, y).
    pub fn shift(&self, x: usize, y: usize, light: f32) -> f32 {
        let place = |at: usize, step: f32, count: usize| {
            let at = ((at as f32 + 0.5) * step - 0.5).clamp(0.0, (count - 1) as f32);
            let low = (at as usize).min(count.saturating_sub(2));
            (low, (low + 1).min(count - 1), at - low as f32)
        };
        let (left, right, tx) = place(x, self.step.0, self.width);
        let (top, bottom, ty) = place(y, self.step.1, self.height);
        let at = |x: usize, y: usize| self.parts[y * self.width + x];
        let mix = |a: [f32; 2], b: [f32; 2], t: f32| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
        let [a, b] = mix(mix(at(left, top), at(right, top), tx), mix(at(left, bottom), at(right, bottom), tx), ty);
        let detail = light - (a * light + b);
        // Gần đen và gần trắng thì nhẹ dần, để không mất chi tiết ở hai đầu.
        let room = (4.0 * light * (1.0 - light)).clamp(0.0, 1.0).sqrt();
        let strength = if self.amount > 0.0 { self.amount * 1.1 } else { self.amount * 0.8 };
        detail * strength * room
    }
}

/// Làm nét trên độ sáng.
pub struct Sharpen {
    kernel: Vec<f32>,
    amount: f32,
}

impl Sharpen {
    pub fn new(amount: f32, scale: f32) -> Self {
        let sigma = (1.1 * scale).max(0.5);
        // Bản nháp nhỏ hơn ảnh thật thì nét mờ đi khi thu nhỏ, nên cũng phải nhẹ tay hơn.
        let amount = amount / 100.0 * 2.6 * (1.1 * scale / sigma);
        let reach = (sigma * 2.5).ceil() as i32;
        let kernel: Vec<f32> = (0..=reach).map(|d| (-(d * d) as f32 / (2.0 * sigma * sigma)).exp()).collect();
        let sum = kernel[0] + 2.0 * kernel[1..].iter().sum::<f32>();
        Self { kernel: kernel.into_iter().map(|v| v / sum).collect(), amount }
    }

    /// Số hàng cần thêm ở mỗi phía.
    pub fn reach(&self) -> usize {
        self.kernel.len() - 1
    }

    /// `light` là độ sáng của các hàng liền nhau, rộng `width`; trả về phần cộng thêm cho từng điểm.
    pub fn shifts(&self, light: &[f32], width: usize) -> Vec<f32> {
        let height = light.len() / width;
        let blur = |plane: &[f32], step: usize, at: usize, count: usize, i: usize| {
            let near = |d: usize| {
                let before = i - d.min(at) * step;
                let after = i + d.min(count - 1 - at) * step;
                plane[before] + plane[after]
            };
            plane[i] * self.kernel[0] + (1..self.kernel.len()).map(|d| self.kernel[d] * near(d)).sum::<f32>()
        };
        let across: Vec<f32> = (0..light.len()).map(|i| blur(light, 1, i % width, width, i)).collect();
        let mut shifts = vec![0.0; light.len()];
        for y in 0..height {
            for x in 0..width {
                let i = y * width + x;
                let was = light[i];
                let detail = was - blur(&across, width, y, height, i);
                // Khác biệt rất nhỏ thường là nhiễu, nên không kéo lên.
                let sure = (detail.abs() / 0.008).min(1.0);
                let wanted = was + detail * self.amount * sure;
                let near = [
                    light[y * width + x.saturating_sub(1)],
                    light[y * width + (x + 1).min(width - 1)],
                    light[y.saturating_sub(1) * width + x],
                    light[(y + 1).min(height - 1) * width + x],
                ];
                let (low, high) = near.iter().fold((was, was), |(low, high), v| (low.min(*v), high.max(*v)));
                // Chỉ vượt hai bên một chút: vượt nhiều là thành viền sáng.
                let kept = if wanted > high {
                    high + (wanted - high) * 0.25
                } else if wanted < low {
                    low + (wanted - low) * 0.25
                } else {
                    wanted
                };
                shifts[i] = kept - was;
            }
        }
        shifts
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        develop::{decode, develop, encode},
        edits::Params,
    };

    /// Nhiễu lặp lại được, −1..1.
    fn noise(i: usize) -> f32 {
        let mut h = (i as u32).wrapping_mul(0x9E37_79B1) ^ 0x5bd1_e995;
        h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
        h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
        (h ^ (h >> 15)) as f32 / u32::MAX as f32 * 2.0 - 1.0
    }

    const SIDE: usize = 240;

    /// Nửa trái tối, nửa phải sáng, có nhiễu riêng từng kênh.
    fn noisy(level: f32) -> Photo {
        let at = |i: usize| {
            let grey = if i % SIDE < SIDE / 2 { 0.3 } else { 0.6 };
            [0, 1, 2].map(|c| decode((grey + noise(i * 3 + c) * level).clamp(0.0, 1.0)))
        };
        Photo {
            width: SIDE,
            height: SIDE,
            pixels: (0..SIDE * SIDE).map(at).collect(),
            gain: 1.0,
            lens: None,
            colours: None,
        }
    }

    /// Độ lệch chuẩn trong nửa trái, theo giá trị hiển thị.
    fn spread(photo: &Photo, of: impl Fn([f32; 3]) -> f32) -> f32 {
        let values: Vec<_> = (20..200)
            .flat_map(|y| (20..80).map(move |x| y * SIDE + x))
            .map(|i| of(photo.pixels[i].map(encode)))
            .collect();
        let mean = values.iter().sum::<f32>() / values.len() as f32;
        (values.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / values.len() as f32).sqrt()
    }

    #[test]
    fn noise_goes_and_edges_stay() {
        let photo = noisy(0.08);
        let light = |p: [f32; 3]| luma(p);
        let tint = |p: [f32; 3]| p[0] - p[1];
        let (some, full) = (clean(&photo, 40.0, 1.0), clean(&photo, 100.0, 1.0));
        assert!(spread(&full, light) < spread(&photo, light) * 0.4, "{}", spread(&full, light));
        assert!(spread(&full, tint) < spread(&photo, tint) * 0.25, "đốm màu: {}", spread(&full, tint));
        assert!(spread(&some, tint) < spread(&photo, tint) * 0.6 && spread(&some, light) > spread(&full, light));
        // Cạnh giữa hai nửa vẫn dựng đứng.
        let row = |photo: &Photo, x: usize| {
            (40..200).map(|y| luma(photo.pixels[y * SIDE + x].map(encode))).sum::<f32>() / 160.0
        };
        let (before, after) = (row(&full, SIDE / 2 - 2), row(&full, SIDE / 2 + 1));
        assert!((before - 0.3).abs() < 0.03 && (after - 0.6).abs() < 0.03, "{before} {after}");
        // Độ sáng chung không đổi, và ảnh RAW (có gain) cũng vậy.
        let raw = Photo { gain: 3.0, ..photo.clone() };
        let mean = |p: &Photo| p.pixels.iter().map(|p| luma(*p)).sum::<f32>() / p.pixels.len() as f32;
        assert!((mean(&clean(&raw, 100.0, 1.0)) / mean(&raw) - 1.0).abs() < 0.02);
    }

    /// Cạnh hơi mềm giữa 0,3 và 0,7, thêm vân nhỏ ở nửa trái.
    fn soft_edge() -> Photo {
        let at = |i: usize| {
            let (x, y) = ((i % SIDE) as f32, i / SIDE);
            let t = ((x - 116.0) / 8.0).clamp(0.0, 1.0);
            let texture = if x < 80.0 && y % 40 < 20 { 0.03 * (x / 2.0).sin() } else { 0.0 };
            [decode(0.3 + 0.4 * t * t * (3.0 - 2.0 * t) + texture); 3]
        };
        Photo {
            width: SIDE,
            height: SIDE,
            pixels: (0..SIDE * SIDE).map(at).collect(),
            gain: 1.0,
            lens: None,
            colours: None,
        }
    }

    #[test]
    fn sharpness_has_no_halos() {
        let photo = soft_edge();
        let row = |params: Params| -> Vec<f32> {
            let made = develop(&photo, &params);
            (0..SIDE as u32).map(|x| made.get_pixel(x, 10).0[0] as f32 / 255.0).collect()
        };
        let steepest = |row: &[f32]| row[110..130].windows(2).map(|w| w[1] - w[0]).fold(0.0, f32::max);
        let wave = |row: &[f32]| {
            let part = &row[20..70];
            part.iter().copied().fold(0.0, f32::max) - part.iter().copied().fold(1.0, f32::min)
        };
        let plain = row(Params::default());
        let sharp = row(Params { sharpness: 60.0, ..Params::default() });
        assert!(steepest(&sharp) > steepest(&plain) * 1.08, "{} {}", steepest(&sharp), steepest(&plain));
        let high = sharp[100..140].iter().copied().fold(0.0, f32::max);
        let low = sharp[100..140].iter().copied().fold(1.0, f32::min);
        assert!(high < 0.73 && low > 0.27, "viền: {low} {high}");

        let clear = row(Params { clarity: 60.0, ..Params::default() });
        let soft = row(Params { clarity: -60.0, ..Params::default() });
        assert!(wave(&clear) > wave(&plain) * 1.25, "{} {}", wave(&clear), wave(&plain));
        assert!(wave(&soft) < wave(&plain) * 0.8, "{} {}", wave(&soft), wave(&plain));
        let high = clear[125..].iter().copied().fold(0.0, f32::max);
        assert!(high < 0.76, "viền: {high}");
        // Vùng phẳng không đổi.
        assert!((clear[200] - plain[200]).abs() < 0.02 && (sharp[200] - plain[200]).abs() < 0.005);
    }
}
