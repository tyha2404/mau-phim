//! Các thanh kéo: tên, giới hạn, câu giải thích và cách ghi giá trị.

use mau_phim_core::{
    areas::{Area, Near},
    crop::STEEPEST,
    edits::Params,
    lang::tr,
};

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
    Noise,
    Sharpness,
    Clarity,
    Vignette,
    /// Một trong tám màu, và một trong ba thanh của màu đó: đổi màu, độ đậm, độ sáng.
    Mix(u8, u8),
    /// Một vùng của ảnh, và một trong ba thanh của vùng: sáng, ấm lạnh, độ đậm.
    Area(u8, u8),
    /// Làm thẳng, chỉ có trong chế độ cắt.
    Angle,
}

pub const BASIC: [Slider; 3] = [Slider::Strength, Slider::Exposure, Slider::Temperature];
pub const ADVANCED: [Slider; 6] =
    [Slider::Contrast, Slider::Highlights, Slider::Shadows, Slider::Tint, Slider::Saturation, Slider::Grain];

pub const DETAIL: [Slider; 4] = [Slider::Noise, Slider::Sharpness, Slider::Clarity, Slider::Vignette];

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
            Self::Noise => "noise",
            Self::Sharpness => "sharpness",
            Self::Clarity => "clarity",
            Self::Vignette => "vignette",
            Self::Mix(_, 0) => "hue",
            Self::Mix(_, 1) => "depth",
            Self::Mix(..) => "light",
            Self::Area(_, 0) => "area-exposure",
            Self::Area(_, 1) => "area-temperature",
            Self::Area(_, 2) => "area-saturation",
            Self::Area(..) => "area-spread",
            Self::Angle => "angle",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Strength => tr("Cường độ", "Strength"),
            Self::Exposure => tr("Sáng", "Brightness"),
            Self::Temperature => tr("Ấm / lạnh", "Warm / cool"),
            Self::Contrast => tr("Tương phản", "Contrast"),
            Self::Highlights => tr("Vùng sáng", "Highlights"),
            Self::Shadows => tr("Vùng tối", "Shadows"),
            Self::Tint => tr("Xanh lá / hồng", "Green / pink"),
            Self::Saturation => tr("Độ đậm màu", "Colour intensity"),
            Self::Grain => tr("Hạt phim", "Film grain"),
            Self::Noise => tr("Khử nhiễu", "Noise reduction"),
            Self::Sharpness => tr("Độ nét", "Sharpness"),
            Self::Clarity => tr("Độ rõ", "Clarity"),
            Self::Vignette => tr("Tối góc", "Dark corners"),
            Self::Mix(_, 0) => tr("Đổi màu", "Shift colour"),
            Self::Mix(_, 1) => tr("Độ đậm", "Intensity"),
            Self::Mix(..) => tr("Độ sáng", "Lightness"),
            Self::Area(_, 0) => Self::Exposure.name(),
            Self::Area(_, 1) => Self::Temperature.name(),
            Self::Area(_, 2) => Self::Saturation.name(),
            Self::Area(..) => tr("Lấy màu gần giống", "Similar colours"),
            Self::Angle => tr("Làm thẳng", "Straighten"),
        }
    }

    pub fn help(self) -> &'static str {
        match self {
            Self::Strength => tr("Kéo về trái để màu phim nhẹ đi.", "Drag left for a lighter film look."),
            Self::Exposure => tr("Làm cả ảnh sáng lên hoặc tối đi.", "Makes the whole photo lighter or darker."),
            Self::Temperature => tr("Phải thì ngả vàng, trái thì ngả xanh.", "Right turns yellower, left turns bluer."),
            Self::Contrast => {
                tr("Phải thì sáng tối tách rõ, trái thì ảnh dịu.", "Right separates light and dark, left is softer.")
            }
            Self::Highlights => tr("Kéo về trái để cứu trời và chỗ bị chói.", "Drag left to rescue skies and glare."),
            Self::Shadows => {
                tr("Kéo về phải để thấy rõ chi tiết trong bóng.", "Drag right to see detail in the shade.")
            }
            Self::Tint => tr("Sửa ảnh bị ám màu, như dưới đèn tuýp.", "Fixes a colour cast, as under tube lights."),
            Self::Saturation => {
                tr("Phải thì màu rực, trái hết cỡ thì đen trắng.", "Right is vivid, fully left is black and white.")
            }
            Self::Grain => tr("Thêm hạt mịn như ảnh chụp bằng phim.", "Adds fine grain like a photo shot on film."),
            Self::Noise => tr(
                "Xoá đốm màu và hạt trong ảnh chụp chỗ tối.",
                "Clears specks and grain from photos taken in the dark.",
            ),
            Self::Sharpness => {
                tr("Làm rõ cạnh nhỏ. Bấm Z để soi ở 100%.", "Crisper small edges. Press Z to check at 100%.")
            }
            Self::Clarity => {
                tr("Phải thì khối nổi hơn, trái thì ảnh mềm mơ.", "Right adds depth, left is soft and dreamy.")
            }
            Self::Vignette => {
                tr("Phải thì bốn góc tối đi, trái thì sáng lên.", "Right darkens the corners, left lightens them.")
            }
            Self::Mix(colour, 0) => shift_help(colour),
            Self::Mix(_, 1) => {
                tr("Phải thì màu này đậm hơn, trái thì nhạt đi.", "Right makes this colour richer, left paler.")
            }
            Self::Mix(..) => tr("Làm riêng màu này sáng lên hoặc tối đi.", "Makes only this colour lighter or darker."),
            Self::Area(_, 0) => {
                tr("Làm riêng vùng này sáng lên hoặc tối đi.", "Makes only this area lighter or darker.")
            }
            Self::Area(_, 1) => Self::Temperature.help(),
            Self::Area(_, 2) => Self::Saturation.help(),
            Self::Area(..) => tr(
                "Phải thì nhiều màu gần giống được đổi theo, trái thì chỉ đúng màu đã chọn.",
                "Right includes more similar colours, left keeps to the colour you picked.",
            ),
            Self::Angle => tr("Kéo tới khi đường chân trời nằm ngang.", "Drag until the horizon is level."),
        }
    }

    pub fn range(self) -> (f32, f32) {
        match self {
            Self::Strength | Self::Grain | Self::Noise | Self::Sharpness | Self::Area(_, 3) => (0.0, 100.0),
            Self::Exposure | Self::Area(_, 0) => (-3.0, 3.0),
            Self::Angle => (-STEEPEST, STEEPEST),
            _ => (-100.0, 100.0),
        }
    }

    pub fn step(self) -> f32 {
        match self {
            Self::Exposure | Self::Area(_, 0) => 0.05,
            Self::Angle => 0.1,
            _ => 1.0,
        }
    }

    pub fn default(self) -> f32 {
        match self {
            Self::Area(_, 3) => Near::SPREAD,
            _ => self.get(&Params::default()),
        }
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
            Self::Noise => params.noise,
            Self::Sharpness => params.sharpness,
            Self::Clarity => params.clarity,
            Self::Vignette => params.vignette,
            Self::Mix(colour, part) => params.mixer[colour as usize][part as usize],
            // Vùng vừa bị xoá thì như chưa chỉnh gì.
            Self::Area(at, part) => params.areas.get(at as usize).map_or(0.0, |area| match part {
                0 => area.exposure,
                1 => area.temperature,
                2 => area.saturation,
                _ => area.only.map_or(Near::SPREAD, |only| only.spread),
            }),
            Self::Angle => params.crop.angle,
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
            Self::Noise => &mut params.noise,
            Self::Sharpness => &mut params.sharpness,
            Self::Clarity => &mut params.clarity,
            Self::Vignette => &mut params.vignette,
            Self::Mix(colour, part) => &mut params.mixer[colour as usize][part as usize],
            Self::Area(at, part) => match (params.areas.get_mut(at as usize), part) {
                (None, _) => return,
                (Some(area), 0) => &mut area.exposure,
                (Some(area), 1) => &mut area.temperature,
                (Some(area), 2) => &mut area.saturation,
                (Some(Area { only: Some(only), .. }), _) => &mut only.spread,
                (Some(_), _) => return,
            },
            Self::Angle => &mut params.crop.angle,
        } = value;
    }

    /// Giá trị như người dùng đọc: dấu thập phân theo ngôn ngữ, dấu trừ thật, dấu + khi thanh có hai chiều.
    pub fn written(self, value: f32) -> String {
        let text = match self {
            Self::Exposure | Self::Area(_, 0) => format!("{value:.2}"),
            Self::Angle => format!("{value:.1}°"),
            _ => format!("{:.0}", value.round()),
        };
        let text = text.replace("-0.00", "0.00").replace("-0.0°", "0.0°").replace('-', "−").replace('.', tr(",", "."));
        let text = if text == "−0" { "0".into() } else { text };
        if self.range().0 < 0.0 && value > 0.0 { format!("+{text}") } else { text }
    }
}

/// Tám màu chỉnh riêng được: id, tên và màu của ô chọn. Cùng thứ tự với `film::MIXED`.
pub fn colours() -> [(&'static str, &'static str, u32); 8] {
    [
        ("mix-red", tr("Đỏ", "Red"), 0xe5484d),
        ("mix-orange", tr("Cam", "Orange"), 0xf0883a),
        ("mix-yellow", tr("Vàng", "Yellow"), 0xe8d44a),
        ("mix-green", tr("Lục", "Green"), 0x4cb05a),
        ("mix-aqua", tr("Lam ngọc", "Aqua"), 0x35b8b0),
        ("mix-blue", tr("Lam", "Blue"), 0x3f7fe0),
        ("mix-purple", tr("Tím", "Purple"), 0x9461d6),
        ("mix-pink", tr("Hồng", "Pink"), 0xdd5fa8),
    ]
}

/// Kéo thanh "Đổi màu" thì màu này ngả sang màu nào.
fn shift_help(colour: u8) -> &'static str {
    match colour {
        0 => tr("Trái thì ngả hồng, phải thì ngả cam.", "Left turns pinker, right more orange."),
        1 => tr("Trái thì ngả đỏ, phải thì ngả vàng.", "Left turns redder, right yellower."),
        2 => tr("Trái thì ngả cam, phải thì ngả lục.", "Left turns more orange, right greener."),
        3 => tr("Trái thì ngả vàng, phải thì ngả lam ngọc.", "Left turns yellower, right more aqua."),
        4 => tr("Trái thì ngả lục, phải thì ngả lam.", "Left turns greener, right bluer."),
        5 => tr("Trái thì ngả lam ngọc, phải thì ngả tím.", "Left turns more aqua, right more purple."),
        6 => tr("Trái thì ngả lam, phải thì ngả hồng.", "Left turns bluer, right pinker."),
        _ => tr("Trái thì ngả tím, phải thì ngả đỏ.", "Left turns more purple, right redder."),
    }
}

/// Chỉ đổi cường độ thì ảnh chưa khác gì.
pub fn is_edited(params: &Params) -> bool {
    Params { strength: 100.0, ..params.clone() } != Params::default()
}

#[cfg(test)]
mod tests {
    use mau_phim_core::lang::{self, Lang};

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
    fn numbers_follow_the_language() {
        let shown = || Slider::Exposure.written(0.5);
        assert_eq!(shown(), "+0,50");
        lang::use_lang(Lang::En);
        assert_eq!(shown(), "+0.50");
        assert_eq!(Slider::Exposure.written(-1.25), "−1.25");
        assert_eq!(Slider::Exposure.written(-0.001), "0.00");
        assert_eq!((lang::photos(1), lang::photos(3)), ("1 photo".into(), "3 photos".into()));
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
