//! Chín màu phim, dựng theo đặc điểm của các màu Fujifilm. Đây là bản xấp xỉ, không phải dữ liệu của Fujifilm.

use crate::{
    develop::{decode, encode},
    edits::Mixer,
    lang::{Both, both},
};

pub struct Film {
    pub id: &'static str,
    pub name: &'static str,
    pub description: Both,
    /// Đường cong sáng qua các mức 0, ¼, ½, ¾, 1.
    curve: [f32; 5],
    tone: Tone,
}

enum Tone {
    Colour(Colours),
    /// Trọng số đỏ, lục, lam khi đổi sang đen trắng.
    Mono([f32; 3]),
}

struct Colours {
    /// Độ đậm chung.
    chroma: f32,
    /// Phim rực thì giữ lại, 0..1: (da không bị đỏ gắt, trời xanh thẫm không bị bệt).
    spare: (f32, f32),
    /// Màu đậm thì tối đi, như thuốc nhuộm trên phim.
    density: f32,
    /// Theo `HUES`: (xoay sắc tính bằng độ, nhân độ đậm, cộng độ sáng).
    bands: [(f32, f32, f32); 8],
    /// Màu pha vào vùng tối và vùng sáng, theo trục a (lục–hồng) và b (lam–vàng) của OKLab.
    shadows: (f32, f32),
    highlights: (f32, f32),
}

/// Tâm các dải sắc trong OKLCh: hồng, đỏ, cam (da), vàng, lục, lục lam, lam, tím.
const HUES: [f32; 8] = [0.0, 28.0, 58.0, 100.0, 140.0, 195.0, 255.0, 310.0];
const SAME: (f32, f32, f32) = (0.0, 1.0, 0.0);
/// Mỗi dải thuộc về da và trời tới mức nào, theo `Colours::spare`.
const SPARED: [(f32, f32, f32); 8] = [
    (1.0, 0.0, 0.0),
    (1.0, 0.0, 0.0),
    (1.0, 0.0, 0.0),
    (0.0, 0.0, 0.0),
    (0.0, 0.0, 0.0),
    (0.0, 0.3, 0.0),
    (0.0, 1.0, 0.0),
    (0.3, 0.3, 0.0),
];

pub static FILMS: [Film; 9] = [
    Film {
        id: "provia",
        name: "Provia",
        description: both("Trung thực, trong trẻo, hợp mọi ảnh", "True to life and clear, good for any photo"),
        curve: [0.0, 0.22, 0.51, 0.79, 1.0],
        tone: Tone::Colour(Colours {
            chroma: 1.08,
            spare: (0.0, 0.0),
            density: 0.02,
            bands: [SAME, SAME, SAME, SAME, (0.0, 1.03, 0.0), SAME, (0.0, 1.06, -0.005), SAME],
            shadows: (0.0, 0.0),
            highlights: (0.0, 0.0),
        }),
    },
    Film {
        id: "velvia",
        name: "Velvia",
        description: both("Rực rỡ, tương phản mạnh, hợp phong cảnh", "Vivid with strong contrast, good for landscapes"),
        curve: [0.0, 0.185, 0.5, 0.815, 1.0],
        tone: Tone::Colour(Colours {
            chroma: 1.32,
            spare: (1.0, 0.35),
            density: 0.09,
            bands: [
                (0.0, 1.05, 0.0),
                (0.0, 1.06, -0.01),
                (0.0, 0.95, 0.0),
                (0.0, 1.05, 0.0),
                (3.0, 1.12, -0.01),
                (0.0, 1.08, 0.0),
                (2.0, 1.12, -0.02),
                (0.0, 1.08, 0.0),
            ],
            shadows: (0.0, -0.002),
            highlights: (0.0, 0.0),
        }),
    },
    Film {
        id: "astia",
        name: "Astia",
        description: both("Mềm mại, da mịn, hợp chân dung", "Soft with smooth skin, good for portraits"),
        curve: [0.008, 0.25, 0.535, 0.79, 0.998],
        tone: Tone::Colour(Colours {
            chroma: 1.07,
            spare: (0.0, 0.0),
            density: 0.0,
            bands: [
                (0.0, 1.02, 0.0),
                (0.0, 1.0, 0.005),
                (-2.0, 0.92, 0.012),
                SAME,
                (0.0, 1.08, 0.0),
                (0.0, 1.05, 0.0),
                (0.0, 1.08, 0.0),
                SAME,
            ],
            shadows: (0.001, 0.0),
            highlights: (0.001, 0.001),
        }),
    },
    Film {
        id: "classic-chrome",
        name: "Classic Chrome",
        description: both("Trầm, ít màu, chất phóng sự", "Muted, less colour, a documentary feel"),
        curve: [0.0, 0.215, 0.475, 0.745, 0.975],
        tone: Tone::Colour(Colours {
            chroma: 0.8,
            spare: (0.0, 0.0),
            density: 0.06,
            bands: [
                (0.0, 0.9, 0.0),
                (3.0, 1.0, -0.005),
                (0.0, 0.88, 0.0),
                (-6.0, 0.8, 0.0),
                (-9.0, 0.66, -0.01),
                (0.0, 0.88, 0.0),
                (-9.0, 0.95, -0.03),
                (0.0, 0.85, 0.0),
            ],
            shadows: (0.0, -0.002),
            highlights: (0.0, 0.002),
        }),
    },
    Film {
        id: "classic-neg",
        name: "Classic Negative",
        description: both(
            "Hoài cổ như phim âm bản, tối ngả lục lam, sáng ngả ấm",
            "Nostalgic like negative film: teal shadows, warm highlights",
        ),
        curve: [0.018, 0.2, 0.49, 0.79, 0.988],
        tone: Tone::Colour(Colours {
            chroma: 0.9,
            spare: (0.0, 0.0),
            density: 0.05,
            bands: [
                (0.0, 1.05, 0.0),
                (-4.0, 1.12, -0.01),
                (-2.0, 0.92, 0.0),
                (-5.0, 0.82, 0.0),
                (14.0, 0.72, -0.03),
                (0.0, 0.85, -0.01),
                (-14.0, 0.8, -0.01),
                (0.0, 0.85, 0.0),
            ],
            shadows: (-0.014, -0.004),
            highlights: (0.003, 0.012),
        }),
    },
    Film {
        id: "pro-neg-std",
        name: "Pro Neg Std",
        description: both("Dịu, sắc độ da êm, hợp ánh sáng trong phòng", "Gentle skin tones, good for indoor light"),
        curve: [0.014, 0.25, 0.51, 0.76, 0.985],
        tone: Tone::Colour(Colours {
            chroma: 0.86,
            spare: (0.0, 0.0),
            density: 0.0,
            bands: [SAME, (0.0, 0.96, 0.0), (0.0, 0.92, 0.005), SAME, (2.0, 0.92, 0.0), SAME, (0.0, 0.94, 0.0), SAME],
            shadows: (0.0, 0.0),
            highlights: (0.0, 0.001),
        }),
    },
    Film {
        id: "eterna",
        name: "Eterna",
        description: both("Chất điện ảnh, nhạt màu, tương phản thấp", "Cinematic, pale colour, low contrast"),
        curve: [0.045, 0.27, 0.49, 0.7, 0.93],
        tone: Tone::Colour(Colours {
            chroma: 0.68,
            spare: (0.0, 0.0),
            density: 0.0,
            bands: [SAME, SAME, SAME, (0.0, 0.92, 0.0), (6.0, 0.88, 0.0), SAME, (-4.0, 0.95, 0.0), SAME],
            shadows: (-0.003, -0.005),
            highlights: (0.0, 0.001),
        }),
    },
    Film {
        id: "nostalgic-neg",
        name: "Nostalgic Negative",
        description: both("Ấm, vùng sáng ngả hổ phách như ảnh album cũ", "Warm, amber highlights like an old album"),
        curve: [0.012, 0.235, 0.52, 0.785, 0.99],
        tone: Tone::Colour(Colours {
            chroma: 0.98,
            spare: (0.0, 0.0),
            density: 0.03,
            bands: [
                SAME,
                (3.0, 1.05, 0.0),
                (2.0, 1.0, 0.0),
                (-6.0, 1.05, 0.0),
                (-6.0, 0.82, 0.0),
                (0.0, 0.85, 0.0),
                (-7.0, 0.76, 0.0),
                (0.0, 0.9, 0.0),
            ],
            shadows: (0.004, 0.006),
            highlights: (0.006, 0.03),
        }),
    },
    Film {
        id: "acros",
        name: "Acros",
        description: both("Đen trắng, chuyển sắc mịn, đen sâu", "Black and white, smooth tones, deep blacks"),
        curve: [0.0, 0.2, 0.5, 0.8, 1.0],
        tone: Tone::Mono([0.3, 0.56, 0.14]),
    },
];

pub fn by_id(id: &str) -> Option<&'static Film> {
    FILMS.iter().find(|film| film.id == id)
}

impl Film {
    /// Màu hiển thị (sRGB 0..1) sau khi qua phim này.
    pub fn colour(&self, rgb: [f32; 3]) -> [f32; 3] {
        let colours = match &self.tone {
            Tone::Mono(weights) => {
                let grey = (0..3).map(|c| weights[c] * decode(rgb[c])).sum::<f32>();
                return [curve(&self.curve, encode(grey)); 3];
            }
            Tone::Colour(colours) => colours,
        };
        let [mut l, mut a, mut b] = to_oklab(rgb.map(|v| decode(curve(&self.curve, v))));
        let (turn, depth, light) = band(&HUES, &colours.bands, b.atan2(a).to_degrees());
        let chroma = a.hypot(b);
        // Màu gần xám thì sắc không rõ, nên tác động tăng dần theo độ đậm.
        let sure = (chroma / 0.06).min(1.0);
        let (sin, cos) = (turn.to_radians() * sure).sin_cos();
        let mut scale = colours.chroma * (1.0 + (depth - 1.0) * sure);
        let (skin, sky, _) = band(&HUES, &SPARED, b.atan2(a).to_degrees());
        scale += (1.0 - scale) * colours.spare.0 * skin * (1.0 - smooth((chroma - 0.09) / 0.09));
        scale *= 1.0 - colours.spare.1 * sky * smooth((chroma - 0.09) / 0.07);
        (a, b) = ((a * cos - b * sin) * scale, (a * sin + b * cos) * scale);
        l += (light * sure - colours.density * chroma) * l;
        // Đen tuyền và trắng tinh không bị pha màu.
        let (dark, bright) =
            ((1.0 - l).max(0.0).powi(2) * (l * 5.0).min(1.0), l * l * ((1.0 - l) * 6.0).clamp(0.0, 1.0));
        a += colours.shadows.0 * dark * 2.0 + colours.highlights.0 * bright * 2.0;
        b += colours.shadows.1 * dark * 2.0 + colours.highlights.1 * bright * 2.0;
        in_gamut([l, a, b]).map(encode)
    }
}

/// Tám màu chỉnh riêng được, theo góc sắc OKLCh: đỏ, cam, vàng, lục, lam ngọc, lam, tím, hồng.
pub const MIXED: [f32; 8] = [27.0, 55.0, 100.0, 142.0, 195.0, 255.0, 302.0, 345.0];

/// Đổi riêng từng màu; màu xám đứng yên.
pub fn remix(rgb: [f32; 3], mixer: &Mixer) -> [f32; 3] {
    let [l, a, b] = to_oklab(rgb.map(decode));
    let (turn, depth, light) =
        band(&MIXED, &mixer.map(|[hue, depth, light]| (hue, depth, light)), b.atan2(a).to_degrees());
    let chroma = a.hypot(b);
    let sure = smooth((chroma - 0.01) / 0.06);
    let (sin, cos) = (turn / 100.0 * 35.0 * sure).to_radians().sin_cos();
    let depth = depth / 100.0 * sure;
    let scale = 1.0 + if depth < 0.0 { depth } else { depth * 0.9 };
    let l = l * (1.0 + light / 100.0 * 0.28 * sure);
    in_gamut([l.min(1.0), (a * cos - b * sin) * scale, (a * sin + b * cos) * scale]).map(encode)
}

/// Đổi độ đậm màu: −1 thì hết màu, 0 giữ nguyên.
pub fn saturate(rgb: [f32; 3], amount: f32) -> [f32; 3] {
    if amount == 0.0 {
        return rgb;
    }
    let [l, a, b] = to_oklab(rgb.map(decode));
    let scale = 1.0 + if amount < 0.0 { amount } else { amount * 0.8 };
    in_gamut([l, a * scale, b * scale]).map(encode)
}

/// Chuyển êm từ 0 tới 1.
pub fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Đường cong đơn điệu, trơn, qua năm mức cách đều.
fn curve(points: &[f32; 5], x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0) * 4.0;
    let i = (x as usize).min(3);
    let t = x - i as f32;
    let slope = |i: usize| points[i + 1] - points[i];
    let tangent = |i: usize| match i {
        0 => slope(0),
        4 => slope(3),
        _ => 2.0 * slope(i - 1) * slope(i) / (slope(i - 1) + slope(i)),
    };
    let (t2, t3) = (t * t, t * t * t);
    points[i] * (2.0 * t3 - 3.0 * t2 + 1.0)
        + tangent(i) * (t3 - 2.0 * t2 + t)
        + points[i + 1] * (3.0 * t2 - 2.0 * t3)
        + tangent(i + 1) * (t3 - t2)
}

/// Thông số ở một góc sắc, chuyển êm giữa hai dải gần nhất.
fn band(hues: &[f32; 8], bands: &[(f32, f32, f32); 8], hue: f32) -> (f32, f32, f32) {
    let hue = hue.rem_euclid(360.0);
    let i = hues.iter().rposition(|&h| h <= hue).unwrap_or(7);
    let next = (i + 1) % 8;
    let width = (hues[next] - hues[i]).rem_euclid(360.0);
    let t = (hue - hues[i]).rem_euclid(360.0) / width;
    let t = t * t * (3.0 - 2.0 * t);
    let blend = |a: f32, b: f32| a + (b - a) * t;
    let (a, b) = (bands[i], bands[next]);
    (blend(a.0, b.0), blend(a.1, b.1), blend(a.2, b.2))
}

fn to_oklab([r, g, b]: [f32; 3]) -> [f32; 3] {
    let l = (0.41222146 * r + 0.53633255 * g + 0.051445995 * b).cbrt();
    let m = (0.2119035 * r + 0.6806995 * g + 0.10739696 * b).cbrt();
    let s = (0.08830246 * r + 0.28171885 * g + 0.6299787 * b).cbrt();
    [
        0.21045426 * l + 0.7936178 * m - 0.004072047 * s,
        1.9779985 * l - 2.4285922 * m + 0.4505937 * s,
        0.025904037 * l + 0.78277177 * m - 0.80867577 * s,
    ]
}

fn from_oklab([l, a, b]: [f32; 3]) -> [f32; 3] {
    let x = (l + 0.39633778 * a + 0.21580376 * b).powi(3);
    let y = (l - 0.105561346 * a - 0.06385417 * b).powi(3);
    let z = (l - 0.08948418 * a - 1.2914855 * b).powi(3);
    [
        4.0767417 * x - 3.3077116 * y + 0.23096994 * z,
        -1.268438 * x + 2.6097574 * y - 0.34131938 * z,
        -0.0041960863 * x - 0.7034186 * y + 1.7076147 * z,
    ]
}

/// Về sRGB tuyến tính. Màu đậm quá mức hiển thị thì giảm độ đậm chứ không cắt kênh, để không đổi sắc.
fn in_gamut([l, a, b]: [f32; 3]) -> [f32; 3] {
    let at = |amount: f32| from_oklab([l, a * amount, b * amount]);
    let fits = |p: [f32; 3]| p.iter().all(|v| (-0.0005..=1.0005).contains(v));
    let full = at(1.0);
    let colour = if fits(full) {
        full
    } else {
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..12 {
            let middle = (low + high) / 2.0;
            if fits(at(middle)) { low = middle } else { high = middle }
        }
        at(low)
    };
    colour.map(|v| v.clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        develop::{decode, develop, luma},
        edits::Params,
        photo::Photo,
    };

    const GREEN: [f32; 3] = [0.35, 0.5, 0.2];
    const RED: [f32; 3] = [0.7, 0.2, 0.18];
    const SKY: [f32; 3] = [0.4, 0.55, 0.8];
    const SKIN: [f32; 3] = [0.85, 0.65, 0.55];

    fn film(id: &str) -> &'static Film {
        by_id(id).unwrap_or_else(|| panic!("chưa có {id}"))
    }

    /// Đủ màu, từ đen tới trắng.
    fn chart(gain: f32) -> Photo {
        let step = |i: usize| decode(i as f32 / 15.0);
        let pixels = (0..4096).map(|i| [step(i % 16), step(i / 16 % 16), step(i / 256)]).collect();
        Photo { width: 64, height: 64, pixels, gain }
    }

    fn with(film: &str, strength: f32) -> Params {
        Params { film: film.into(), strength, ..Params::default() }
    }

    /// Độ đậm: khoảng cách giữa kênh mạnh nhất và yếu nhất.
    fn depth(p: [f32; 3]) -> f32 {
        p.iter().copied().fold(0.0, f32::max) - p.iter().copied().fold(1.0, f32::min)
    }

    fn contrast(film: &Film) -> f32 {
        luma(film.colour([0.75; 3])) - luma(film.colour([0.25; 3]))
    }

    #[test]
    fn no_strength_is_no_film() {
        for gain in [1.0, 2.5] {
            let photo = chart(gain);
            let plain = develop(&photo, &Params::default());
            assert!(develop(&photo, &with("velvia", 0.0)) == plain, "cường độ 0%");
            assert!(develop(&photo, &with("khong-co", 100.0)) == plain, "màu phim lạ");
            let (half, full) = (develop(&photo, &with("velvia", 50.0)), develop(&photo, &with("velvia", 100.0)));
            assert!(half != plain && half != full);
            for ((p, h), f) in plain.as_raw().iter().zip(half.as_raw()).zip(full.as_raw()) {
                let middle = (*p as f32 + *f as f32) / 2.0;
                assert!((*h as f32 - middle).abs() <= 1.5, "50% nằm giữa: {p} {h} {f}");
            }
        }
    }

    #[test]
    fn mixer_changes_one_colour() {
        const SKY_BLUE: usize = 5;
        let one = |colour: usize, change: [f32; 3]| {
            let mut mixer = Mixer::default();
            mixer[colour] = change;
            Params { mixer, ..Params::default() }
        };
        let shown = |rgb: [f32; 3], params: &Params| {
            let photo = Photo { width: 1, height: 1, pixels: vec![rgb.map(decode)], gain: 1.0 };
            develop(&photo, params).get_pixel(0, 0).0.map(|v| v as f32 / 255.0)
        };
        let far = |a: [f32; 3], b: [f32; 3]| (0..3).map(|c| (a[c] - b[c]).abs()).fold(0.0, f32::max);
        let plain = |rgb| shown(rgb, &Params::default());

        let deep = one(SKY_BLUE, [0.0, 80.0, 0.0]);
        assert!(depth(shown(SKY, &deep)) > depth(plain(SKY)) * 1.2);
        for other in [GREEN, RED, SKIN, [0.5; 3]] {
            assert!(far(shown(other, &deep), plain(other)) < 0.02, "{other:?}");
        }
        assert!(depth(shown(SKY, &one(SKY_BLUE, [0.0, -100.0, 0.0]))) < depth(plain(SKY)) * 0.4);
        assert!(luma(shown(SKY, &one(SKY_BLUE, [0.0, 0.0, -80.0]))) < luma(plain(SKY)) - 0.06);
        assert!(luma(shown(SKY, &one(SKY_BLUE, [0.0, 0.0, 80.0]))) > luma(plain(SKY)) + 0.05);
        // Đỏ kéo sang phải thì ngả cam, sang trái thì ngả hồng.
        let turned = |by| shown(RED, &one(0, [by, 0.0, 0.0]));
        assert!(turned(80.0)[1] > plain(RED)[1] + 0.03 && turned(-80.0)[2] > plain(RED)[2] + 0.03);
        // Xám đứng yên dù mọi màu đều bị đổi.
        let all = Params { mixer: [[100.0, 100.0, 100.0]; 8], ..Params::default() };
        for grey in [0.1, 0.5, 0.9] {
            assert!(far(shown([grey; 3], &all), plain([grey; 3])) < 0.01);
        }
        // Đen trắng: trời tối đi như đặt kính lọc đỏ trước ống kính.
        let acros = |params: Params| shown(SKY, &Params { film: "acros".into(), ..params });
        assert!(acros(one(SKY_BLUE, [0.0, 0.0, -80.0]))[0] < acros(Params::default())[0] - 0.05);
    }

    #[test]
    fn acros_has_no_colour() {
        let shown = develop(&chart(1.0), &with("acros", 100.0));
        assert!(shown.pixels().all(|p| p.0[0] == p.0[1] && p.0[1] == p.0[2]));
        let levels: std::collections::HashSet<u8> = shown.pixels().map(|p| p.0[0]).collect();
        assert!(levels.len() > 100, "vẫn đủ sắc độ: {}", levels.len());
        assert_eq!(depth(film("acros").colour(RED)), 0.0);
    }

    #[test]
    fn velvia_spares_deep_colours_and_skin() {
        // Màu lấy từ ảnh thật của EOS M3: trời xanh thẫm và da dưới đèn.
        let from = |rgb: [f32; 3]| rgb.map(|v| v / 255.0);
        for sky in [[20.0, 73.0, 143.0], [30.0, 87.0, 166.0]].map(from) {
            let shown = film("velvia").colour(sky);
            assert!(shown[0] > sky[0] * 0.4, "trời bị bệt: {shown:?}");
        }
        for skin in [[182.0, 116.0, 117.0], [195.0, 137.0, 132.0]].map(from) {
            let shown = film("velvia").colour(skin);
            assert!(depth(shown) < depth(skin) * 1.45, "da quá đậm: {shown:?}");
        }
    }

    #[test]
    fn films_keep_their_character() {
        let ids: Vec<&str> = FILMS.iter().map(|f| f.id).collect();
        assert_eq!(
            ids,
            [
                "provia",
                "velvia",
                "astia",
                "classic-chrome",
                "classic-neg",
                "pro-neg-std",
                "eterna",
                "nostalgic-neg",
                "acros"
            ]
        );
        let depth_of = |id: &str, p| depth(film(id).colour(p));
        for patch in [GREEN, RED, SKY] {
            assert!(depth_of("velvia", patch) > depth_of("provia", patch) * 1.1, "Velvia rực nhất: {patch:?}");
            assert!(
                depth_of("classic-chrome", patch) < depth_of("provia", patch) * 0.95,
                "Classic Chrome trầm: {patch:?}"
            );
            assert!(depth_of("eterna", patch) < depth_of("provia", patch) * 0.85, "Eterna nhạt: {patch:?}");
        }
        assert!(depth_of("classic-chrome", GREEN) / depth(GREEN) < depth_of("classic-chrome", RED) / depth(RED));
        assert!(FILMS.iter().all(|f| f.id == "eterna" || contrast(f) > contrast(film("eterna"))), "Eterna êm nhất");
        assert!(contrast(film("velvia")) > contrast(film("astia")), "Astia mềm hơn Velvia");
        let [r, _, b] = film("nostalgic-neg").colour([0.75; 3]);
        assert!(r > b + 0.03, "Nostalgic Negative: vùng sáng ngả hổ phách");
        let [r, g, b] = film("classic-neg").colour([0.2; 3]);
        assert!(g > r && b > r, "Classic Negative: vùng tối ngả lục lam");
        for f in &FILMS {
            assert!(!f.name.is_empty() && !f.description.vi.is_empty());
            let [skin, white, black] = [SKIN, [1.0; 3], [0.0; 3]].map(|p| f.colour(p));
            assert!(f.id == "acros" || skin[0] > skin[1] && skin[1] > skin[2], "{}: da vẫn là màu da {skin:?}", f.id);
            assert!(depth(white) < 0.02 && luma(white) > 0.8, "{}: trắng vẫn trắng {white:?}", f.id);
            assert!(luma(black) < 0.08, "{}: đen vẫn đen {black:?}", f.id);
            let ramp: Vec<f32> = (0..=20).map(|i| luma(f.colour([i as f32 / 20.0; 3]))).collect();
            assert!(ramp.windows(2).all(|w| w[1] > w[0]), "{}: sáng hơn thì không được tối đi", f.id);
        }
    }
}
