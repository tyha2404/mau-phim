//! Màu và cỡ chữ của DESIGN.md.

use gpui_kit::{
    App, Hsla, Rgba,
    component::{Theme, ThemeMode},
    px, rgb,
};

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

pub fn colour(hex: u32) -> Rgba {
    rgb(hex)
}

pub fn apply(cx: &mut App) {
    Theme::change(ThemeMode::Dark, None, cx);
    let hsla = |hex: u32| Hsla::from(rgb(hex));
    Theme::update(cx, |theme| {
        theme.font_family = FONT.into();
        // Gốc để tính khoảng cách; cỡ chữ 14 được đặt ở `workspace`.
        theme.font_size = px(16.);
        theme.colors.background = hsla(TABLE);
        theme.colors.foreground = hsla(INK);
        theme.colors.muted_foreground = hsla(QUIET);
        theme.colors.input = hsla(LINE);
        theme.colors.ring = hsla(INK);
        theme.colors.caret = hsla(INK);
    });
}
