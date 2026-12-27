//! Các thanh kéo: tên, giới hạn, câu giải thích và cách ghi giá trị.

use mau_phim_core::edits::Params;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Slider {
    Strength,
    Exposure,
    Temperature,
    Contrast,
    Highlights,
    Shadows,
    Tint,
    Saturation,
    Grain,
}

pub const BASIC: [Slider; 3] = [Slider::Strength, Slider::Exposure, Slider::Temperature];
pub const ADVANCED: [Slider; 6] =
    [Slider::Contrast, Slider::Highlights, Slider::Shadows, Slider::Tint, Slider::Saturation, Slider::Grain];

impl Slider {
    pub fn all() -> impl Iterator<Item = Slider> {
        BASIC.into_iter().chain(ADVANCED)
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Strength => "strength",
            Self::Exposure => "exposure",
            Self::Temperature => "temperature",
            Self::Contrast => "contrast",
            Self::Highlights => "highlights",
            Self::Shadows => "shadows",
            Self::Tint => "tint",
            Self::Saturation => "saturation",
            Self::Grain => "grain",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Strength => "Cường độ",
            Self::Exposure => "Sáng",
            Self::Temperature => "Ấm / lạnh",
            Self::Contrast => "Tương phản",
            Self::Highlights => "Vùng sáng",
            Self::Shadows => "Vùng tối",
            Self::Tint => "Xanh lá / hồng",
            Self::Saturation => "Độ đậm màu",
            Self::Grain => "Hạt phim",
        }
    }

    pub fn help(self) -> &'static str {
        match self {
            Self::Strength => "Kéo về trái để màu phim nhẹ đi.",
            Self::Exposure => "Làm cả ảnh sáng lên hoặc tối đi.",
            Self::Temperature => "Phải thì ngả vàng, trái thì ngả xanh.",
            Self::Contrast => "Phải thì sáng tối tách rõ, trái thì ảnh dịu.",
            Self::Highlights => "Kéo về trái để cứu trời và chỗ bị chói.",
            Self::Shadows => "Kéo về phải để thấy rõ chi tiết trong bóng.",
            Self::Tint => "Sửa ảnh bị ám màu, như dưới đèn tuýp.",
            Self::Saturation => "Phải thì màu rực, trái hết cỡ thì đen trắng.",
            Self::Grain => "Thêm hạt mịn như ảnh chụp bằng phim.",
        }
    }

    pub fn range(self) -> (f32, f32) {
        match self {
            Self::Strength | Self::Grain => (0.0, 100.0),
            Self::Exposure => (-3.0, 3.0),
            _ => (-100.0, 100.0),
        }
    }

    pub fn step(self) -> f32 {
        if self == Self::Exposure { 0.05 } else { 1.0 }
    }

    pub fn default(self) -> f32 {
        self.get(&Params::default())
    }

    pub fn get(self, params: &Params) -> f32 {
        match self {
            Self::Strength => params.strength,
            Self::Exposure => params.exposure,
            Self::Temperature => params.temperature,
            Self::Contrast => params.contrast,
            Self::Highlights => params.highlights,
            Self::Shadows => params.shadows,
            Self::Tint => params.tint,
            Self::Saturation => params.saturation,
            Self::Grain => params.grain,
        }
    }

    /// Đặt giá trị, làm tròn theo nấc của thanh và giữ trong giới hạn.
    pub fn set(self, params: &mut Params, value: f32) {
        let (low, high) = self.range();
        // Chia cho số nấc trong một đơn vị, để 0,1 không thành 0,10000001.
        let per_unit = (1.0 / self.step()).round();
        let value = ((value * per_unit).round() / per_unit).clamp(low, high);
        *match self {
            Self::Strength => &mut params.strength,
            Self::Exposure => &mut params.exposure,
            Self::Temperature => &mut params.temperature,
            Self::Contrast => &mut params.contrast,
            Self::Highlights => &mut params.highlights,
            Self::Shadows => &mut params.shadows,
            Self::Tint => &mut params.tint,
            Self::Saturation => &mut params.saturation,
            Self::Grain => &mut params.grain,
        } = value;
    }

    /// Giá trị như người dùng đọc: dấu phẩy thập phân, dấu trừ thật, dấu + khi thanh có hai chiều.
    pub fn written(self, value: f32) -> String {
        let text = if self == Self::Exposure {
            format!("{value:.2}").replace('.', ",")
        } else {
            format!("{:.0}", value.round())
        };
        let text = text.replace("-0,00", "0,00").replace('-', "−");
        let text = if text == "−0" { "0".into() } else { text };
        if self.range().0 < 0.0 && value > 0.0 { format!("+{text}") } else { text }
    }
}

/// Chỉ đổi cường độ thì ảnh chưa khác gì.
pub fn is_edited(params: &Params) -> bool {
    Params { strength: 100.0, ..params.clone() } != Params::default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strength_alone_is_not_an_edit() {
        let default = Params::default();
        assert!(!is_edited(&default));
        assert!(!is_edited(&Params { strength: 40.0, ..default.clone() }));
        assert!(is_edited(&Params { film: "velvia".into(), ..default.clone() }));
        assert!(is_edited(&Params { grain: 1.0, ..default }));
    }

    #[test]
    fn values_read_well() {
        let mut params = Params::default();
        Slider::Exposure.set(&mut params, 0.4249);
        assert_eq!((params.exposure, Slider::Exposure.written(params.exposure).as_str()), (0.4, "+0,40"));
        Slider::Exposure.set(&mut params, -9.0);
        assert_eq!(Slider::Exposure.written(params.exposure), "−3,00");
        assert_eq!(Slider::Temperature.written(-0.2), "0");
        assert_eq!(Slider::Temperature.written(20.0), "+20");
        assert_eq!(Slider::Grain.written(15.0), "15");
    }
}
