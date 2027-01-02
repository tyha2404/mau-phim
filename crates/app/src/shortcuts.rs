//! Bảng phím tắt, đọc thẳng từ bảng lệnh.

use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, Context, FocusHandle, FontWeight, IntoElement, Role, SharedString, Window,
    base::{FocusTrapElement as _, TestSupportExt as _},
    div,
    prelude::*,
    px,
};

use crate::{
    commands::{self, CloseDialog, Group},
    controls::{Look, button},
    theme::*,
    workspace::Workspace,
};
use mau_phim_core::lang::tr;

impl Workspace {
    pub fn show_shortcuts(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.listing = true;
        window.focus(&self.list_focus, cx);
        cx.notify();
    }

    fn close_shortcuts(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.listing = false;
        self.focus_photo(window, cx);
        cx.notify();
    }

    pub fn render_shortcuts(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        if !self.listing {
            return None;
        }
        let commands = commands::all();
        let group = |group: Group| {
            let rows = commands.iter().filter(move |command| command.group == group).map(|command| {
                let label = format!("{}: {}", command.name, command.shown);
                div()
                    .id(SharedString::from(format!("shortcut-{}", command.name)))
                    .test_support()
                    .role(Role::ListItem)
                    .aria_label(label)
                    .min_h(px(28.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_4()
                    .child(div().min_w_0().child(command.name))
                    .child(
                        div()
                            .flex_shrink_0()
                            .rounded(px(4.))
                            .bg(colour(WELL))
                            .px_2()
                            .text_color(colour(QUIET))
                            .child(command.shown),
                    )
            });
            div()
                .id(SharedString::from(format!("group-{}", group.name())))
                .test_support()
                .role(Role::List)
                .aria_label(group.name())
                .child(div().mb_1().font_weight(FontWeight::BOLD).child(group.name()))
                .children(rows.collect::<Vec<_>>())
        };
        let column =
            |groups: [Group; 2]| div().flex_1().min_w_0().flex().flex_col().gap_4().children(groups.map(group));
        let card = div()
            .id("shortcuts")
            .test_support()
            .role(Role::Dialog)
            .aria_label(tr("Phím tắt", "Keyboard shortcuts"))
            .w(px(800.))
            .rounded(px(12.))
            .border_1()
            .border_color(colour(LINE))
            .bg(colour(PANEL))
            .p_6()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().title().child(tr("Phím tắt", "Keyboard shortcuts")))
                    .child(button(
                        "close-shortcuts",
                        tr("Đóng", "Close"),
                        Look::Plain,
                        false,
                        Some(tr("Đóng Esc", "Close Esc").into()),
                        cx.listener(|this, _, window, cx| this.close_shortcuts(window, cx)),
                    )),
            )
            .child(
                div().flex().gap_8().child(column([Group::Photos, Group::App])).child(column([Group::Edit, Group::Ai])),
            );
        let close = cx.listener(|this, _: &CloseDialog, window, cx| this.close_shortcuts(window, cx));
        Some(dialog("shortcuts-trap", &self.list_focus, card, close))
    }
}

/// Đặt `card` lên trên cửa sổ: lớp mờ chặn chuột tới phần bên dưới, và Tab chỉ đi trong hộp thoại.
/// Bấm ra lớp mờ thì như Esc.
pub fn dialog(
    id: &'static str,
    focus: &FocusHandle,
    card: impl IntoElement,
    close: impl Fn(&CloseDialog, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let close = Rc::new(close);
    let outside = close.clone();
    let inside =
        div().on_mouse_down_out(move |_, window, cx| outside(&CloseDialog, window, cx)).child(card.into_any_element());
    let trap = div()
        .key_context("Dialog")
        .on_action(move |action, window, cx| close(action, window, cx))
        .child(inside)
        .focus_trap(id, focus);
    div()
        .absolute()
        .inset_0()
        .occlude()
        .flex()
        .items_center()
        .justify_center()
        .bg(overlay())
        .child(trap)
        .into_any_element()
}
