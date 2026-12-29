//! So hai ảnh cạnh nhau: ảnh đang mở bên trái đứng yên, ảnh bên phải đổi.

use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

use gpui_kit::{
    AnyElement, Context, FontWeight, IntoElement, ObjectFit, RenderImage, Role, SharedString, Window,
    base::TestSupportExt as _, div, img, prelude::*, px,
};
use mau_phim_core::{
    lang::{both, tr},
    photo::Shot,
};

use crate::{
    controls::{Look, button},
    marks_bar::{mark_name, star},
    notices::Kind,
    photo_view::to_render,
    shot,
    theme::*,
    wax::pulse,
    workspace::{Workspace, drop_later, stem, work},
};
use mau_phim_core::marks::Mark;

enum Right {
    Reading,
    Broken,
    Ready(Arc<RenderImage>, Shot),
}

pub struct Versus {
    other: PathBuf,
    right: Right,
    /// Ảnh vừa thắng sang bên trái ngay, trong lúc bản chính xác còn đang được đọc.
    winner: Option<Arc<RenderImage>>,
    /// Kết quả của ảnh đã qua thì bỏ.
    round: u64,
}

impl Workspace {
    pub fn versus_path(&self) -> Option<PathBuf> {
        self.versus.as_ref().map(|versus| versus.other.clone())
    }

    /// Ảnh kế tiếp `from` theo hướng `by`, bỏ qua ảnh bên trái.
    fn beside(&self, from: &Path, by: isize) -> Option<PathBuf> {
        let next = self.along(from, by)?;
        if self.current.as_ref() == Some(&next) { self.along(&next, by) } else { Some(next) }
    }

    pub fn start_versus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(current) = self.current.clone().filter(|_| self.is_open()) else { return };
        // Đã chọn đúng hai ảnh thì so hai ảnh đó.
        let chosen = Some(self.others()).filter(|others| others.len() == 1).and_then(|mut others| others.pop());
        let next = chosen.or_else(|| self.beside(&current, 1)).or_else(|| self.beside(&current, -1));
        let Some(next) = next else {
            let text = both(
                "Cần ít nhất hai ảnh trên dải để so. Chọn “Tất cả ảnh” hoặc mở thư mục khác.",
                "Comparing needs at least two photos in the strip. Show all photos or open another folder.",
            );
            return self.say("versus", Kind::Done, text, cx);
        };
        self.compare(false, cx);
        self.leave_zoom(cx);
        self.focus_photo(window, cx);
        self.show_beside(next, cx);
    }

    pub fn show_beside(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if self.current.as_ref() == Some(&path) {
            return;
        }
        let old = self.versus.take();
        let round = old.as_ref().map_or(0, |versus| versus.round) + 1;
        let mut winner = None;
        if let Some(old) = old {
            winner = old.winner;
            if let Right::Ready(image, _) = old.right {
                drop_later(image, cx);
            }
        }
        self.versus = Some(Versus { other: path.clone(), right: Right::Reading, winner, round });
        cx.notify();
        let (service, params) = (self.service.clone(), self.edits.get(&path).map(|history| history.now().clone()));
        cx.spawn(async move |this, cx| {
            let file = path.clone();
            let seen = work(cx, move || {
                let seen = service.glance(&file, params)?;
                Ok((to_render(seen.image), seen.shot))
            })
            .await;
            this.update(cx, |this, cx| {
                let current = this.versus.as_mut().filter(|versus| versus.round == round && versus.other == path);
                match (current, seen) {
                    (Some(versus), Ok((image, shot))) => versus.right = Right::Ready(image, shot),
                    (Some(versus), Err(_)) => versus.right = Right::Broken,
                    (None, Ok((image, _))) => drop_later(image, cx),
                    (None, Err(_)) => {}
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Mũi tên khi đang so: đổi ảnh bên phải.
    pub fn step_beside(&mut self, by: isize, cx: &mut Context<Self>) {
        if let Some(next) = self.versus_path().and_then(|other| self.beside(&other, by.signum())) {
            self.show_beside(next, cx);
        }
    }

    /// Ảnh bên phải đẹp hơn: nó sang trái, và ảnh kế tiếp vào bên phải.
    pub fn prefer_right(&mut self, cx: &mut Context<Self>) {
        let Some(versus) = self.versus.take() else { return };
        let Right::Ready(image, _) = &versus.right else {
            self.versus = Some(versus);
            return;
        };
        let image = image.clone();
        let Some(old) = self.current.clone() else { return };
        if let Some(earlier) = versus.winner {
            drop_later(earlier, cx);
        }
        let next = self.beside(&versus.other, 1).unwrap_or(old);
        self.open_photo(versus.other.clone(), cx);
        let round = versus.round;
        self.versus = Some(Versus { other: versus.other, right: Right::Reading, winner: Some(image), round });
        self.show_beside(next, cx);
    }

    pub fn end_versus(&mut self, cx: &mut Context<Self>) {
        let Some(versus) = self.versus.take() else { return };
        versus.winner.into_iter().for_each(|image| drop_later(image, cx));
        if let Right::Ready(image, _) = versus.right {
            drop_later(image, cx);
        }
        cx.notify();
    }

    pub fn render_versus(&self, margin: f32, cx: &mut Context<Self>) -> Option<AnyElement> {
        let versus = self.versus.as_ref()?;
        let current = self.current.as_ref()?;
        let left = match (self.picture().or(versus.winner.clone()), self.trouble().is_some()) {
            (_, true) => Right::Broken,
            (Some(image), _) => Right::Ready(image, self.info.as_ref().map(|info| info.shot).unwrap_or_default()),
            (None, _) => Right::Reading,
        };
        let side = |id: &'static str, path: &PathBuf, right: &Right, buttons: AnyElement| {
            let picture = match right {
                Right::Ready(image, _) => {
                    img(image.clone()).size_full().object_fit(ObjectFit::Contain).into_any_element()
                }
                Right::Broken => div()
                    .text_color(colour(QUIET))
                    .child(tr("Không đọc được ảnh này.", "This photo cannot be read."))
                    .into_any_element(),
                Right::Reading => {
                    pulse(id, div().text_color(colour(QUIET)).child(tr("Đang đọc ảnh…", "Reading the photo…")))
                        .into_any_element()
                }
            };
            let facts = match right {
                Right::Ready(_, shot) => shot::facts(shot),
                _ => None,
            };
            let mark = self.mark_of(path);
            let name = SharedString::from(stem(path));
            div()
                .id(id)
                .test_support()
                .role(Role::Group)
                .aria_label(name.clone())
                .aria_description(mark.map(mark_name).unwrap_or_default())
                .flex_1()
                .min_w_0()
                .h_full()
                .flex()
                .flex_col()
                .gap_3()
                .child(div().flex_1().min_h_0().flex().items_center().justify_center().child(picture))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .font_weight(FontWeight::SEMIBOLD)
                        .children((mark == Some(Mark::Keep)).then(|| star(14., WAX)))
                        .child(div().min_w_0().truncate().child(name))
                        .children(facts.map(|facts| {
                            div()
                                .min_w_0()
                                .truncate()
                                .caption()
                                .font_weight(FontWeight::NORMAL)
                                .text_color(colour(QUIET))
                                .child(facts)
                        })),
                )
                .child(buttons)
        };
        let on_left = self.render_mark_buttons(["keep-left", "reject-left"], current, cx).into_any_element();
        let on_right = self.render_mark_buttons(["keep-right", "reject-right"], &versus.other, cx).into_any_element();
        let ready = matches!(versus.right, Right::Ready(..));
        let help = tr(
            "Mũi tên ← → đổi ảnh bên phải. Ảnh bên trái đứng yên để bạn so.",
            "Use ← → to change the photo on the right. The left one stays so you can compare.",
        );
        Some(
            div()
                .size_full()
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .p(px(margin))
                        .flex()
                        .gap(px(margin))
                        .child(side("versus-left", current, &left, on_left))
                        .child(side("versus-right", &versus.other, &versus.right, on_right)),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .bg(colour(TRAY))
                        .px(px(margin))
                        .py_4()
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(div().flex_1().min_w_0().text_color(colour(QUIET)).child(help))
                        .child(button(
                            "end-versus",
                            tr("Thôi so", "Stop comparing"),
                            Look::Plain,
                            false,
                            Some("Esc".into()),
                            cx.listener(|this, _, _, cx| this.end_versus(cx)),
                        ))
                        .child(button(
                            "prefer-right",
                            tr("Ảnh phải đẹp hơn", "Right one is better"),
                            Look::Main,
                            !ready,
                            Some("↩".into()),
                            cx.listener(|this, _, _, cx| this.prefer_right(cx)),
                        )),
                )
                .into_any_element(),
        )
    }
}

#[cfg(test)]
impl Workspace {
    pub fn versus_is_broken(&self) -> bool {
        self.versus.as_ref().is_some_and(|versus| matches!(versus.right, Right::Broken))
    }

    /// Tên hai ảnh, khi cả hai đã hiện.
    pub fn versus_names(&self) -> Option<(String, String)> {
        let versus = self.versus.as_ref().filter(|versus| matches!(versus.right, Right::Ready(..)))?;
        Some((stem(self.current.as_ref()?), stem(&versus.other)))
    }
}
