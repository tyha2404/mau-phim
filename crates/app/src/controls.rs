//! Nút và chữ dùng chung.

use gpui_kit::{
    App, ClickEvent, ElementId, FontWeight, IntoElement, Role, SharedString, Window,
    base::{A11yDisabledExt as _, TestSupportExt as _},
    component::tooltip::Tooltip,
    div,
    prelude::*,
    px, rgba,
};

use crate::{
    icons::{Icon, icon},
    theme::*,
};

#[derive(Clone, Copy, PartialEq)]
pub enum Look {
    /// Việc chính lúc này.
    Main,
    /// Nhờ AI, khi việc chính đã là việc khác.
    Ai,
    Plain,
    /// Như `Plain`, lề hẹp hơn cho nút có hình.
    Icon,
}

pub fn button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    look: Look,
    disabled: bool,
    tip: Option<SharedString>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let label = label.into();
    let face = div().min_w_0().truncate().child(label.clone());
    face_button(id, label, face, look, disabled, tip, on_click)
}

/// Nút có hình; `text` là chữ cạnh hình khi đủ chỗ.
pub fn icon_button(
    id: &'static str,
    sign: Icon,
    label: &'static str,
    text: Option<&'static str>,
    disabled: bool,
    tip: SharedString,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let hue = if disabled { LINE } else { INK };
    let face = div().flex().items_center().gap(px(6.)).child(icon(sign, 18., hue)).children(text);
    face_button(id, label, face, Look::Icon, disabled, Some(tip), on_click)
}

/// Như `button`, nhưng mặt nút là hình bất kỳ.
pub fn face_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    face: impl IntoElement,
    look: Look,
    disabled: bool,
    tip: Option<SharedString>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let label = label.into();
    let (back, text) = match (look, disabled) {
        (Look::Main, false) => (colour(WAX), ON_WAX),
        (Look::Ai, false) => (rgba(WAX_FACE), WAX),
        (Look::Plain | Look::Icon, false) => (rgba(FACE), INK),
        (Look::Plain | Look::Icon, true) => (rgba(FACE_OFF), LINE),
        (_, true) => (rgba(FACE_OFF), QUIET),
    };
    div()
        .id(id)
        .test_support()
        .key_context("Button")
        .role(Role::Button)
        .aria_label(label)
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .min_h(px(32.))
        .px(px(if look == Look::Icon { 8. } else { 12. }))
        .rounded(px(10.))
        .bg(back)
        .text_color(colour(text))
        .font_weight(FontWeight::SEMIBOLD)
        .child(face)
        .when_some(tip, |this, tip| this.tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx)))
        .when(!disabled, |this| {
            this.focusable()
                .tab_index(0)
                .focus_visible(|s| ring(s, PANEL))
                .hover(|s| match look {
                    Look::Main => s.bg(colour(WAX_SOFT)),
                    Look::Ai => s.bg(colour(WAX)).text_color(colour(ON_WAX)),
                    Look::Plain | Look::Icon => s.bg(rgba(FACE_OVER)),
                })
                .on_click(on_click)
        })
        .a11y_disabled(disabled)
}

/// Việc phụ: chữ gạch chân, không khung. Nằm trên nhiều nền khác nhau, nên tiêu điểm là đảo màu chữ và nền.
pub fn link(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let label = label.into();
    div()
        .id(id)
        .test_support()
        .key_context("Button")
        .role(Role::Button)
        .aria_label(label.clone())
        .focusable()
        .tab_index(0)
        .min_h(px(32.))
        .flex()
        .items_center()
        .min_w_0()
        .caption()
        .rounded(px(4.))
        .text_color(colour(QUIET))
        .underline()
        .hover(|s| s.text_color(colour(INK)))
        .focus_visible(|s| s.bg(colour(INK)).text_color(colour(FILM)))
        .child(div().min_w_0().truncate().child(label))
        .on_click(on_click)
}
