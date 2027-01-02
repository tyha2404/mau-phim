//! Giữ hoặc loại ảnh, và chỉ xem các ảnh có một dấu.

use std::path::{Path, PathBuf};

use gpui_kit::{
    Bounds, Context, IntoElement, MouseButton, PathBuilder, Pixels, Window, base::TestSupportExt as _, canvas, div,
    point, prelude::*, px,
};
use mau_phim_core::{
    Error,
    lang::{Say, both, tr},
    marks::{self, Mark, Marks},
    say,
};
use mau_phim_service::Failure;

use crate::{
    commands::{Compare, Keep, Redo, Reject, ToggleZoom, Undo, tip},
    controls::{icon_button, link},
    history::History,
    icons::Icon,
    notices::Kind,
    sliders::face_choice,
    theme::*,
    workspace::{Workspace, file_name, work},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Show {
    #[default]
    All,
    Only(Mark),
    /// Ảnh nét nhất mỗi loạt và ảnh đứng riêng.
    Worth,
    /// Ảnh tương tự, kém nét hoặc có thể mờ.
    Rest,
}

/// Ngôi sao cho ảnh được giữ.
pub fn star(side: f32, hue: u32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds: Bounds<Pixels>, _, window, _| {
            let mut path = PathBuilder::fill();
            for i in 0..10 {
                let turn = std::f32::consts::PI * (i as f32 / 5. - 0.5);
                let reach = bounds.size.width * if i % 2 == 0 { 0.5 } else { 0.21 };
                let at = bounds.center() + point(reach * turn.cos(), reach * turn.sin());
                if i == 0 { path.move_to(at) } else { path.line_to(at) }
            }
            path.close();
            if let Ok(path) = path.build() {
                window.paint_path(path, colour(hue));
            }
        },
    )
    .size(px(side))
}

/// Gạch chéo như trên tờ in phim, cho ảnh bị loại.
pub fn cross(hue: u32, width: f32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds: Bounds<Pixels>, _, window, _| {
            let ends = [(bounds.origin, bounds.bottom_right()), (bounds.top_right(), bounds.bottom_left())];
            for (from, to) in ends {
                let mut path = PathBuilder::stroke(px(width));
                path.move_to(from);
                path.line_to(to);
                if let Ok(path) = path.build() {
                    window.paint_path(path, colour(hue));
                }
            }
        },
    )
    .size_full()
}

pub fn mark_name(mark: Mark) -> &'static str {
    match mark {
        Mark::Keep => tr("Đã giữ", "Kept"),
        Mark::Reject => tr("Đã loại", "Rejected"),
    }
}

impl Workspace {
    pub fn mark_of(&self, path: &Path) -> Option<Mark> {
        self.marks.get(&file_name(path)).copied()
    }

    /// Dấu cho các ảnh đã chọn, ảnh bên phải khi đang so, hoặc ảnh đang mở. Bấm lần nữa là bỏ.
    pub fn mark(&mut self, mark: Mark, cx: &mut Context<Self>) {
        self.mark_photos(&self.targets(), mark, cx);
    }

    fn targets(&self) -> Vec<PathBuf> {
        if let Some(other) = self.versus_path() {
            return vec![other];
        }
        let picked = self.picked_paths();
        if picked.is_empty() { self.current.iter().cloned().collect() } else { picked }
    }

    /// Đánh dấu rồi sang ảnh kế. Đang chọn nhiều ảnh hoặc đang so thì chỉ đánh dấu.
    pub fn mark_and_go(&mut self, mark: Mark, cx: &mut Context<Self>) {
        let alone = self.versus.is_none() && self.picked_paths().is_empty();
        // Giữ phím thì lệnh tới nhanh hơn ảnh: không đánh dấu ảnh mà người dùng chưa thấy.
        if alone && !self.is_seen() {
            return;
        }
        // Tìm ảnh kế trước, vì ảnh này có thể rời bộ lọc ngay khi đổi dấu.
        let next = self.current.as_ref().filter(|_| alone).and_then(|current| self.along(current, 1));
        self.set_marks(&self.targets(), Some(mark), cx);
        if let Some(next) = next {
            self.open_photo(next, cx);
        }
    }

    pub fn mark_photos(&mut self, paths: &[PathBuf], mark: Mark, cx: &mut Context<Self>) {
        let same = paths.iter().all(|path| self.mark_of(path) == Some(mark));
        self.set_marks(paths, (!same).then_some(mark), cx);
    }

    /// Trả từng ảnh về dấu cũ. Ảnh đã rời thư mục thì thôi.
    pub fn restore_marks(&mut self, before: Vec<(PathBuf, Option<Mark>)>, cx: &mut Context<Self>) {
        self.notices.dismiss("group-marks");
        let here: std::collections::HashSet<_> = self.all_photos.iter().flatten().map(|photo| &photo.path).collect();
        let before: Vec<_> = before.into_iter().filter(|(path, _)| here.contains(path)).collect();
        for (path, mark) in before {
            self.set_marks(std::slice::from_ref(&path), mark, cx);
        }
    }

    pub fn set_marks(&mut self, paths: &[PathBuf], mark: Option<Mark>, cx: &mut Context<Self>) {
        if paths.is_empty() {
            return;
        }
        for path in paths {
            match mark {
                Some(mark) => self.marks.insert(file_name(path), mark),
                None => self.marks.remove(&file_name(path)),
            };
        }
        self.sift();
        self.drop_hidden_picks();
        self.keep_marks(cx);
        cx.notify();
    }

    /// Ảnh vừa ra khỏi bộ lọc thì không còn được chọn ngầm.
    pub fn drop_hidden_picks(&mut self) {
        if let Some(picked) = &mut self.picked {
            let shown = self.photos.iter().flatten();
            let shown: std::collections::HashSet<_> = shown.map(|photo| &photo.path).collect();
            picked.retain(|path| shown.contains(path));
            if picked.is_empty() {
                self.picked = None;
            }
        }
    }

    /// Lưu các dấu đang có.
    pub fn keep_marks(&mut self, cx: &mut Context<Self>) {
        let Some(folder) = self.settings.folder.clone() else { return };
        self.marks_waiting = Some((folder, self.marks.clone()));
        self.write_marks(cx);
    }

    /// Ghi lần lượt ở nền; bấm nhanh thì chỉ bản cuối được ghi.
    fn write_marks(&mut self, cx: &mut Context<Self>) {
        if self.marks_writing.is_some() {
            return;
        }
        let Some((folder, marks)) = self.marks_waiting.take() else { return };
        self.marks_writing = Some((folder.clone(), marks.clone()));
        cx.spawn(async move |this, cx| {
            let saved = work(cx, move || Ok(marks::save(&folder, &marks))).await;
            this.update(cx, |this, cx| {
                this.marks_writing = None;
                match saved {
                    Ok(Ok(())) => this.notices.dismiss("marks"),
                    Ok(Err(error)) => this.marks_failed(error, cx),
                    Err(error) => this.say("marks", Kind::Error, error.message, cx),
                }
                this.write_marks(cx);
            })
            .ok();
        })
        .detach();
    }

    pub fn marks_failed(&mut self, error: Error, cx: &mut Context<Self>) {
        let text: Say = match error {
            Error::ReadOnly(_) => both(
                "Thư mục này không cho ghi, nên dấu giữ và loại chỉ còn tới khi đóng app. Chép ảnh vào máy để giữ dấu.",
                "This folder is read-only, so your marks last only until you close the app. Copy the photos to your Mac to keep them.",
            )
            .into(),
            Error::NewerVersion => both(
                "Dấu giữ và loại ở đây là của bản MauPhim mới hơn, nên dấu bạn đặt bây giờ sẽ không được lưu. Hãy cập nhật app.",
                "The marks here come from a newer MauPhim, so marks you set now are not saved. Please update the app.",
            )
            .into(),
            other => {
                let Say { vi, en } = Failure::from(other).message;
                say!("Chưa lưu được dấu giữ và loại. {vi}", "Your marks were not saved. {en}")
            }
        };
        self.say("marks", Kind::Error, text, cx);
    }

    /// Đóng app: ghi nốt, không đợi nền.
    pub fn flush_marks(&mut self) {
        if let Some((folder, marks)) = self.marks_waiting.take().or(self.marks_writing.take())
            && let Err(error) = marks::save(&folder, &marks)
        {
            eprintln!("mau-phim: marks: {error}");
        }
    }

    /// Dấu đọc từ thư mục vừa mở. Bản đang chờ ghi thì mới hơn file.
    pub fn take_marks(&mut self, folder: &Path, marks: mau_phim_core::Result<Marks>, cx: &mut Context<Self>) {
        let waiting = self.marks_waiting.iter().chain(&self.marks_writing).find(|(each, _)| each == folder);
        let waiting = waiting.map(|(_, marks)| marks.clone());
        self.marks = Marks::new();
        self.notices.dismiss("marks");
        match (waiting, marks) {
            (Some(marks), _) | (None, Ok(marks)) => self.marks = marks,
            (None, Err(error)) => self.marks_failed(error, cx),
        }
        self.sift();
    }

    /// Lọc lại các ảnh trên dải.
    pub fn sift(&mut self) {
        let Some(all) = &self.all_photos else { return self.photos = None };
        self.photos = Some(all.iter().filter(|photo| self.fits(&photo.path)).cloned().collect());
    }

    fn fits(&self, path: &Path) -> bool {
        match self.show {
            Show::All => true,
            Show::Only(mark) => self.mark_of(path) == Some(mark),
            Show::Worth => !self.is_rest(path),
            Show::Rest => self.is_rest(path),
        }
    }

    /// Đi `by` ảnh trên dải từ `from`, kể cả khi `from` vừa ra khỏi bộ lọc.
    pub fn along(&self, from: &Path, by: isize) -> Option<PathBuf> {
        let shown = self.photos.as_ref()?;
        let at = match shown.iter().position(|photo| photo.path == from) {
            Some(at) => at.checked_add_signed(by)?,
            None => {
                let before = self.all_photos.iter().flatten().take_while(|photo| photo.path != from);
                let before = before.filter(|photo| self.fits(&photo.path)).count();
                before.checked_add_signed(by - by.signum().max(0))?
            }
        };
        shown.get(at).map(|photo| photo.path.clone())
    }

    pub fn show_only(&mut self, show: Show, cx: &mut Context<Self>) {
        self.show = show;
        self.sift();
        self.picked = None;
        self.last_picked = None;
        self.end_versus(cx);
        // Ảnh đang mở không có trong bộ lọc thì mở ảnh đầu tiên của bộ lọc.
        if self.position().is_none()
            && let Some(first) = self.photos.iter().flatten().next().map(|photo| photo.path.clone())
        {
            self.open_photo(first, cx);
        }
        self.scroll_to_open(crate::strip::columns(self.is_wide()));
        cx.notify();
    }

    pub fn count(&self, mark: Mark) -> usize {
        self.all_photos.iter().flatten().filter(|photo| self.mark_of(&photo.path) == Some(mark)).count()
    }

    pub fn render_filter(&self, wide: bool, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let all = self.all_photos.as_ref().map_or(0, Vec::len);
        let choices = [
            ("show-all", tr("Tất cả ảnh", "All photos"), Show::All, all),
            ("show-kept", mark_name(Mark::Keep), Show::Only(Mark::Keep), self.count(Mark::Keep)),
            ("show-rejected", mark_name(Mark::Reject), Show::Only(Mark::Reject), self.count(Mark::Reject)),
        ];
        let row = choices.map(|(id, name, show, count)| {
            let chosen = self.show == show;
            let hue = if chosen { WAX } else { INK };
            let sign = match show {
                Show::All | Show::Worth | Show::Rest => None,
                Show::Only(Mark::Keep) => Some(star(12., hue).into_any_element()),
                Show::Only(Mark::Reject) => Some(div().size(px(9.)).child(cross(hue, 2.)).into_any_element()),
            };
            // Dải hẹp chỉ đủ chỗ cho hình; số vẫn có trong lời nhắc.
            let text = match (show, wide) {
                (Show::All, true) => Some(tr("Tất cả", "All").to_owned()),
                (Show::Only(_), false) => None,
                _ => Some(count.to_string()),
            };
            let face = div().flex().items_center().gap_1().children(sign).children(text);
            let pick = cx.listener(move |this, _, _, cx| this.show_only(show, cx));
            face_choice(id, format!("{name}: {count}"), face, chosen, Some(name.into()), pick)
        });
        div().px_4().pb_2().flex().gap_1().children(row)
    }

    /// Dải trống vì bộ lọc: nói cách làm cho nó có ảnh.
    pub fn render_nothing_shown(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let text = match self.show {
            Show::Only(Mark::Reject) => {
                tr("Chưa loại ảnh nào. Bấm X khi thấy ảnh hỏng.", "Nothing rejected yet. Press X on a bad photo.")
            }
            Show::Worth | Show::Rest => tr("Không còn ảnh nào ở đây.", "No photos left here."),
            _ => tr("Chưa giữ ảnh nào. Bấm P khi thấy ảnh đẹp.", "Nothing kept yet. Press P on a good photo."),
        };
        div().id("nothing-shown").test_support().px_4().text_color(colour(QUIET)).child(text).child(link(
            "show-all-again",
            tr("Xem tất cả ảnh", "Show all photos"),
            cx.listener(|this, _, _, cx| this.show_only(Show::All, cx)),
        ))
    }

    /// Hai nút dấu cho một ảnh. `ids` khác nhau khi có hai ảnh trên màn hình.
    pub fn render_mark_buttons(
        &self,
        ids: [&'static str; 2],
        path: &Path,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let now = self.mark_of(path);
        let one = |id, label: &'static str, mark: Mark, tip| {
            let path = path.to_owned();
            let press = cx.listener(move |this: &mut Self, event: &gpui_kit::ClickEvent, window, cx| {
                this.mark_photos(std::slice::from_ref(&path), mark, cx);
                // Bấm chuột xong thì phím lại là của ảnh; đi bằng Tab thì giữ chỗ.
                if !event.is_keyboard() {
                    this.focus_photo(window, cx);
                }
            });
            div().w(px(72.)).h(px(32.)).flex().child(face_choice(id, label, label, now == Some(mark), Some(tip), press))
        };
        div().flex().gap_2().child(one(ids[0], tr("Giữ", "Keep"), Mark::Keep, tip(&Keep))).child(one(
            ids[1],
            tr("Loại", "Reject"),
            Mark::Reject,
            tip(&Reject),
        ))
    }

    /// Thanh trên ảnh lớn.
    pub fn render_marks_bar(&self, margin: f32, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let current = self.current.as_ref()?;
        let place = self.position().zip(self.photos.as_ref()).map(|(at, all)| format!("{} / {}", at + 1, all.len()));
        let several = self.all_photos.as_ref().is_some_and(|all| all.len() > 1);
        let wide = self.is_wide();
        let word = |text: &'static str| wide.then_some(text);
        let ready = self.is_open();
        let history = self.edits.get(current);
        let can_undo = ready && (self.group.is_some() || history.is_some_and(History::can_undo));
        let can_redo = ready && (self.undone.is_some() || history.is_some_and(History::can_redo));
        let pair = icon_button(
            "compare-photos",
            Icon::Pair,
            tr("So hai ảnh", "Compare two"),
            word(tr("So hai ảnh", "Compare two")),
            !ready,
            tip(&Compare),
            cx.listener(|this, _, window, cx| this.start_versus(window, cx)),
        );
        let step = |id, sign, label, closer: bool, off: bool| {
            let press =
                cx.listener(move |this, _, window: &mut Window, cx| this.zoom_step(closer, window.scale_factor(), cx));
            icon_button(id, sign, label, None, !ready || off, label.into(), press).into_any_element()
        };
        let level = if self.is_zoomed() { format!("{}%", self.percent()) } else { tr("Vừa", "Fit").into() };
        let toggle = face_choice(
            "zoom-level",
            tr("Mức phóng", "Zoom level"),
            div().steady_digits().child(level.clone()),
            false,
            Some(tip(&ToggleZoom)),
            cx.listener(|this, _, _, cx| this.toggle_zoom(None, cx)),
        );
        let zoom = div()
            .flex()
            .gap_1()
            .child(step("zoom-out", Icon::Minus, tr("Thu nhỏ", "Zoom out"), false, !self.is_zoomed()))
            .child(div().w(px(52.)).flex().child(toggle.aria_value(level)))
            .child(step("zoom-in", Icon::Plus, tr("Phóng to", "Zoom in"), true, self.is_closest()));
        // Nhấn xuống là xem, thả ra là thôi; thả ở đâu cửa sổ cũng nghe được.
        let original = div()
            .id("compare")
            .test_support()
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.compare(true, cx)))
            .child(icon_button(
                "compare-button",
                Icon::Eye,
                tr("Giữ xem ảnh gốc", "Hold to see original"),
                word(tr("Ảnh gốc", "Original")),
                !ready || !self.has_look(),
                tr("Giữ để xem ảnh gốc \\", "Hold to see the original \\").into(),
                |_, _, _| {},
            ));
        let steps = div()
            .flex()
            .gap_1()
            .child(icon_button(
                "undo",
                Icon::Undo,
                tr("Hoàn tác", "Undo"),
                None,
                !can_undo,
                tip(&Undo),
                cx.listener(|this, _, _, cx| this.undo(cx)),
            ))
            .child(icon_button(
                "redo",
                Icon::Redo,
                tr("Làm lại", "Redo"),
                None,
                !can_redo,
                tip(&Redo),
                cx.listener(|this, _, _, cx| this.redo(cx)),
            ));
        Some(
            div()
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .px(px(margin))
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(self.render_mark_buttons(["keep", "reject"], current, cx))
                        .when(several, |this| this.child(pair)),
                )
                .child(div().steady_digits().text_color(colour(QUIET)).whitespace_nowrap().children(place))
                .child(div().flex().gap(px(if wide { 12. } else { 8. })).child(zoom).child(original).child(steps)),
        )
    }
}

#[cfg(test)]
impl Workspace {
    pub fn marks_are_saved(&self) -> bool {
        self.marks_waiting.is_none() && self.marks_writing.is_none()
    }
}
