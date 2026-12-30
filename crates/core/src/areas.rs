//! Chỉnh riêng từng vùng của ảnh.
//!
//! Toạ độ tính trên ảnh gốc chưa cắt, đơn vị là cạnh dài của nó: cắt hay xoay không làm vùng lệch khỏi cảnh,
//! và vòng tròn vẫn tròn.

use serde::{Deserialize, Serialize};

use crate::{
    develop::{Cube, compress, light_gains, mix},
    film::{saturate, smooth},
    photo::Photo,
};

/// Nhiều hơn thì khó theo dõi, và kéo thanh chậm đi.
pub const MOST: usize = 6;

pub type At = [f32; 2];

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Shape {
    /// Đổi hết mức ở `from` và phía sau nó, nhẹ dần rồi hết ở `to`.
    Fade { from: At, to: At },
    /// Trong vòng, hoặc ngoài vòng khi `outside`.
    Round {
        centre: At,
        radius: f32,
        #[serde(default)]
        outside: bool,
    },
}

/// Màu mà vùng chỉ đổi riêng nó.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Near {
    /// Căn bậc hai của ánh sáng trên ảnh gốc, để chỉnh gì thì phần được chọn cũng không nhảy.
    pub colour: [f32; 3],
    /// Lấy rộng tới đâu, 0..100.
    pub spread: f32,
}

impl Near {
    pub const SPREAD: f32 = 40.0;

    /// Điểm này giống màu mẫu bao nhiêu phần, 0..1.
    fn likeness(&self, pixel: [f32; 3]) -> f32 {
        let split = |[r, g, b]: [f32; 3]| {
            let light = 0.3 * r + 0.59 * g + 0.11 * b;
            [r - light, b - light, light]
        };
        let (a, b) = (split(pixel.map(|v| v.max(0.0).sqrt())), split(self.colour));
        // Sắc nặng hơn sáng: trời đậm ở trên và nhạt ở dưới vẫn là một màu.
        let away = ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (0.3 * (a[2] - b[2])).powi(2)).sqrt();
        // Đầu dưới của thanh cần tinh hơn; đầu trên lấy gần như mọi màu.
        let reach = 0.03 + 0.9 * (self.spread / 100.0).powi(2);
        1.0 - smooth((away / reach - 0.5) / 0.5)
    }

    fn in_range(self) -> Option<Self> {
        let fine = self.colour.iter().all(|v| v.is_finite()) && self.spread.is_finite();
        fine.then(|| Self { colour: self.colour.map(|v| v.clamp(0.0, 4.0)), spread: self.spread.clamp(0.0, 100.0) })
    }
}

/// Màu của ảnh quanh `at`, để làm màu mẫu.
pub fn colour_at(photo: &Photo, at: At) -> [f32; 3] {
    let long = photo.width.max(photo.height) as f32;
    let reach = (long * 0.002).ceil() as isize;
    let near = |v: f32, most: usize| {
        let v = (v * long) as isize;
        (-reach..=reach).map(move |by| (v + by).clamp(0, most as isize - 1) as usize)
    };
    let (mut sum, mut count) = ([0.0; 3], 0.0);
    for y in near(at[1], photo.height) {
        for x in near(at[0], photo.width) {
            let pixel = photo.pixels[y * photo.width + x];
            (0..3).for_each(|c| sum[c] += pixel[c].max(0.0).sqrt());
            count += 1.0;
        }
    }
    sum.map(|v| v / count)
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Area {
    pub shape: Shape,
    #[serde(default)]
    pub exposure: f32,
    #[serde(default)]
    pub temperature: f32,
    #[serde(default)]
    pub saturation: f32,
    /// Có từ bản chỉnh số 5.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub only: Option<Near>,
}

impl Shape {
    /// Điểm này thuộc vùng bao nhiêu phần, 0..1.
    pub fn weight(&self, at: At) -> f32 {
        match self {
            Self::Fade { from, to } => {
                let line = [to[0] - from[0], to[1] - from[1]];
                let long = line[0] * line[0] + line[1] * line[1];
                let along = (at[0] - from[0]) * line[0] + (at[1] - from[1]) * line[1];
                1.0 - smooth(along / long.max(1e-9))
            }
            Self::Round { centre, radius, outside } => {
                let (x, y) = (at[0] - centre[0], at[1] - centre[1]);
                let away = (x * x + y * y).sqrt() / radius;
                let inside = 1.0 - smooth((away - 0.35) / 0.65);
                if *outside { 1.0 - inside } else { inside }
            }
        }
    }

    pub fn inverted(self) -> Self {
        match self {
            Self::Fade { from, to } => Self::Fade { from: to, to: from },
            Self::Round { centre, radius, outside } => Self::Round { centre, radius, outside: !outside },
        }
    }

    /// `None` khi có số không dùng được.
    fn in_range(self) -> Option<Self> {
        let near = |at: At| at.iter().all(|v| v.is_finite()).then(|| at.map(|v| v.clamp(-1.0, 2.0)));
        Some(match self {
            Self::Fade { from, to } => {
                let (from, mut to) = (near(from)?, near(to)?);
                // Hai đầu trùng nhau thì không còn hướng.
                if (to[0] - from[0]).hypot(to[1] - from[1]) < 0.01 {
                    to = [from[0], from[1] + 0.01];
                }
                Self::Fade { from, to }
            }
            Self::Round { centre, radius, outside } if radius.is_finite() => {
                Self::Round { centre: near(centre)?, radius: radius.clamp(0.02, 2.0), outside }
            }
            Self::Round { .. } => return None,
        })
    }
}

pub fn in_range(areas: Vec<Area>) -> Vec<Area> {
    let both = |v: f32, most: f32| if v.is_nan() { 0.0 } else { v.clamp(-most, most) };
    let fine = areas.into_iter().filter_map(|area| {
        Some(Area {
            shape: area.shape.in_range()?,
            exposure: both(area.exposure, 3.0),
            temperature: both(area.temperature, 100.0),
            saturation: both(area.saturation, 100.0),
            only: area.only.and_then(Near::in_range),
        })
    });
    fine.take(MOST).collect()
}

/// Các vùng của một ảnh, đã tính sẵn những gì không đổi theo điểm ảnh.
pub struct Areas {
    parts: Vec<Part>,
    /// 2 mũ x, với x từ −`FAR` tới `FAR`.
    powers: Vec<f32>,
    /// Màu khi hết sạch độ đậm, và khi đậm nhất; ở giữa thì pha.
    depths: Option<[Cube; 2]>,
}

struct Part {
    shape: Shape,
    only: Option<Near>,
    /// Số nấc sáng của đỏ, lục, lam khi thuộc hẳn vùng.
    stops: [f32; 3],
    saturation: f32,
}

const FAR: f32 = 6.0;
const STEPS: f32 = 128.0;

/// Thay đổi của mọi vùng gộp lại tại một điểm.
#[derive(Clone, Copy)]
pub struct Local {
    gains: [f32; 3],
    saturation: f32,
}

impl Areas {
    /// `None` khi không vùng nào đổi gì.
    pub fn new(areas: &[Area]) -> Option<Self> {
        let moved = |area: &&Area| area.exposure != 0.0 || area.temperature != 0.0 || area.saturation != 0.0;
        let part = |area: &Area| Part {
            shape: area.shape,
            only: area.only,
            stops: light_gains(area.temperature, 0.0).map(|gain| gain.log2() + area.exposure),
            saturation: area.saturation / 100.0,
        };
        let parts: Vec<_> = areas.iter().filter(moved).map(part).collect();
        let count = (2.0 * FAR * STEPS) as usize;
        let powers = (0..=count + 1).map(|i| (i as f32 / STEPS - FAR).exp2()).collect();
        let deepened = parts.iter().any(|part| part.saturation != 0.0);
        let depths = deepened.then(|| [-1.0, 1.0].map(|amount| Cube::new(|p| saturate(p, amount))));
        (!parts.is_empty()).then_some(Self { parts, powers, depths })
    }

    fn power(&self, x: f32) -> f32 {
        let at = (x.clamp(-FAR, FAR) + FAR) * STEPS;
        let low = at as usize;
        self.powers[low] + (self.powers[low + 1] - self.powers[low]) * (at - low as f32)
    }

    /// Độ đậm của vùng, trên màu hiển thị sau phim.
    pub fn colour(&self, local: &Local, colour: [f32; 3]) -> [f32; 3] {
        let amount = local.saturation;
        match &self.depths {
            Some([grey, deep]) if amount != 0.0 => {
                mix(colour, if amount < 0.0 { grey } else { deep }.at(colour), amount.abs())
            }
            _ => colour,
        }
    }

    /// `pixel` là màu trên ảnh gốc. `None` khi điểm này không thuộc vùng nào.
    pub fn at(&self, at: At, pixel: [f32; 3]) -> Option<Local> {
        let (mut stops, mut saturation, mut touched) = ([0.0; 3], 0.0, false);
        for part in &self.parts {
            let mut weight = part.shape.weight(at);
            if let Some(only) = part.only.filter(|_| weight > 0.0) {
                weight *= only.likeness(pixel);
            }
            if weight > 0.0 {
                touched = true;
                (0..3).for_each(|c| stops[c] += part.stops[c] * weight);
                saturation += part.saturation * weight;
            }
        }
        touched.then(|| Local { gains: stops.map(|v| self.power(v)), saturation: saturation.clamp(-1.0, 1.0) })
    }
}

impl Local {
    /// Trên ánh sáng tuyến tính, trước tone và phim. Chỗ vốn sáng dồn dần về trắng thay vì bị cắt.
    pub fn light(&self, pixel: [f32; 3]) -> [f32; 3] {
        [0, 1, 2].map(|c| compress(pixel[c], self.gains[c]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        develop::{decode, develop},
        edits::Params,
        photo::Photo,
    };

    fn area(shape: Shape) -> Area {
        Area { shape, exposure: 0.0, temperature: 0.0, saturation: 0.0, only: None }
    }

    #[test]
    fn areas_can_follow_a_colour() {
        // Trên là trời chuyển từ đậm sang nhạt, có một cột cây ở giữa.
        let (sky, tree) = ([0.35, 0.55, 0.85], [0.2, 0.35, 0.15]);
        let pixels = (0..20000).map(|i| {
            let (x, y) = (i % 200, i / 200);
            let pale = y as f32 / 100.0 * 0.15;
            if (90..110).contains(&x) { tree } else { sky.map(|v| v + pale) }.map(decode)
        });
        let photo = Photo { width: 200, height: 100, pixels: pixels.collect(), gain: 1.0, lens: None, colours: None };
        let shape = Shape::Fade { from: [0.0, 0.6], to: [0.0, 0.9] };
        let colour = colour_at(&photo, [0.2, 0.1]);
        let made = |only, params: Params| {
            let area = Area { exposure: -1.0, only, ..area(shape) };
            let plain = develop(&photo, &params);
            let image = develop(&photo, &Params { areas: vec![area], ..params });
            // Tối đi bao nhiêu ở trời trên, trời dưới và cây.
            [(20, 5), (180, 95), (100, 50)].map(|(x, y)| {
                let sum = |image: &image::RgbImage| image.get_pixel(x, y).0.iter().map(|v| *v as i32).sum::<i32>();
                sum(&plain) - sum(&image)
            })
        };
        let near = |spread| Some(Near { colour, spread });
        let all = made(None, Params::default());
        assert!(all.iter().all(|by| *by > 40), "{all:?}");
        let only = made(near(Near::SPREAD), Params::default());
        assert!(only[0] == all[0] && only[1] > all[1] / 2 && only[2] == 0, "{only:?} {all:?}");
        // Hẹp thì chỉ còn đúng màu đó, rộng hết cỡ thì lấy cả cây.
        let narrow = made(near(0.0), Params::default());
        assert!(narrow[0] == all[0] && narrow[1] < only[1] && narrow[2] == 0, "{narrow:?}");
        assert!(made(near(100.0), Params::default())[2] > 0);
        // Chỉnh cả ảnh thì phần được chọn vẫn là trời.
        let toned = Params { exposure: 1.0, temperature: 80.0, film: "velvia".into(), ..Params::default() };
        let after = made(near(Near::SPREAD), toned);
        assert!(after[0] > 40 && after[2] == 0, "{after:?}");

        let odd = |colour, spread| Area { only: Some(Near { colour, spread }), ..area(shape) };
        let fixed = in_range(vec![odd([f32::NAN; 3], 10.0), odd([9.0, -1.0, 0.5], 900.0)]);
        assert_eq!(fixed[0].only, None);
        assert_eq!(fixed[1].only, Some(Near { colour: [4.0, 0.0, 0.5], spread: 100.0 }));
    }

    #[test]
    fn areas_change_their_part() {
        let top = Shape::Fade { from: [0.0, 0.0], to: [0.0, 0.4] };
        let round = Shape::Round { centre: [0.5, 0.3], radius: 0.2, outside: false };
        let photo = Photo {
            width: 200,
            height: 120,
            pixels: vec![[0.6, 0.4, 0.3].map(decode); 24000],
            gain: 1.0,
            lens: None,
            colours: None,
        };
        let made = |areas: Vec<Area>| develop(&photo, &Params { areas, ..Params::default() });
        let plain = made(Vec::new());
        let light =
            |image: &image::RgbImage, x: u32, y: u32| image.get_pixel(x, y).0.iter().map(|v| *v as i32).sum::<i32>();

        let sky = made(vec![Area { exposure: -1.0, ..area(top) }]);
        assert!(light(&sky, 100, 0) < light(&plain, 100, 0) - 60);
        assert_eq!(sky.get_pixel(100, 100), plain.get_pixel(100, 100), "đất giữ nguyên");
        let steps: Vec<_> = (0..120).map(|y| light(&sky, 50, y)).collect();
        assert!(steps.windows(2).all(|w| w[1] >= w[0] && w[1] - w[0] < 12), "chuyển dần: {steps:?}");

        let face = made(vec![Area { exposure: 1.0, ..area(round) }]);
        assert!(light(&face, 100, 60) > light(&plain, 100, 60) + 60);
        assert_eq!(face.get_pixel(10, 10), plain.get_pixel(10, 10));
        let around = made(vec![Area { exposure: 1.0, ..area(round.inverted()) }]);
        assert_eq!(around.get_pixel(100, 60), plain.get_pixel(100, 60), "đảo thì giữa đứng yên");
        assert!(light(&around, 10, 10) > light(&plain, 10, 10) + 60);
        assert_eq!(top.inverted().inverted(), top);

        let [r, _, b] = made(vec![Area { temperature: 60.0, ..area(round) }]).get_pixel(100, 60).0;
        let [r0, _, b0] = plain.get_pixel(100, 60).0;
        assert!(r > r0 && b < b0, "ấm hơn");
        let [r, g, b] = made(vec![Area { saturation: -100.0, ..area(round) }]).get_pixel(100, 60).0;
        assert!(r.abs_diff(g) <= 1 && g.abs_diff(b) <= 1, "hết màu");

        // Chỗ vốn sáng vẫn còn chi tiết.
        let bright =
            Photo { width: 2, height: 1, pixels: vec![[0.8; 3], [0.95; 3]], gain: 1.0, lens: None, colours: None };
        let shape = Shape::Round { centre: [0.5, 0.2], radius: 2.0, outside: false };
        let image =
            develop(&bright, &Params { areas: vec![Area { exposure: 2.0, ..area(shape) }], ..Params::default() });
        assert!(image.get_pixel(0, 0).0[0] < image.get_pixel(1, 0).0[0], "{image:?}");

        // Số lạ từ file hỏng.
        let odd = |shape| Area { exposure: f32::NAN, temperature: 900.0, ..area(shape) };
        let fixed = in_range(vec![
            odd(Shape::Fade { from: [0.5, 0.5], to: [0.5, 0.5] }),
            odd(Shape::Round { centre: [f32::NAN, 0.0], radius: 0.1, outside: false }),
            odd(Shape::Round { centre: [0.0, 9.0], radius: 0.0, outside: true }),
        ]);
        assert_eq!(fixed.len(), 2);
        assert!(fixed.iter().all(|area| area.exposure == 0.0 && area.temperature == 100.0));
        assert!(fixed.iter().all(|area| area.shape.weight([0.3, 0.3]).is_finite()));
        assert_eq!(in_range(vec![area(top); 50]).len(), MOST);
    }
}
