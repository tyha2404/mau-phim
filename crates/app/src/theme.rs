//! Màu và cỡ chữ của DESIGN.md.

use std::sync::Arc;

use gpui_kit::{
    App, BoxShadow, FontFeatures, FontWeight, Hsla, Rgba, Styled,
    component::{Theme, ThemeMode},
    point, px, rgb, rgba,
};

/// Chỗ trên cùng của cửa sổ dành cho ba nút của macOS; bằng `TitleBar` của gpui-kit.
pub const TITLE_BAR: f32 = 34.;
pub const FONT: &str = "Archivo";

// Xám trung tính tuyệt đối: nền có màu làm mắt nhìn sai màu ảnh.
pub const FILM: u32 = 0x0e0e0e;
pub const WELL: u32 = 0x1a1a1a;
pub const PANEL: u32 = 0x2a2a2a;
pub const TRAY: u32 = 0x303030;
pub const RAISED: u32 = 0x3d3d3d;
pub const TABLE: u32 = 0x3a3a3a;
pub const LINE: u32 = 0x767676;
pub const TRACK: u32 = 0x8a8a8a;
pub const QUIET: u32 = 0xc4c4c4;
pub const INK: u32 = 0xf2f2f2;
// Bút sáp: chỉ cho lựa chọn, việc chính và dấu AI.
pub const WAX: u32 = 0xffd21f;
pub const WAX_SOFT: u32 = 0xffe173;
pub const ON_WAX: u32 = 0x161300;
pub const ALARM: u32 = 0xff9a8a;

// Mặt nút: trắng trong suốt, nên nổi vừa đủ trên mọi nền xám mà không cần viền.
pub const FACE: u32 = 0xffffff1c;
pub const FACE_OVER: u32 = 0xffffff2e;
pub const FACE_OFF: u32 = 0xffffff0d;
pub const WAX_FACE: u32 = 0xffd21f2b;

pub fn colour(hex: u32) -> Rgba {
    rgb(hex)
}

/// Đen dải phim 70%: sau hộp thoại, và sau ô đánh dấu trên ảnh.
pub fn overlay() -> Rgba {
    rgba(0x0e0e0eb3)
}

/// Tiêu điểm khi đi bằng bàn phím: một nét trắng 1px sát mép, bấm chuột thì không có.
pub fn ring<S: Styled>(style: S) -> S {
    style.shadow(vec![BoxShadow {
        color: rgb(INK).into(),
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: px(1.),
        inset: false,
    }])
}

/// Cỡ chữ của DESIGN.md: cỡ và chiều cao dòng luôn đi cùng nhau.
pub trait Type: Styled + Sized {
    /// Tên app và tên màu phim; nhỏ lại một bậc ở cửa sổ hẹp.
    fn headline(self, wide: bool) -> Self {
        if wide { self.text_size(px(24.)).line_height(px(32.)).font_weight(FontWeight::BOLD) } else { self.title() }
    }
    fn title(self) -> Self {
        self.text_size(px(20.)).line_height(px(28.)).font_weight(FontWeight::BOLD)
    }
    fn body_large(self) -> Self {
        self.text_size(px(16.)).line_height(px(24.))
    }
    fn caption(self) -> Self {
        self.text_size(px(12.)).line_height(px(16.))
    }
    /// Số thay đổi liên tục mà không xô chữ bên cạnh.
    fn steady_digits(self) -> Self {
        self.font_features(FontFeatures(Arc::new(vec![("tnum".into(), 1)])))
    }
}
impl<S: Styled> Type for S {}

pub fn apply(cx: &mut App) {
    Theme::change(ThemeMode::Dark, None, cx);
    let hsla = |hex: u32| Hsla::from(rgb(hex));
    Theme::update(cx, |theme| {
        theme.font_family = FONT.into();
        // Gốc để tính khoảng cách; cỡ chữ 14 được đặt ở `workspace`.
        theme.font_size = px(16.);
        theme.radius = px(8.);
        theme.colors.background = hsla(TABLE);
        theme.colors.foreground = hsla(INK);
        theme.colors.muted_foreground = hsla(QUIET);
        theme.colors.input = hsla(LINE);
        // Ô nhập đang gõ chỉ đậm viền của chính nó, không có vòng ngoài.
        theme.focus_ring = false;
        theme.colors.ring = hsla(INK);
        theme.colors.caret = hsla(INK);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_overlay_is_a_see_through_grey() {
        let Rgba { r, g, b, a } = overlay();
        assert!(r == g && g == b, "nền sau hộp thoại phải xám: {r} {g} {b}");
        assert!((a - 0.7).abs() < 0.01, "phải thấy được cửa sổ ở sau: {a}");
    }
}
