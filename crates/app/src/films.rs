//! Khay màu phim: chọn hãng máy ảnh ở hàng trên, xem thử từng màu trên chính ảnh đang mở ở hàng dưới.

use gpui_kit::{
    Context, FontWeight, IntoElement, ObjectFit, Role, SharedString, Toggled, base::TestSupportExt as _,
    component::tooltip::Tooltip, div, img, prelude::*, px, rgba,
};
use mau_phim_core::film::{Maker, by_id, by_maker};

use crate::{theme::*, workspace::Workspace};
use mau_phim_core::{lang::tr, say};

/// `none` rồi tới các màu phim của `maker`, đúng thứ tự phím `0…9`.
pub fn for_maker(maker: Maker) -> impl Iterator<Item = (&'static str, &'static str, &'static str)> {
    let plain = ("none", tr("Không phim", "No film"), tr("Màu gốc của máy ảnh", "The camera's own colours"));
    std::iter::once(plain).chain(by_maker(maker).map(|film| (film.id, film.name, film.description.text())))
}

/// Bề rộng nhỏ nhất của một ô.
const CELL: f32 = 74.;

impl Workspace {
    /// `width`: bề rộng cửa sổ.
    pub fn render_films(&self, width: f32, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        // Khay nằm giữa dải ảnh và bảng thông số, lề hai bên 16, khe giữa các ô 8.
        // Giữ cỡ ô theo lưới chuẩn 10 cột để đổi giữa hãng 9 màu và hãng 5 màu không làm giật chiều cao ảnh.
        let sides = if self.is_wide() { 232. + 330. } else { 132. + 264. };
        let room = (width - sides - 32.).min(1024.);
        let fitting = (room - 8. * 9.) / 10.;
        let cell = fitting.max(CELL);
        let height = (cell / 1.5).floor();
        // Mới có bản xem nhanh thì chưa biết ảnh dùng màu nào: khay chỉ giữ chỗ, để ảnh không nhảy khi đọc xong.
        let open = self.is_open();
        let now = if open { self.params().film } else { String::new() };
        let used_maker = by_id(&now).map(|film| film.maker);
        let open_maker = self.maker;

        if let Some(at) = for_maker(open_maker).position(|(id, _, _)| id == now)
            && self.film_at.replace(at) != at
        {
            self.films.scroll_to_item(at);
        }

        let makers: Vec<_> = Maker::ALL
            .into_iter()
            .map(|each| {
                let open = each == open_maker;
                let in_use = used_maker == Some(each);
                div()
                    .id(SharedString::from(format!("maker-{}", each.id())))
                    .test_support()
                    .key_context("Button")
                    .role(Role::Tab)
                    .aria_label(each.name())
                    .aria_selected(open)
                    .when(in_use, |this| this.aria_description(tr("đang dùng", "in use")))
                    .focusable()
                    .tab_index(0)
                    .focus_visible(ring)
                    .flex_shrink_0()
                    .h(px(24.))
                    .px_2()
                    .rounded(px(8.))
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .caption()
                    .text_color(colour(if open { INK } else { QUIET }))
                    .when(open, |this| this.bg(rgba(FACE)).font_weight(FontWeight::SEMIBOLD))
                    .when(!open, |this| this.hover(|s| s.bg(rgba(FACE_OFF)).text_color(colour(INK))))
                    .child(each.name())
                    .when(in_use, |this| this.child(div().size(px(5.)).rounded_full().bg(colour(WAX))))
                    .on_click(cx.listener(move |this, event: &gpui_kit::ClickEvent, window, cx| {
                        if !event.is_keyboard() {
                            this.focus_photo(window, cx);
                        }
                        this.pick_maker(each, cx);
                    }))
                    .into_any_element()
            })
            .collect();

        let cells: Vec<_> = for_maker(open_maker)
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
                    .w(px(cell))
                    .flex_shrink_0()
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
                            // Rộng hơn ảnh mẫu một chút, lấn vào khe: "Contemporary" không bị cắt giữa chữ.
                            .mx(px(-4.))
                            .h(px(32.))
                            .caption()
                            .text_center()
                            .text_color(colour(if chosen { WAX } else { QUIET }))
                            .when(chosen, |this| this.font_weight(FontWeight::SEMIBOLD))
                            .child(name),
                    )
                    .rounded(px(4.))
                    .focus_visible(ring)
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

        let maker_bar = div()
            .id("makers")
            .role(Role::TabList)
            .aria_label(tr("Hãng máy ảnh", "Camera maker"))
            .w_full()
            .max_w(px(1024.))
            .flex()
            .items_center()
            .gap_1()
            .overflow_x_scroll()
            .children(makers);
        let row = div()
            .id("films")
            .w_full()
            .max_w(px(1024.))
            .flex()
            .gap_2()
            .overflow_x_scroll()
            .track_scroll(&self.films)
            .when(!open, |this| this.opacity(0.4))
            .children(cells);
        div()
            .flex_shrink_0()
            .bg(colour(TRAY))
            .px_4()
            .pt_2()
            .pb_3()
            .flex()
            .flex_col()
            .items_center()
            .gap_2()
            .child(maker_bar)
            .child(row)
    }
}
