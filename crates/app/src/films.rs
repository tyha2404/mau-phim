//! Khay màu phim: mỗi màu được xem thử trên chính ảnh đang mở.

use gpui_kit::{
    Context, FontWeight, IntoElement, ObjectFit, Role, SharedString, Toggled, base::TestSupportExt as _,
    component::tooltip::Tooltip, div, img, prelude::*, px,
};
use mau_phim_core::film::FILMS;

use crate::{theme::*, workspace::Workspace};
use mau_phim_core::{lang::tr, say};

/// `none` rồi tới các màu phim, đúng thứ tự phím 0…9.
pub fn all() -> impl Iterator<Item = (&'static str, &'static str, &'static str)> {
    let plain = ("none", tr("Không phim", "No film"), tr("Màu gốc của máy ảnh", "The camera's own colours"));
    std::iter::once(plain).chain(FILMS.iter().map(|film| (film.id, film.name, film.description.text())))
}

/// Bề rộng nhỏ nhất của một ô.
const CELL: f32 = 74.;

impl Workspace {
    /// `width`: bề rộng cửa sổ.
    pub fn render_films(&self, width: f32, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        // Khay nằm giữa dải ảnh và bảng thông số, lề hai bên 16, khe giữa các ô 8.
        let sides = if self.is_wide() { 232. + 330. } else { 132. + 264. };
        let room = (width - sides - 32.).min(1024.);
        let fitting = (room - 8. * 9.) / 10.;
        // Hẹp quá thì ô giữ cỡ dễ nhìn, và cả hàng cuộn ngang.
        let scrolls = fitting < CELL;
        let cell = fitting.max(CELL);
        let height = (cell / 1.5).floor();
        let now = self.params().film;
        let at = all().position(|(id, _, _)| id == now).unwrap_or(0);
        if self.film_at.replace(at) != at {
            self.films.scroll_to_item(at);
        }
        let cells: Vec<_> = all()
            .enumerate()
            .map(|(key, (id, name, description))| {
                let tip = SharedString::from(say!("{description}. Phím {key}", "{description}. Key {key}").to_string());
                let chosen = id == now;
                let sample = self.samples.get(id).cloned();
                div()
                    .id(SharedString::from(format!("film-{id}")))
                    .test_support()
                    .key_context("Button")
                    .role(Role::RadioButton)
                    .aria_label(name)
                    .aria_description(description)
                    .aria_toggled(if chosen { Toggled::True } else { Toggled::False })
                    .focusable()
                    .tab_index(0)
                    .map(|this| if scrolls { this.w(px(cell)).flex_shrink_0() } else { this.flex_1().min_w_0() })
                    .group("film")
                    .child(
                        div()
                            .id(SharedString::from(format!("sample-{id}")))
                            .test_support()
                            .w_full()
                            .h(px(height))
                            .relative()
                            .overflow_hidden()
                            .border_3()
                            .border_color(colour(if chosen { WAX } else { TRAY }))
                            .group_hover("film", |s| s.opacity(0.85))
                            .bg(colour(RAISED))
                            .children(sample.map(|image| {
                                img(image)
                                    .object_fit(ObjectFit::Cover)
                                    .id(SharedString::from(format!("picture-{id}")))
                                    .test_support()
                                    .absolute()
                                    .inset_0()
                                    .size_full()
                            })),
                    )
                    .child(
                        div()
                            .id(SharedString::from(format!("label-{id}")))
                            .test_support()
                            .mt_1()
                            .h(px(32.))
                            .caption()
                            .text_center()
                            .text_color(colour(if chosen { WAX } else { QUIET }))
                            .when(chosen, |this| this.font_weight(FontWeight::SEMIBOLD))
                            .child(name),
                    )
                    .rounded(px(4.))
                    .focus_visible(|s| ring(s, TRAY))
                    .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
                    .on_click(cx.listener(move |this, event: &gpui_kit::ClickEvent, window, cx| {
                        // Bấm chuột xong thì phím cách lại là chọn ảnh.
                        if !event.is_keyboard() {
                            this.focus_photo(window, cx);
                        }
                        this.pick_film(id, cx)
                    }))
                    .into_any_element()
            })
            .collect();
        let row = div()
            .id("films")
            .w_full()
            .max_w(px(1024.))
            .flex()
            .gap_2()
            .overflow_x_scroll()
            .track_scroll(&self.films)
            .children(cells);
        div().flex_shrink_0().bg(colour(TRAY)).px_4().py_3().flex().justify_center().child(row)
    }
}
