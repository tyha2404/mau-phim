//! Số đo dải sáng và dải màu của một ảnh, để AI không chỉ chỉnh bằng mắt.

use image::RgbImage;

use crate::{develop::decode, film};

/// Tên tám nhóm màu, theo `film::MIXED`.
pub const COLOURS: [&str; 8] = ["đỏ", "cam (da)", "vàng", "xanh lá", "lục lam", "xanh lam", "tím", "hồng"];

#[derive(Clone, Debug, PartialEq)]
pub struct Measured {
    /// Phần trăm điểm ảnh ở mỗi phần tư dải sáng, từ tối tới sáng.
    pub quarters: [f32; 4],
    /// Phần trăm bết đen và cháy trắng.
    pub crushed: f32,
    pub clipped: f32,
    /// Điểm đen (1% tối nhất), giữa, điểm trắng (1% sáng nhất), 0..255.
    pub black: f32,
    pub middle: f32,
    pub white: f32,
    /// Ám màu của những chỗ gần xám, theo hai trục của OKLab ×100: lục–hồng, lam–vàng.
    pub cast: [f32; 2],
    /// Mỗi nhóm màu: phần trăm ảnh, độ đậm, độ sáng.
    pub colours: [[f32; 3]; 8],
}

pub fn measure(image: &RgbImage) -> Measured {
    let total = (image.width() * image.height()).max(1) as f32;
    let mut levels = [0u32; 256];
    let mut greys = [0.0f32; 3];
    let mut sums = [[0.0f32; 3]; 8];
    for pixel in image.pixels() {
        let rgb = pixel.0.map(|v| f32::from(v) / 255.0);
        let luma = 0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2];
        levels[(luma * 255.0).round() as usize] += 1;
        let [l, a, b] = film::to_oklab(rgb.map(decode));
        let chroma = a.hypot(b);
        // Chỗ gần xám và không quá tối, quá sáng mới nói lên ánh sáng bị ngả màu gì.
        if chroma < 0.08 && (0.15..0.97).contains(&l) {
            greys = [greys[0] + a, greys[1] + b, greys[2] + 1.0];
        }
        if chroma > 0.03 {
            let hue = b.atan2(a).to_degrees().rem_euclid(360.0);
            let far = |centre: f32| (hue - centre + 180.0).rem_euclid(360.0) - 180.0;
            let near = (0..8).min_by(|&x, &y| far(film::MIXED[x]).abs().total_cmp(&far(film::MIXED[y]).abs()));
            let sum = &mut sums[near.unwrap_or(0)];
            *sum = [sum[0] + 1.0, sum[1] + chroma, sum[2] + l];
        }
    }
    let share = |range: std::ops::Range<usize>| levels[range].iter().sum::<u32>() as f32 * 100.0 / total;
    // Mức sáng mà `part` số điểm ảnh nằm ở đó hoặc tối hơn.
    let level = |part: f32| {
        let mut seen = 0;
        let at = levels.iter().position(|count| {
            seen += count;
            seen as f32 >= total * part
        });
        at.unwrap_or(255) as f32
    };
    Measured {
        quarters: [share(0..64), share(64..128), share(128..192), share(192..256)],
        crushed: share(0..3),
        clipped: share(253..256),
        black: level(0.01),
        middle: level(0.5),
        white: level(0.99),
        cast: if greys[2] > 0.0 { [greys[0], greys[1]].map(|v| v / greys[2] * 100.0) } else { [0.0; 2] },
        colours: sums.map(
            |[n, chroma, light]| {
                if n == 0.0 { [0.0; 3] } else { [n * 100.0 / total, chroma / n * 100.0, light / n * 100.0] }
            },
        ),
    }
}

impl Measured {
    /// Viết cho AI đọc.
    pub fn describe(&self) -> String {
        let [q1, q2, q3, q4] = self.quarters;
        let colours: Vec<String> = self
            .colours
            .iter()
            .zip(COLOURS)
            .filter(|([share, ..], _)| *share >= 1.0)
            .map(|([share, depth, light], name)| format!("{name} {share:.0}% (đậm {depth:.0}, sáng {light:.0})"))
            .collect();
        format!(
            "Dải sáng (0..255): điểm đen {:.0}, giữa {:.0}, điểm trắng {:.0}; từ tối tới sáng theo phần tư \
             {q1:.0}% / {q2:.0}% / {q3:.0}% / {q4:.0}%; bết đen {:.1}%, cháy trắng {:.1}%.\n\
             Dải màu: ám ở chỗ gần xám: lục(-)/hồng(+) {:.1}, lam(-)/vàng(+) {:.1} (trong ±1.5 là gần như không ám); \
             các nhóm màu: {}.",
            self.black,
            self.middle,
            self.white,
            self.crushed,
            self.clipped,
            self.cast[0],
            self.cast[1],
            if colours.is_empty() { "gần như không có màu".to_string() } else { colours.join(", ") },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(rgb: [u8; 3]) -> RgbImage {
        RgbImage::from_pixel(40, 40, image::Rgb(rgb))
    }

    #[test]
    fn measures_light_and_colour() {
        // Nửa đen kịt, nửa trắng xoá.
        let torn = RgbImage::from_fn(40, 40, |x, _| image::Rgb([if x < 20 { 0 } else { 255 }; 3]));
        let m = measure(&torn);
        assert_eq!((m.crushed, m.clipped, m.black, m.white), (50.0, 50.0, 0.0, 255.0));
        assert_eq!(m.quarters, [50.0, 0.0, 0.0, 50.0]);
        // Xám thì không ám; xám ngả vàng thì ám ấm, và không bị coi là cháy.
        let grey = measure(&flat([128; 3]));
        assert!(grey.cast[0].abs() < 0.5 && grey.cast[1].abs() < 0.5, "{:?}", grey.cast);
        assert_eq!((grey.black, grey.white, grey.clipped, grey.crushed), (128.0, 128.0, 0.0, 0.0));
        assert!(measure(&flat([140, 128, 112])).cast[1] > 2.0, "ám vàng");
        // Màu đậm được tính vào đúng nhóm.
        let blue = measure(&flat([40, 90, 220]));
        let [share, depth, light] = blue.colours[5];
        assert!(share > 99.0 && depth > 10.0 && light > 20.0, "{:?}", blue.colours);
        let said = blue.describe();
        assert!(said.contains("Dải sáng") && said.contains("xanh lam 100%"), "{said}");
        // Ảnh một màu (hoàng hôn, đêm) vẫn đo được mà không hỏng.
        assert_eq!(measure(&flat([0; 3])).crushed, 100.0);
    }
}
