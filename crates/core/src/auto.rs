//! Tự chỉnh sáng, màu và tự làm thẳng, chỉ từ các điểm ảnh, ngay trên máy.

use rayon::prelude::*;

use crate::{
    develop::{compress, encode, luma},
    edits::Params,
    film::smooth,
    photo::Photo,
};

/// Số đề xuất cho các thanh sáng và màu. Các thanh khác không đụng tới.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tone {
    pub exposure: f32,
    pub contrast: f32,
    pub highlights: f32,
    pub shadows: f32,
    pub temperature: f32,
    pub tint: f32,
}

impl Tone {
    pub fn apply(&self, params: &Params) -> Params {
        let Self { exposure, contrast, highlights, shadows, temperature, tint } = *self;
        Params { exposure, contrast, highlights, shadows, temperature, tint, ..params.clone() }
    }
}

/// Độ sáng trung bình trong khoảng này là vừa mắt.
const PLEASANT: (f32, f32) = (0.40, 0.54);

pub fn tone(photo: &Photo) -> Tone {
    let step = (photo.pixels.len() / 40_000).max(1);
    let colours = photo.colours;
    let seen = |p: &[f32; 3]| colours.map_or(*p, |colours| colours.light(*p));
    let pixels: Vec<_> = photo.pixels.iter().step_by(step).map(seen).collect();
    if pixels.is_empty() {
        return Tone::default();
    }
    let light: Vec<_> = pixels.iter().map(|p| luma(*p)).collect();
    let shown = |stops: f32| {
        let gain = photo.gain * stops.exp2();
        let mut shown: Vec<_> = light.iter().map(|v| encode(compress(*v, gain))).collect();
        if let Some(colours) = colours {
            shown.iter_mut().for_each(|v| *v = colours.tone(*v));
        }
        shown.sort_by(f32::total_cmp);
        shown
    };
    let mean = |shown: &[f32]| shown.iter().sum::<f32>() / shown.len() as f32;
    let at = |shown: &[f32], part: f32| shown[((shown.len() - 1) as f32 * part) as usize];

    let now = shown(0.0);
    let bright = mean(&now);
    let wanted = bright.clamp(PLEASANT.0, PLEASANT.1);
    let mut stops = 0.0;
    if wanted != bright {
        let (mut low, mut high) = (-4.0f32, 4.0f32);
        for _ in 0..16 {
            let middle = (low + high) / 2.0;
            if mean(&shown(middle)) < wanted { low = middle } else { high = middle }
        }
        // Chỉ đi một phần quãng đường: đêm vẫn là đêm, tuyết vẫn là tuyết.
        stops = ((low + high) / 2.0 * 0.7).clamp(-0.8, 1.1);
        // Ảnh đã có chỗ sáng thì nâng vùng tối, đừng đẩy cả ảnh.
        if stops > 0.0 {
            stops *= 1.0 - 0.7 * smooth((at(&now, 0.95) - 0.7) / 0.25);
        } else {
            // Tường trắng hay tuyết vốn sáng. Chỉ giảm khi có nhiều chỗ gần cháy, kẻo mặt người bị xỉn.
            let burnt = now.iter().filter(|v| **v > 0.93).count() as f32 / now.len() as f32;
            stops *= smooth(burnt / 0.2);
        }
    }
    let exposure = (stops * 20.0).round() / 20.0;
    let after = shown(exposure);
    let share = |inside: &dyn Fn(f32) -> bool| after.iter().filter(|v| inside(**v)).count() as f32 / after.len() as f32;
    let highlights = -((share(&|v| v > 0.93) - 0.02) * 500.0).clamp(0.0, 50.0);
    let shadows = ((share(&|v| v < 0.12) - 0.08) * 130.0).clamp(0.0, 35.0);
    let range = at(&after, 0.97) - at(&after, 0.03);
    let contrast = if range < 0.05 { 0.0 } else { ((0.62 - range) * 80.0).clamp(0.0, 25.0) };
    // Đổi ít tới mức không thấy thì thôi, để ảnh đã cân được để yên.
    let worth = |v: f32| if v.abs() < 5.0 { 0.0 } else { v.round() };
    let (temperature, tint) = cast(photo.gain, &pixels);
    Tone {
        exposure: exposure + 0.0,
        contrast: worth(contrast),
        highlights: worth(highlights),
        shadows: worth(shadows),
        temperature,
        tint,
    }
}

/// Màu ám, đo ở các điểm gần như xám. Cảnh vốn nhiều màu ấm có ít điểm như vậy, nên được để yên.
fn cast(gain: f32, pixels: &[[f32; 3]]) -> (f32, f32) {
    const NEAR: f32 = 0.45;
    let mut ratios: [Vec<f32>; 2] = Default::default();
    let mut seen = 0;
    for [r, g, b] in pixels {
        let shown = encode(compress(luma([*r, *g, *b]), gain));
        if !(0.15..0.92).contains(&shown) || *r <= 0.0 || *g <= 0.0 || *b <= 0.0 {
            continue;
        }
        seen += 1;
        let (red, blue) = ((r / g).log2(), (b / g).log2());
        if red.abs() < NEAR && blue.abs() < NEAR {
            ratios[0].push(red);
            ratios[1].push(blue);
        }
    }
    let count = ratios[0].len();
    if count * 5 < seen || count * 20 < pixels.len() {
        return (0.0, 0.0);
    }
    let [red, blue] = ratios.map(|mut all| {
        all.sort_by(f32::total_cmp);
        all[count / 2]
    });
    // Ngược của `light_gains`: tìm ấm lạnh và sắc làm đỏ, lục, lam bằng nhau.
    let warm = (blue - red) / 1.05;
    let pink = (-red - 0.45 * warm) / 0.46;
    let part = |v: f32| {
        let v = (v * 100.0 * 0.6).clamp(-20.0, 20.0).round();
        if v.abs() < 3.0 { 0.0 } else { v }
    };
    (part(warm), part(pink))
}

/// Nghiêng hơn chừng này (độ) thường là cố ý.
const STEEP: f32 = 10.0;

/// Góc cần đặt cho thanh Làm thẳng, theo đường ngang hoặc dọc rõ nhất. `None` khi không có đường nào đủ rõ.
pub fn level(photo: &Photo) -> Option<f32> {
    const STEP: f32 = 0.1;
    let photo = photo.shrink(900);
    let (width, height) = (photo.width, photo.height);
    if width < 32 || height < 32 {
        return None;
    }
    let light: Vec<_> = photo.pixels.iter().map(|p| encode(compress(luma(*p), photo.gain))).collect();
    // Làm mượt trước, vì cạnh răng cưa trông như nhiều đoạn thẳng đứng hoặc nằm.
    let soft = |light: &[f32], step: usize| -> Vec<f32> {
        (0..light.len())
            .map(|i| (light[i.saturating_sub(step)] + 2.0 * light[i] + light[(i + step).min(light.len() - 1)]) / 4.0)
            .collect()
    };
    let light = [1, width, 1, width].iter().fold(light, |light, step| soft(&light, *step));
    // Mỗi cạnh: vị trí, độ nghiêng (độ) và độ rõ. Cạnh dọc được xoay thành ngang để tính chung.
    let mut edges = [Vec::new(), Vec::new()];
    let at = |x: usize, y: usize| light[y * width + x];
    // Làm mượt trộn hai mép của hai hàng liền nhau, nên bỏ vài điểm sát mép.
    for y in 4..height - 4 {
        for x in 4..width - 4 {
            let side = |dx: usize| at(x + dx - 1, y - 1) + 2.0 * at(x + dx - 1, y) + at(x + dx - 1, y + 1);
            let line = |dy: usize| at(x - 1, y + dy - 1) + 2.0 * at(x, y + dy - 1) + at(x + 1, y + dy - 1);
            let (gx, gy) = (side(2) - side(0), line(2) - line(0));
            let strong = gx.hypot(gy);
            if strong < 0.12 {
                continue;
            }
            let (x, y) = (x as f32, y as f32);
            let (across, tilt, place) = if gy.abs() > gx.abs() { (0, -gx / gy, (x, y)) } else { (1, gy / gx, (y, -x)) };
            let tilt = tilt.atan().to_degrees();
            if tilt.abs() <= STEEP + 4.0 {
                edges[across].push((place, tilt, strong.min(0.6) / 0.6));
            }
        }
    }
    let steps = (STEEP / STEP) as i32;
    let offset = (width + height) as f32;
    let scores: Vec<f32> = (-steps..=steps)
        .into_par_iter()
        .map(|i| {
            let angle = i as f32 * STEP;
            let (sin, cos) = angle.to_radians().sin_cos();
            // Đường dọc hay chụm lại vì phối cảnh, nên tin đường ngang hơn.
            [(0, width, 1.0), (1, height, 0.5)]
                .map(|(across, long, trust)| {
                    let mut lines = vec![0.0f32; 2 * offset as usize + 2];
                    for ((x, y), tilt, strong) in &edges[across] {
                        if (tilt - angle).abs() < 4.0 {
                            let place = y * cos - x * sin + offset;
                            let (low, part) = (place as usize, place.fract());
                            lines[low] += strong * (1.0 - part);
                            lines[low + 1] += strong * part;
                        }
                    }
                    // Chỉ đường đủ dài mới được tính; hoa văn và lá cây thì không.
                    let long = long as f32;
                    trust * lines.iter().map(|v| (v / long - 0.12).max(0.0).powi(2)).sum::<f32>()
                })
                .iter()
                .sum()
        })
        .collect();
    let best = (0..scores.len()).max_by(|a, b| scores[*a].total_cmp(&scores[*b]))?;
    let rival = (0..scores.len()).filter(|i| i.abs_diff(best) > 12).map(|i| scores[i]).fold(0.0, f32::max);
    // Đỉnh ở sát giới hạn là của một đường còn nghiêng hơn thế.
    let at_limit = best < 4 || best + 4 >= scores.len();
    if at_limit || scores[best] < 0.004 || rival > scores[best] * 0.8 {
        return None;
    }
    // Trọng tâm quanh đỉnh cho góc mịn hơn một bước.
    let near = best.saturating_sub(4)..(best + 5).min(scores.len());
    let (sum, weight) = near
        .fold((0.0, 0.0), |(sum, weight), i| (sum + (i as f32 - steps as f32) * STEP * scores[i], weight + scores[i]));
    Some(((-sum / weight) * 10.0).round() / 10.0 + 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        crop::{Crop, cut},
        develop::{decode, develop},
    };

    fn scene(shown: impl Fn(usize, usize) -> [f32; 3]) -> Photo {
        let (width, height) = (600, 400);
        let pixels = (0..width * height).map(|i| shown(i % width, i / width).map(decode)).collect();
        Photo { width, height, pixels, gain: 1.0, lens: None, colours: None }
    }

    /// Độ sáng trung bình của ảnh đã dựng, 0..1.
    fn bright(photo: &Photo, tone: &Tone) -> f32 {
        let image = develop(photo, &tone.apply(&Params::default()));
        let sum: f32 = image.pixels().map(|p| luma(p.0.map(|v| v as f32 / 255.0))).sum();
        sum / (image.width() * image.height()) as f32
    }

    #[test]
    fn tone_is_balanced() {
        // Dải xám đều, từ `low` tới `high`, có thể ám màu.
        let ramp = |low: f32, high: f32, tinted: [f32; 3]| {
            scene(move |x, _| tinted.map(|k| (low + (high - low) * x as f32 / 599.0) * k))
        };
        let none = Tone::default();
        let good = ramp(0.03, 0.92, [1.0; 3]);
        assert_eq!(tone(&good), none, "ảnh đã cân thì để yên");

        let dark = ramp(0.02, 0.4, [1.0; 3]);
        let fixed = tone(&dark);
        assert!(fixed.exposure > 0.5 && bright(&dark, &fixed) > bright(&dark, &none) + 0.08, "{fixed:?}");
        let burnt = ramp(0.6, 1.0, [1.0; 3]);
        let fixed = tone(&burnt);
        assert!(fixed.exposure < 0.0 && fixed.highlights <= 0.0 && bright(&burnt, &fixed) < bright(&burnt, &none));

        // Người đứng trước tường trắng: sáng nhưng không cháy, nên không bị làm tối.
        let wall = scene(|x, _| [if (200..320).contains(&x) { 0.45 } else { 0.84 }; 3]);
        assert_eq!(tone(&wall).exposure, 0.0);

        // Đêm có vài ngọn đèn: sáng hơn chút nhưng vẫn là đêm.
        let night = scene(|x, y| [if x % 60 < 5 && y % 80 < 6 { 0.98 } else { 0.05 }; 3]);
        let fixed = tone(&night);
        assert!(bright(&night, &fixed) < 0.25, "{fixed:?}");

        // Ám xanh nhẹ thì ấm lên; hoàng hôn thì vẫn ấm.
        assert!(tone(&ramp(0.03, 0.9, [0.93, 0.98, 1.05])).temperature > 3.0);
        let sunset = tone(&ramp(0.03, 0.95, [1.0, 0.6, 0.3]));
        assert_eq!((sunset.temperature, sunset.tint), (0.0, 0.0));

        for value in [0.0, 1.0] {
            let flat = tone(&scene(|_, _| [value; 3]));
            let all = [flat.contrast, flat.highlights, flat.shadows, flat.temperature, flat.tint];
            assert!(all.iter().all(|v| v.is_finite() && v.abs() <= 50.0) && flat.exposure.abs() <= 1.4, "{flat:?}");
        }
    }

    #[test]
    fn horizon_is_found() {
        let noise = |x: usize, y: usize| ((x * 7919 + y * 104_729) % 97) as f32 / 97.0 * 0.05;
        // Biển: trời sáng, nước tối, chân trời nghiêng `tilt` độ.
        let sea = |tilt: f32| {
            scene(move |x, y| {
                let edge = 180.0 + (x as f32 - 300.0) * tilt.to_radians().tan();
                [(0.8 - 0.5 * (y as f32 - edge + 0.5).clamp(0.0, 1.0)) + noise(x, y); 3]
            })
        };
        for tilt in [-8.0, -3.0, -0.7, 0.0, 1.5, 6.0] {
            let photo = sea(tilt);
            for (turns, flip) in [(0, false), (1, false), (2, true), (3, true)] {
                let shown = cut(&photo, &Crop { turns, flip, ..Crop::default() });
                let angle = level(&shown).unwrap_or_else(|| panic!("không thấy: {tilt} {turns} {flip}"));
                assert!((angle.abs() - tilt.abs()).abs() < 0.5, "{tilt} {turns} {flip}: {angle}");
                let fixed = cut(&photo, &Crop { turns, flip, angle, ..Crop::default() });
                let left = level(&fixed).unwrap();
                assert!(left.abs() < 0.5, "{tilt} {turns} {flip}: đặt {angle} mà còn {left}");
            }
        }
        // Không có đường nào: nhiễu, và các đốm tròn.
        assert_eq!(level(&scene(|x, y| [0.3 + 8.0 * noise(x, y); 3])), None);
        let spots = scene(|x, y| {
            [if (x % 90).abs_diff(45).pow(2) + (y % 90).abs_diff(45).pow(2) < 700 { 0.8 } else { 0.3 }; 3]
        });
        assert_eq!(level(&spots), None);
        assert_eq!(level(&scene(|_, _| [0.5; 3])), None);
        assert_eq!(level(&sea(10.5)), None, "nghiêng hẳn là cố ý");
    }
}
