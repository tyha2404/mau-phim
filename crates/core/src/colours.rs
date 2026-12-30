//! Học cách máy ảnh chuyển màu, từ chính ảnh JPEG mà máy cất trong file RAW.

use image::RgbImage;
use rayon::prelude::*;

use crate::{
    develop::{compress, decode, encode},
    film::{in_gamut, smooth, to_oklab},
};

/// Số điểm của đường cong sáng.
const KNOTS: usize = 17;
/// Cạnh của một ô, theo điểm ảnh. Lấy trung bình cả ô thì nhiễu và chỗ lệch nhau vài điểm không còn đáng kể.
const TILE: usize = 40;

/// Từ màu của app tới màu như máy ảnh.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Match {
    /// Trên ánh sáng tuyến tính; mỗi hàng cộng lại bằng 1 nên màu xám đứng yên.
    matrix: [[f32; 3]; 3],
    /// Trên độ sáng hiển thị, luôn đi lên, từ đen tới trắng.
    curve: [f32; KNOTS],
    /// Độ đậm của từng sắc, cách đều nhau 30° trong OKLab: máy làm vàng đậm lên nhiều hơn đỏ.
    depths: [f32; HUES],
}

const HUES: usize = 12;

impl Pair {
    /// Màu trung bình, tuyến tính, của các điểm sau khi dựng thành màu hiển thị.
    fn mean(&self, shown: impl Fn([f32; 3]) -> [f32; 3]) -> [f32; 3] {
        let mut sum = [0.0; 3];
        for point in &self.points {
            let shown = shown(*point);
            (0..3).for_each(|c| sum[c] += decode(shown[c]));
        }
        sum.map(|v| v / self.points.len() as f32)
    }
}

/// Cùng một ô trong RAW và trong JPEG của máy; mọi màu đều tuyến tính.
#[derive(Clone, Debug)]
pub struct Pair {
    light: [f32; 3],
    wanted: [f32; 3],
    /// Vài điểm RAW trong ô. Ảnh được dựng từng điểm rồi mắt mới gộp lại, và nhiễu ở ISO cao làm
    /// kết quả khác với dựng thẳng từ màu trung bình.
    points: Vec<[f32; 3]>,
}

const ROUNDS: usize = 8;
/// Hệ số ngoài đường chéo của ma trận không vượt quá mức này.
const MOST: f32 = 0.6;
/// Sai lệch (OKLab × 100) còn lại lớn hơn mức này thì coi như không học được.
const POOR: f32 = 3.0;

impl Match {
    const NONE: [[f32; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

    /// `None` khi hai bên khác nhau quá nhiều để tin được, hoặc JPEG là ảnh đen trắng.
    pub fn learn(pairs: &[Pair], gain: f32) -> Option<Self> {
        if pairs.len() < 100 {
            return None;
        }
        let strengths = strengths(pairs);
        let depth = |of: fn(&Pair) -> [f32; 3]| {
            pairs.iter().map(|pair| chroma(to_oklab(of(pair)))).sum::<f32>() / pairs.len() as f32
        };
        // Chụp đen trắng: học theo thì mất màu của RAW.
        if depth(|pair| pair.wanted) < depth(|pair| pair.light) * 0.25 {
            return None;
        }
        let straight = std::array::from_fn(|i| i as f32 / (KNOTS - 1) as f32);
        let mut learned = Self { matrix: Self::NONE, curve: straight, depths: [1.0; HUES] };
        let before = learned.off(pairs, gain);
        // Đường cong và ma trận phụ thuộc nhau, nên tìm lần lượt từng cái.
        for _ in 0..ROUNDS {
            learned.fit_curve(pairs, &strengths, gain);
            learned.fit_matrix(pairs, &strengths, gain);
        }
        learned.fit_depths(pairs, gain);
        let after = learned.off(pairs, gain);
        (after.is_finite() && after <= before && after <= POOR).then_some(learned)
    }

    fn off(&self, pairs: &[Pair], gain: f32) -> f32 {
        let one = |pair: &Pair| {
            let shown = pair.mean(|light| self.colour(self.shown(light, gain)));
            let (a, b) = (to_oklab(shown), to_oklab(pair.wanted));
            (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt()
        };
        pairs.par_iter().map(one).sum::<f32>() / pairs.len() as f32 * 100.0
    }

    /// Màu hiển thị sau ma trận và đường cong.
    fn shown(&self, light: [f32; 3], gain: f32) -> [f32; 3] {
        self.light(light).map(|v| self.tone(encode(compress(v, gain))))
    }

    fn fit_depths(&mut self, pairs: &[Pair], gain: f32) {
        // Như thể đã thấy sẵn một ít màu mà máy để yên: sắc hiếm thì gần như không đổi.
        let (mut ours, mut theirs) = ([1.5f32; HUES], [1.5f32; HUES]);
        let shown: Vec<_> = pairs.par_iter().map(|pair| pair.mean(|light| self.shown(light, gain))).collect();
        for (pair, shown) in pairs.iter().zip(shown) {
            let (a, b) = (to_oklab(shown), to_oklab(pair.wanted));
            if chroma(a) > 0.02 {
                let (low, high, part) = hue(a);
                for (at, near) in [(low, 1.0 - part), (high, part)] {
                    ours[at] += near * chroma(a);
                    theirs[at] += near * chroma(b);
                }
            }
        }
        self.depths = std::array::from_fn(|i| (theirs[i] / ours[i]).clamp(0.7, 1.4));
    }

    fn fit_curve(&mut self, pairs: &[Pair], strengths: &[f32], gain: f32) {
        let (mut push, mut weight) = ([0.0f32; KNOTS], [0.0f32; KNOTS]);
        for (pair, strength) in pairs.iter().zip(strengths) {
            let light = self.light(pair.light);
            for c in 0..3 {
                let shown = encode(compress(light[c], gain));
                let miss = encode(pair.wanted[c]) - self.tone(shown);
                let x = shown.clamp(0.0, 1.0) * (KNOTS - 1) as f32;
                let low = (x as usize).min(KNOTS - 2);
                let part = x - low as f32;
                for (knot, near) in [(low, 1.0 - part), (low + 1, part)] {
                    push[knot] += near * strength * miss;
                    weight[knot] += near * strength;
                }
            }
        }
        // Ít nhất chừng này giữa hai điểm, để vùng sáng và tối không bị ép thành một mức.
        const STEP: f32 = 0.2 / (KNOTS - 1) as f32;
        for i in 1..KNOTS - 1 {
            let moved = self.curve[i] + push[i] / (weight[i] + pairs.len() as f32 * 0.001);
            let highest = 1.0 - (KNOTS - 1 - i) as f32 * STEP;
            self.curve[i] = moved.min(highest).max(self.curve[i - 1] + STEP);
        }
        // Ở vùng rất tối nhiễu lấn át, nên chỉ cho đường cong dốc dần lên, không gồ.
        for i in (1..4).rev() {
            self.curve[i] = self.curve[i].min(self.curve[i + 1] * i as f32 / (i + 1) as f32);
        }
    }

    /// Độ sáng hiển thị trước đường cong.
    fn untone(&self, shown: f32) -> f32 {
        let low = (0..KNOTS - 2).find(|i| self.curve[i + 1] >= shown).unwrap_or(KNOTS - 2);
        let part = (shown - self.curve[low]) / (self.curve[low + 1] - self.curve[low]);
        (low as f32 + part.clamp(0.0, 1.0)) / (KNOTS - 1) as f32
    }

    /// Bình phương tối thiểu có trọng số, bị kéo về "không đổi": sắc nào ảnh không có thì gần như để yên.
    fn fit_matrix(&mut self, pairs: &[Pair], strengths: &[f32], gain: f32) {
        let hold = pairs.len() as f32 * HOLD;
        for c in 0..3 {
            let others = [(c + 1) % 3, (c + 2) % 3];
            let (mut a, mut b) = ([[hold, 0.0], [0.0, hold]], [0.0; 2]);
            for (Pair { light, wanted, .. }, strength) in pairs.iter().zip(strengths) {
                let shown = encode(wanted[c]);
                // Gần đen hoặc gần cháy thì không còn nói đúng về màu.
                if !(0.03..0.97).contains(&shown) {
                    continue;
                }
                let target = uncompress(decode(self.untone(shown)), gain);
                // Sai số tương đối, vì mắt nhìn vậy.
                let weight = strength / (target + 0.02).powi(2);
                let x = others.map(|other| light[other] - light[c]);
                for i in 0..2 {
                    (0..2).for_each(|j| a[i][j] += weight * x[i] * x[j]);
                    b[i] += weight * x[i] * (target - light[c]);
                }
            }
            let det = a[0][0] * a[1][1] - a[0][1] * a[1][0];
            let found = [(b[0] * a[1][1] - b[1] * a[0][1]) / det, (b[1] * a[0][0] - b[0] * a[1][0]) / det];
            let found = found.map(|v| v.clamp(-MOST, MOST));
            self.matrix[c][others[0]] = found[0];
            self.matrix[c][others[1]] = found[1];
            self.matrix[c][c] = 1.0 - found[0] - found[1];
        }
    }

    /// Trên ánh sáng tuyến tính, trước mọi thanh chỉnh.
    pub fn light(&self, pixel: [f32; 3]) -> [f32; 3] {
        self.matrix.map(|row| (row[0] * pixel[0] + row[1] * pixel[1] + row[2] * pixel[2]).max(0.0))
    }

    /// Trên độ sáng hiển thị, ngay sau khi nén vùng sáng.
    pub fn tone(&self, shown: f32) -> f32 {
        let x = shown.clamp(0.0, 1.0) * (KNOTS - 1) as f32;
        let low = (x as usize).min(KNOTS - 2);
        self.curve[low] + (self.curve[low + 1] - self.curve[low]) * (x - low as f32)
    }

    /// Như `tone`, nhưng nhả dần về đường thẳng ở vùng người dùng đang cứu (0..1): máy ép vùng tối
    /// và vùng sáng lại cho đậm đà, và chi tiết nằm ở đó.
    pub fn eased(&self, shown: f32, dark: f32, bright: f32) -> f32 {
        let toned = self.tone(shown);
        let free = dark * smooth((0.5 - shown) / 0.3) + bright * smooth((shown - 0.5) / 0.3);
        toned + (shown - toned) * free
    }

    /// Trên màu hiển thị, sau các thanh sáng và trước màu phim.
    pub fn colour(&self, shown: [f32; 3]) -> [f32; 3] {
        let [l, a, b] = to_oklab(shown.map(decode));
        let (low, high, part) = hue([l, a, b]);
        let depth = self.depths[low] + (self.depths[high] - self.depths[low]) * part;
        in_gamut([l, a * depth, b * depth]).map(|v| encode(v.clamp(0.0, 1.0)))
    }
}

/// Mức kéo ma trận về "không đổi", cho mỗi ô.
const HOLD: f32 = 0.002;

/// Hai nấc sắc kề màu này, và nó ở đâu giữa hai nấc.
fn hue([_, a, b]: [f32; 3]) -> (usize, usize, f32) {
    let at = b.atan2(a).to_degrees().rem_euclid(360.0) / (360.0 / HUES as f32);
    let low = at as usize % HUES;
    (low, (low + 1) % HUES, at.fract())
}

fn chroma([_, a, b]: [f32; 3]) -> f32 {
    a.hypot(b)
}

/// Ngược của `compress`.
fn uncompress(v: f32, gain: f32) -> f32 {
    let white = gain.max(1.0).powi(2);
    let half = (1.0 - v) * white / 2.0;
    ((half * half + v * white).sqrt() - half) / gain
}

/// Sắc nào chiếm nhiều ảnh thì mỗi ô nói nhỏ lại, để một bức tường không lấn hết các màu khác.
fn strengths(pairs: &[Pair]) -> Vec<f32> {
    let hue = |pair: &Pair| {
        let lab = to_oklab(pair.wanted);
        if chroma(lab) < 0.04 { 12 } else { (lab[2].atan2(lab[1]).to_degrees().rem_euclid(360.0) / 30.0) as usize % 12 }
    };
    let hues: Vec<usize> = pairs.iter().map(hue).collect();
    let mut counts = [0.0f32; 13];
    hues.iter().for_each(|hue| counts[*hue] += 1.0);
    hues.iter().map(|hue| (pairs.len() as f32 / 13.0 / counts[*hue]).sqrt()).collect()
}

/// Các ô ở phần giữa ảnh. Góc bị tối và méo theo ống kính, mà máy có thể đã sửa trong JPEG.
/// Trống khi hai ảnh không cùng khung hình.
pub fn pairs(pixels: &[[f32; 3]], width: usize, height: usize, camera: &RgbImage) -> Vec<Pair> {
    let (across, down) = (camera.width() as usize, camera.height() as usize);
    if across != width || down != height {
        return Vec::new();
    }
    let linear: Vec<f32> = (0..=255).map(|v| decode(v as f32 / 255.0)).collect();
    let bytes = camera.as_raw();
    let (columns, rows) = (width / TILE, height / TILE);
    let central = |i: &usize| {
        let away = |at: usize, count: usize| (at as f32 + 0.5) / count as f32 * 2.0 - 1.0;
        away(i % columns, columns).powi(2) + away(i / columns, rows).powi(2) < 1.0
    };
    let tile = |i: usize| {
        let (left, top) = (i % columns * TILE, i / columns * TILE);
        let (mut ours, mut theirs) = ([0.0; 3], [0.0; 3]);
        for y in (top..top + TILE).step_by(2) {
            for x in (left..left + TILE).step_by(2) {
                let at = y * width + x;
                for c in 0..3 {
                    ours[c] += pixels[at][c];
                    theirs[c] += linear[bytes[at * 3 + c] as usize];
                }
            }
        }
        let count = (TILE * TILE / 4) as f32;
        let point = |i: usize| pixels[(top + i / 5 * 8 + 3) * width + left + i % 5 * 8 + 3];
        Pair { light: ours.map(|v| v / count), wanted: theirs.map(|v| v / count), points: (0..25).map(point).collect() }
    };
    (0..columns * rows).into_par_iter().filter(central).map(tile).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const GAIN: f32 = 2.5;

    /// Một máy ảnh giả: màu đậm hơn và tương phản hơn app.
    fn camera(light: [f32; 3]) -> [f32; 3] {
        let m = [[1.3, -0.2, -0.1], [-0.15, 1.25, -0.1], [-0.05, -0.3, 1.35]];
        m.map(|row: [f32; 3]| {
            let v = encode(compress((0..3).map(|c| row[c] * light[c]).sum::<f32>().max(0.0), GAIN));
            decode((v + 0.25 * v * (1.0 - v) * (2.0 * v - 1.0)).clamp(0.0, 1.0))
        })
    }

    fn pair(light: [f32; 3], wanted: [f32; 3]) -> Pair {
        Pair { light, wanted, points: vec![light] }
    }

    /// Nhiều độ sáng của một màu.
    fn shades(colour: [f32; 3], count: usize) -> Vec<Pair> {
        let shade = |i| colour.map(|v| v * 0.8 * ((i + 1) as f32 / count as f32).powi(2));
        (0..count).map(shade).map(|light| pair(light, camera(light))).collect()
    }

    fn scene() -> Vec<Pair> {
        let colours =
            [[1.0, 1.0, 1.0], [1.0, 0.6, 0.4], [1.0, 0.4, 0.35], [0.5, 0.9, 0.4], [0.4, 0.6, 1.0], [0.9, 0.85, 0.4]];
        colours.iter().flat_map(|colour| shades(*colour, 200)).collect()
    }

    /// Sai lệch trung bình với máy ảnh, × 100.
    fn off(pairs: &[Pair], learned: Option<&Match>) -> f32 {
        let one = |Pair { light, wanted, .. }: &Pair| {
            let light = learned.map_or(*light, |m| m.light(*light));
            let shown = light.map(|v| encode(compress(v, GAIN))).map(|v| learned.map_or(v, |m| m.tone(v)));
            let shown = learned.map_or(shown, |m| m.colour(shown));
            let (a, b) = (to_oklab(shown.map(decode)), to_oklab(*wanted));
            (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt() * 100.0
        };
        pairs.iter().map(one).sum::<f32>() / pairs.len() as f32
    }

    #[test]
    fn learns_the_camera_colours() {
        let scene = scene();
        let learned = Match::learn(&scene, GAIN).expect("học được");
        let (before, after) = (off(&scene, None), off(&scene, Some(&learned)));
        assert!(after < 1.0 && after < before / 4.0, "{before} -> {after}");

        // EC5: đen vẫn đen, trắng vẫn trắng, xám vẫn xám, và không mức nào bị gộp với mức kế.
        assert_eq!((learned.tone(0.0), learned.tone(1.0)), (0.0, 1.0));
        for i in 0..255 {
            let (a, b) = (learned.tone(i as f32 / 255.0), learned.tone((i + 1) as f32 / 255.0));
            assert!(b - a > 0.0004 && b - a < 0.02, "{i}: {a} {b}");
        }
        // Cứu vùng sáng không động tới vùng tối, và ngược lại.
        assert_eq!(
            (learned.eased(0.1, 0.0, 1.0), learned.eased(0.9, 1.0, 0.0)),
            (learned.tone(0.1), learned.tone(0.9))
        );
        assert_eq!((learned.eased(0.1, 1.0, 0.0), learned.eased(0.9, 0.0, 1.0)), (0.1, 0.9));
        let grey = learned.light([0.3; 3]);
        assert!(grey.iter().all(|v| (v - 0.3).abs() < 1e-4), "{grey:?}");

        // EC2: máy chụp đen trắng.
        let flat = |light: [f32; 3]| [0.2126 * light[0] + 0.7152 * light[1] + 0.0722 * light[2]; 3];
        let mono: Vec<Pair> = scene.iter().map(|p| pair(p.light, flat(p.wanted))).collect();
        assert_eq!(Match::learn(&mono, GAIN), None);
        // EC3: JPEG của một ảnh khác, hoặc không có gì để học.
        let other: Vec<Pair> = scene.iter().zip(scene.iter().rev()).map(|(a, b)| pair(a.light, b.wanted)).collect();
        assert_eq!(Match::learn(&other, GAIN), None);
        assert_eq!(Match::learn(&[], GAIN), None);

        // EC4: cảnh toàn cam. Chấm lam không được xa máy ảnh hơn lúc chưa khớp.
        let blue = shades([0.3, 0.5, 1.0], 10);
        let orange = [shades([1.0, 0.6, 0.4], 900), shades([1.0, 0.75, 0.55], 900)].concat();
        for seen in [orange.clone(), [orange, blue.clone()].concat()] {
            let learned = Match::learn(&seen, GAIN).expect("học được");
            assert!(off(&seen, Some(&learned)) < 1.0);
            let (before, after) = (off(&blue, None), off(&blue, Some(&learned)));
            assert!(after <= before, "lam: {before} -> {after}");
        }
    }

    #[test]
    fn corners_do_not_mislead() {
        // EC6: RAW tối góc, JPEG đã được máy sửa.
        let (width, height) = (1200, 800);
        let colours = [[1.0, 1.0, 1.0], [1.0, 0.6, 0.4], [0.5, 0.9, 0.4], [0.4, 0.6, 1.0]];
        let light = |x: usize, y: usize| {
            colours[(x / TILE + y / TILE) % 4].map(|v| v * 0.7 * ((x / TILE % 10 + 1) as f32 / 10.0).powi(2))
        };
        let shot = |dark: f32| -> Vec<[f32; 3]> {
            let one = |i: usize| {
                let (x, y) = (i % width, i / width);
                let away = (x as f32 / 600.0 - 1.0).powi(2) + (y as f32 / 400.0 - 1.0).powi(2);
                light(x, y).map(|v| v * (1.0 - dark * (away / 2.0).powi(2)))
            };
            (0..width * height).map(one).collect()
        };
        let jpeg = RgbImage::from_fn(width as u32, height as u32, |x, y| {
            image::Rgb(camera(light(x as usize, y as usize)).map(|v| (encode(v) * 255.0 + 0.5) as u8))
        });
        let learn = |dark| Match::learn(&pairs(&shot(dark), width, height, &jpeg), GAIN).expect("học được");
        let (even, dark) = (off(&scene(), Some(&learn(0.0))), off(&scene(), Some(&learn(0.4))));
        assert!(even < 1.5 && dark < even + 1.0, "{even} {dark}");
        // Khác khung hình thì không có gì để so.
        assert!(pairs(&shot(0.0), width, height, &RgbImage::new(800, 800)).is_empty());
    }
}
