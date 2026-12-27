//! Bảng phím tắt, đọc thẳng từ bảng lệnh.

use gpui_kit::{
    Context, FontWeight, IntoElement, Role, SharedString, Window, base::TestSupportExt as _, div, prelude::*, px,
};

use crate::{
    commands::{self, CloseDialog, Group},
    controls::{Look, button},
    theme::*,
    workspace::Workspace,
};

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
            .track_focus(&self.list_focus)
            .key_context("Dialog")
            .role(Role::Dialog)
            .aria_label("Phím tắt")
            .on_action(cx.listener(|this, _: &CloseDialog, window, cx| this.close_shortcuts(window, cx)))
            .w(px(800.))
            .rounded(px(8.))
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
                    .child(
                        div().text_size(px(20.)).line_height(px(28.)).font_weight(FontWeight::BOLD).child("Phím tắt"),
                    )
                    .child(button(
                        "close-shortcuts",
                        "Đóng",
                        Look::Plain,
                        false,
                        Some("Đóng Esc".into()),
                        cx.listener(|this, _, window, cx| this.close_shortcuts(window, cx)),
                    )),
            )
            .child(
                div().flex().gap_8().child(column([Group::Photos, Group::App])).child(column([Group::Edit, Group::Ai])),
            );
        Some(veil().child(card))
    }
}

/// Lớp mờ phía sau một hộp thoại; chặn chuột tới phần bên dưới.
pub fn veil() -> gpui_kit::Div {
    div().absolute().inset_0().occlude().flex().items_center().justify_center().bg(gpui_kit::rgba(0x0e0e0eb3))
}
