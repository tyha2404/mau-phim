//! Dải ảnh bên trái.

use std::{ops::Range, path::PathBuf, sync::Arc};

use gpui_kit::{
    AnyElement, Bounds, Context, FontWeight, IntoElement, ObjectFit, PathBuilder, Pixels, RenderImage, Role,
    ScrollStrategy, SharedString, Window, base::TestSupportExt as _, canvas, component::tooltip::Tooltip, div, img,
    point, prelude::*, px, uniform_list,
};

use crate::{
    best_view::verdict_name,
    commands::{OpenFolder, ShowShortcuts, tip},
    controls::{Look, button},
    icons::{Icon, icon},
    marks_bar::{Show, cross, mark_name, star},
    photo_view::to_render,
    sliders::face_choice,
    theme::*,
    wax::{pulse, wax_circle},
    workspace::{Workspace, drop_later, file_name, stem, work},
};
use mau_phim_core::{lang::tr, marks::Mark};

pub enum Thumb {
    Loading,
    Broken,
    Ready(Arc<RenderImage>),
}

/// Bề rộng cả dải, và bề rộng ô ảnh vừa khít số cột.
pub fn widths(wide: bool) -> (f32, f32) {
    if wide { (232., 94.) } else { (132., 100.) }
}

/// Dải hẹp thấp hơn một chút để cửa sổ nhỏ nhất vẫn thấy trọn ba ảnh; ảnh ngang không vì thế mà nhỏ đi.
fn tallness(wide: bool) -> f32 {
    if wide { 94. } else { 90. }
}

pub fn columns(wide: bool) -> usize {
    if wide { 2 } else { 1 }
}

impl Workspace {
    pub fn render_strip(&mut self, wide: bool, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let folder = self.settings.folder.clone().unwrap_or_default();
        let shown = file_name(&folder);
        let again = self.render_search_again(cx);
        // Dải hẹp mà có nút cạnh bên thì bỏ hình thư mục, để còn chỗ cho tên.
        let sign = wide || again.is_none();
        let columns = columns(wide);
        let count = self.photos.as_ref().map(|photos| photos.len().div_ceil(columns));
        div()
            .flex()
            .flex_col()
            .w(px(widths(wide).0))
            .flex_shrink_0()
            .h_full()
            .bg(colour(FILM))
            .pt(px(TITLE_BAR))
            .child(
                div()
                    .px_4()
                    .pb_2()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(
                        div()
                            .id("folder")
                            .flex_1()
                            .min_w_0()
                            .test_support()
                            .key_context("Button")
                            .role(Role::Button)
                            .aria_label(shown.clone())
                            .aria_description(tr("Mở thư mục khác", "Open another folder"))
                            .focusable()
                            .tab_index(0)
                            .min_h(px(32.))
                            .flex()
                            .items_center()
                            .gap_2()
                            .rounded(px(4.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .hover(|s| s.text_color(colour(QUIET)))
                            .focus_visible(ring)
                            .children(sign.then(|| icon(Icon::Folder, 18., INK)))
                            .child(div().min_w_0().truncate().child(shown))
                            .tooltip(|window, cx| Tooltip::new(tip(&OpenFolder)).build(window, cx))
                            .on_click(cx.listener(|this, _, _, cx| this.choose_folder(cx))),
                    )
                    .children(again),
            )
            .when(self.show != Show::All || self.all_photos.as_ref().is_some_and(|all| all.len() > 1), |this| {
                this.child(self.render_filter(wide, cx))
            })
            .children(self.render_bin(wide, cx))
            .children(self.render_best(wide, cx))
            .when(self.photos.as_ref().is_some_and(Vec::is_empty) && self.trouble().is_none(), |this| {
                this.child(self.render_nothing_shown(cx))
            })
            .children(count.map(|count| {
                let rows = cx.processor(move |this: &mut Self, range: Range<usize>, _: &mut Window, cx| {
                    range.map(|row| this.render_row(row, columns, cx)).collect::<Vec<_>>()
                });
                uniform_list("strip", count, rows).track_scroll(&self.strip).flex_1().min_h_0()
            }))
            .when(self.photos.is_none() && self.folder_error.is_none(), |this| {
                this.child(
                    div().px_4().caption().text_color(colour(QUIET)).child(tr("Đang tìm ảnh…", "Looking for photos…")),
                )
            })
            .child(
                div()
                    .mt_auto()
                    .flex_shrink_0()
                    .px_4()
                    .py_3()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .when(self.photos.as_ref().is_some_and(|photos| photos.len() > 1), |this| {
                        let label = match (self.picked.is_some(), wide) {
                            (true, _) => tr("Thôi chọn", "Cancel"),
                            (false, true) => tr("Chọn nhiều ảnh", "Select photos"),
                            (false, false) => tr("Chọn nhiều", "Select"),
                        };
                        let toggle = cx.listener(|this, _, _, cx| this.toggle_picking(cx));
                        this.child(button("picking", label, Look::Plain, false, None, toggle))
                    })
                    .child(
                        div()
                            .flex()
                            .gap(px(if wide { 8. } else { 4. }))
                            .child(div().w(px(if wide { 44. } else { 32. })).flex().child(face_choice(
                                "show-shortcuts",
                                tr("Phím tắt", "Shortcuts"),
                                div().caption().child("⌘/"),
                                false,
                                Some(tip(&ShowShortcuts)),
                                cx.listener(|this, _, window, cx| this.show_shortcuts(window, cx)),
                            )))
                            .child(div().flex_1().min_w_0().child(self.render_language(true, cx))),
                    ),
            )
    }

    fn render_row(&mut self, row: usize, columns: usize, cx: &mut Context<Self>) -> AnyElement {
        let photos = self.photos.as_deref().unwrap_or_default();
        let from = (row * columns).min(photos.len());
        let paths: Vec<PathBuf> =
            photos[from..(from + columns).min(photos.len())].iter().map(|photo| photo.path.clone()).collect();
        let empty = columns - paths.len();
        div()
            .w_full()
            .h(px(tallness(columns == 2) + 44.))
            .flex()
            .gap_3()
            .px_4()
            .py_2()
            .children(paths.into_iter().map(|path| self.render_frame(path, cx)))
            .children((0..empty).map(|_| div().flex_1()))
            .into_any_element()
    }

    fn render_frame(&mut self, path: PathBuf, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        self.want_thumb(&path, cx);
        let open = self.current.as_ref() == Some(&path);
        let mark = self.mark_of(&path);
        let rejected = mark == Some(Mark::Reject);
        let verdict = self.verdict_of(&path);
        let picked = self.picked.as_ref().map(|picked| picked.contains(&path));
        let name: SharedString = stem(&path).into();
        let picture = match self.thumbs.get(&path) {
            Some(Thumb::Ready(image)) => {
                img(image.clone()).size_full().object_fit(ObjectFit::Contain).into_any_element()
            }
            Some(Thumb::Broken) => div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .bg(colour(WELL))
                .p_2()
                .caption()
                .text_center()
                .text_color(colour(QUIET))
                .child(tr("Không đọc được", "Cannot be read"))
                .into_any_element(),
            _ => pulse(SharedString::from(format!("loading-{name}")), div().size_full().bg(colour(WELL)))
                .into_any_element(),
        };
        let (width, height) = (px(widths(self.is_wide()).1), px(tallness(self.is_wide())));
        let circle = open.then(|| wax_circle(SharedString::from(format!("wax-{name}"))));
        div()
            .id(SharedString::from(format!("photo-{name}")))
            .test_support()
            .role(Role::ListBoxOption)
            .aria_label(name.clone())
            .aria_selected(picked.unwrap_or(open))
            .flex_1()
            .min_w_0()
            .aria_description(
                mark.map(mark_name).into_iter().chain(verdict.map(verdict_name)).collect::<Vec<_>>().join(", "),
            )
            .child(
                div()
                    .relative()
                    .w(width)
                    .h(height)
                    .child(div().size_full().when(rejected, |this| this.opacity(0.35)).child(picture))
                    .when(rejected, |this| this.child(div().absolute().inset_0().p_3().child(cross(ALARM, 2.5))))
                    .when(mark == Some(Mark::Keep), |this| {
                        this.child(
                            div()
                                .absolute()
                                .bottom_1()
                                .left_1()
                                .p_1()
                                .rounded(px(4.))
                                .bg(colour(FILM))
                                .child(star(14., WAX)),
                        )
                    })
                    .children(self.render_verdict(&path))
                    .children(circle)
                    .children(picked.map(check)),
            )
            .child(
                div()
                    .id(SharedString::from(format!("name-{name}")))
                    .test_support()
                    .mt_2()
                    .truncate()
                    .caption()
                    .text_color(colour(if open { WAX } else { QUIET }))
                    .when(open, |this| this.font_weight(FontWeight::SEMIBOLD))
                    .child(name),
            )
            .on_click(cx.listener(move |this, event: &gpui_kit::ClickEvent, _, cx| {
                this.click_photo(path.clone(), event.modifiers(), cx)
            }))
    }

    /// Chỉ đọc ảnh thu nhỏ của những ảnh đang nằm trong tầm nhìn.
    fn want_thumb(&mut self, path: &PathBuf, cx: &mut Context<Self>) {
        if self.thumbs.contains_key(path) {
            return;
        }
        self.thumbs.insert(path.clone(), Thumb::Loading);
        let (service, path, round) = (self.service.clone(), path.clone(), self.folder_round);
        cx.spawn(async move |this, cx| {
            let file = path.clone();
            let found = work(cx, move || {
                let jpeg = service.thumbnail(&file)?;
                Ok(image::load_from_memory(&jpeg).ok().map(|image| to_render(image.into_rgb8())))
            });
            let thumb = found.await.ok().flatten().map_or(Thumb::Broken, Thumb::Ready);
            this.update(cx, |this, cx| {
                if this.folder_round == round {
                    this.thumbs.insert(path, thumb);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    pub fn forget_thumb(&mut self, path: &PathBuf, cx: &mut Context<Self>) {
        if let Some(Thumb::Ready(image)) = self.thumbs.remove(path) {
            drop_later(image, cx);
        }
    }

    pub fn scroll_to_open(&self, columns: usize) {
        if let Some(at) = self.position() {
            self.strip.scroll_to_item(at / columns, ScrollStrategy::Top);
        }
    }
}

/// Ô đánh dấu khi đang chọn nhiều ảnh.
fn check(picked: bool) -> impl IntoElement {
    let tick = canvas(
        |_, _, _| (),
        |bounds: Bounds<Pixels>, _, window, _| {
            let place = |x: f32, y: f32| bounds.origin + point(px(x), px(y));
            let mut path = PathBuilder::stroke(px(2.5));
            path.move_to(place(5., 10.5));
            path.line_to(place(8.5, 14.));
            path.line_to(place(15., 6.5));
            if let Ok(path) = path.build() {
                window.paint_path(path, colour(ON_WAX));
            }
        },
    )
    .size_full();
    div()
        .absolute()
        .top_1()
        .right_1()
        .size(px(24.))
        .rounded(px(4.))
        .border_2()
        .border_color(colour(if picked { WAX } else { INK }))
        .bg(if picked { colour(WAX) } else { overlay() })
        .when(picked, |this| this.child(tick))
}
