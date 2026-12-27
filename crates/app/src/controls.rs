//! Nút và chữ dùng chung.

use gpui_kit::{
    App, ClickEvent, ElementId, FontWeight, IntoElement, Role, SharedString, Window,
    base::{A11yDisabledExt as _, TestSupportExt as _},
    component::tooltip::Tooltip,
    div,
    prelude::*,
    px,
};

use crate::theme::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Look {
    /// Việc chính lúc này.
    Main,
    /// Nhờ AI, khi việc chính đã là việc khác.
    Ai,
    Plain,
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
    let (back, text, border) = match (look, disabled) {
        (Look::Main, false) => (WAX, ON_WAX, WAX),
        (Look::Main, true) => (RAISED, QUIET, RAISED),
        (Look::Ai, false) => (PANEL, WAX, WAX),
        (Look::Ai, true) => (PANEL, QUIET, LINE),
        (Look::Plain, false) => (PANEL, INK, LINE),
        (Look::Plain, true) => (PANEL, LINE, RAISED),
    };
    div()
        .id(id)
        .test_support()
        .key_context("Button")
        .role(Role::Button)
        .aria_label(label.clone())
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .min_h(px(40.))
        .px_4()
        .rounded(px(6.))
        .map(|this| if look == Look::Ai { this.border_2() } else { this.border_1() })
        .border_color(colour(border))
        .bg(colour(back))
        .text_color(colour(text))
        .font_weight(FontWeight::SEMIBOLD)
        .child(div().min_w_0().truncate().child(label))
        .when_some(tip, |this, tip| this.tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx)))
        .when(!disabled, |this| {
            this.focusable()
                .tab_index(0)
                .focus_visible(|s| ring(s, PANEL))
                .hover(|s| match look {
                    Look::Main => s.bg(colour(WAX_SOFT)),
                    Look::Ai => s.bg(colour(WAX)).text_color(colour(ON_WAX)),
                    Look::Plain => s.bg(colour(RAISED)).border_color(colour(INK)),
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
