//! Chỉnh riêng từng vùng của ảnh.
//!
//! Toạ độ tính trên ảnh gốc chưa cắt, đơn vị là cạnh dài của nó: cắt hay xoay không làm vùng lệch khỏi cảnh,
//! và vòng tròn vẫn tròn.

use serde::{Deserialize, Serialize};

use crate::{
    develop::{Cube, compress, light_gains, mix},
    film::{saturate, smooth},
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

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Area {
    pub shape: Shape,
    #[serde(default)]
    pub exposure: f32,
    #[serde(default)]
    pub temperature: f32,
    #[serde(default)]
    pub saturation: f32,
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

    /// `None` khi điểm này không thuộc vùng nào.
    pub fn at(&self, at: At) -> Option<Local> {
        let (mut stops, mut saturation, mut touched) = ([0.0; 3], 0.0, false);
        for part in &self.parts {
            let weight = part.shape.weight(at);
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
        Area { shape, exposure: 0.0, temperature: 0.0, saturation: 0.0 }
    }

    #[test]
    fn areas_change_their_part() {
        let top = Shape::Fade { from: [0.0, 0.0], to: [0.0, 0.4] };
        let round = Shape::Round { centre: [0.5, 0.3], radius: 0.2, outside: false };
        let photo = Photo { width: 200, height: 120, pixels: vec![[0.6, 0.4, 0.3].map(decode); 24000], gain: 1.0 };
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
        let bright = Photo { width: 2, height: 1, pixels: vec![[0.8; 3], [0.95; 3]], gain: 1.0 };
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
