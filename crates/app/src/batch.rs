//! Chọn nhiều ảnh, áp một kiểu chỉnh cho cả bộ.

use std::{collections::HashSet, path::PathBuf, time::Duration};

use gpui_kit::{Context, FontWeight, IntoElement, Modifiers, base::TestSupportExt as _, div, prelude::*, px};
use mau_phim_core::{
    edits::Params,
    lang::{Both, Say, both, photos, tr},
    marks::Mark,
    say,
};
use mau_phim_service::Applied;

use crate::{
    commands::{TrashPhotos, tip},
    controls::face_button,
    controls::{Look, button},
    history::History,
    icons::{Icon, icon},
    notices::{Act, Kind, Notice},
    theme::{INK, LINE},
    workspace::{Batch, Workspace, short, work},
};

/// "Không xuất được IMG_4. Lý do." Nhiều ảnh thì nêu vài tên đầu.
pub fn list_of(what: Both, failed: &[(PathBuf, Say)]) -> Option<Say> {
    let (_, why) = failed.first()?;
    let names: Vec<_> = failed.iter().take(3).map(|(path, _)| short(path)).collect();
    let (more, names) = (failed.len() - names.len(), names.join(", "));
    let rest = if more == 0 { Say::default() } else { say!(" và {more} ảnh khác", " and {more} more") };
    Some(Say {
        vi: format!("{} {names}{}. {}", what.vi, rest.vi, why.vi),
        en: format!("{} {names}{}. {}", what.en, rest.en, why.en),
    })
}

impl Workspace {
    /// ⌘-bấm và ⇧-bấm chọn được ngay, không cần bật chế độ chọn trước.
    pub fn click_photo(&mut self, path: PathBuf, keys: Modifiers, cx: &mut Context<Self>) {
        if self.versus_path().is_some() {
            return self.show_beside(path, cx);
        }
        if self.picked.is_none() && !keys.shift && !keys.platform {
            return self.open_photo(path, cx);
        }
        let mut picked = self.picked.take().unwrap_or_else(|| self.current.iter().cloned().collect());
        let paths: Vec<_> = self.photos.iter().flatten().map(|photo| &photo.path).collect();
        let place = |wanted: Option<&PathBuf>| paths.iter().position(|each| Some(*each) == wanted);
        let from = place(self.last_picked.as_ref().or(self.current.as_ref()));
        match (keys.shift, from, place(Some(&path))) {
            (true, Some(from), Some(to)) => {
                picked.extend(paths[from.min(to)..=from.max(to)].iter().map(|path| (*path).clone()))
            }
            _ => {
                if !picked.remove(&path) {
                    picked.insert(path.clone());
                }
            }
        }
        self.last_picked = Some(path);
        self.picked = Some(picked);
        cx.notify();
    }

    pub fn toggle_picking(&mut self, cx: &mut Context<Self>) {
        self.last_picked = self.current.clone();
        self.picked = match self.picked {
            Some(_) => None,
            None => Some(self.current.iter().cloned().collect::<HashSet<_>>()),
        };
        cx.notify();
    }

    /// Các ảnh được chọn, theo thứ tự trong thư mục.
    pub fn picked_paths(&self) -> Vec<PathBuf> {
        let Some(picked) = &self.picked else { return Vec::new() };
        self.photos.iter().flatten().map(|photo| &photo.path).filter(|path| picked.contains(*path)).cloned().collect()
    }

    /// Các ảnh được chọn, trừ ảnh đang mở.
    pub fn others(&self) -> Vec<PathBuf> {
        self.picked_paths().into_iter().filter(|path| self.current.as_ref() != Some(path)).collect()
    }

    pub fn toggle_pick(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.current.clone() else { return };
        let mut picked = self.picked.take().unwrap_or_default();
        if !picked.remove(&path) {
            picked.insert(path.clone());
        }
        self.last_picked = Some(path);
        self.picked = Some(picked).filter(|picked| !picked.is_empty());
        cx.notify();
    }

    pub fn pick_all(&mut self, cx: &mut Context<Self>) {
        let all: HashSet<_> = self.photos.iter().flatten().map(|photo| photo.path.clone()).collect();
        if !all.is_empty() {
            self.picked = Some(all);
            cx.notify();
        }
    }

    pub fn stop_picking(&mut self, cx: &mut Context<Self>) {
        // Esc thôi việc đang dở trước, rồi mới bỏ chọn ảnh.
        if self.is_sampling() {
            self.sampling = false;
        } else {
            self.picked = None;
        }
        cx.notify();
    }

    /// Đặt hoặc bỏ dấu cho mọi ảnh đã chọn. Khác phím P, X: ảnh đã có dấu đó thì giữ nguyên.
    pub fn mark_picked(&mut self, mark: Option<Mark>, cx: &mut Context<Self>) {
        self.mark_group(self.picked_paths(), mark, cx);
    }

    /// Đánh dấu nhiều ảnh một lúc, kèm cách lấy lại dấu cũ.
    pub fn mark_group(&mut self, paths: Vec<PathBuf>, mark: Option<Mark>, cx: &mut Context<Self>) {
        let before: Vec<_> = paths.iter().map(|path| (path.clone(), self.mark_of(path))).collect();
        if before.iter().all(|(_, old)| *old == mark) {
            return;
        }
        self.set_marks(&paths, mark, cx);
        let (count, en) = (paths.len(), photos(paths.len()));
        let said = match mark {
            Some(Mark::Keep) => say!("Đã giữ {count} ảnh.", "Kept {en}."),
            Some(Mark::Reject) => say!("Đã loại {count} ảnh.", "Rejected {en}."),
            None => say!("Đã bỏ dấu {count} ảnh.", "Cleared the mark on {en}."),
        };
        let said = Say::join(std::iter::once(said).chain(self.emptied_series(&paths)));
        self.tell(Notice::new("group-marks", Kind::Done, said).act(Act::UndoMarks(before)), cx);
    }

    /// Các nút cho cả nhóm đã chọn.
    pub fn render_group_marks(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let busy = self.binning || self.applying || self.is_exporting();
        let one = |id, label: &'static str, mark| {
            let press = cx.listener(move |this: &mut Self, event: &gpui_kit::ClickEvent, window, cx| {
                this.mark_picked(mark, cx);
                // Bấm chuột xong thì phím lại là của ảnh; đi bằng Tab thì giữ chỗ.
                if !event.is_keyboard() {
                    this.focus_photo(window, cx);
                }
            });
            div().flex_1().min_w_0().flex().flex_col().child(button(id, label, Look::Plain, busy, None, press))
        };
        div()
            .flex()
            .gap_2()
            .child(one("pick-keep", tr("Giữ", "Keep"), Some(Mark::Keep)))
            .child(one("pick-reject", tr("Loại", "Reject"), Some(Mark::Reject)))
            .child(one("pick-clear", tr("Bỏ dấu", "Clear"), None))
    }

    /// Số ảnh đã chọn, và Thùng rác cho chúng ở cuối hàng.
    pub fn render_picked_header(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let chosen = self.picked.as_ref().map_or(0, |picked| picked.len());
        let en = photos(chosen);
        let text = say!("Đã chọn {chosen} ảnh", "{en} selected").to_string();
        let trash = (chosen > 0).then(|| {
            let count = self.picked_paths().len();
            let en = photos(count);
            let label = say!("Bỏ {count} ảnh vào Thùng rác", "Move {en} to the Trash").to_string();
            let busy = self.binning || self.applying || self.is_exporting();
            let press = cx.listener(|this, _, window, cx| this.ask_trash(window, cx));
            let face = icon(Icon::Trash, 18., if busy { LINE } else { INK });
            face_button("pick-trash", label, face, Look::Icon, busy, Some(tip(&TrashPhotos)), press)
        });
        let count = div()
            .id("picked-count")
            .test_support()
            .aria_label(text.clone())
            .flex_1()
            .min_w_0()
            .truncate()
            .font_weight(FontWeight::SEMIBOLD)
            .child(text);
        div().min_h(px(32.)).flex().items_center().gap_2().child(count).children(trash)
    }

    pub fn copy_look(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.current.clone().filter(|_| self.is_open()) else { return };
        self.copied = Some(self.params());
        let name = short(&path);
        let text = say!(
            "Đã chép kiểu chỉnh của {name}. Sang ảnh khác rồi bấm ⌘V để dán.",
            "Copied the look of {name}. Go to another photo and press ⌘V to paste."
        );
        self.say("paste", Kind::Done, text, cx);
    }

    /// Dán vào các ảnh đã chọn, hoặc ảnh đang mở.
    pub fn paste_look(&mut self, cx: &mut Context<Self>) {
        let Some(params) = self.copied.clone() else {
            let text = both(
                "Chưa chép kiểu nào. Mở ảnh có màu bạn thích rồi bấm ⌘C.",
                "Nothing copied yet. Open a photo whose colours you like and press ⌘C.",
            );
            return self.say("paste", Kind::Done, text, cx);
        };
        self.notices.dismiss("paste");
        let paths = self.picked_paths();
        if paths.is_empty() {
            self.change(self.params().with_look(&params), cx);
            return self.show_maker_in_use(cx);
        }
        self.apply(paths, params, cx);
    }

    pub fn apply_to_picked(&mut self, cx: &mut Context<Self>) {
        if self.is_open() {
            self.apply(self.others(), self.params(), cx);
        }
    }

    pub fn apply(&mut self, mut paths: Vec<PathBuf>, params: Params, cx: &mut Context<Self>) {
        if self.applying || self.binning || self.is_exporting() || paths.is_empty() {
            return;
        }
        self.applying = true;
        self.notices.dismiss("apply");
        self.group = None;
        self.undone = None;
        let mut done = paths.len();
        let mut changed = Vec::new();
        // Ảnh đang mở đổi ngay; các ảnh khác được ghi ở nền.
        if let Some(open) = self.current.clone().filter(|open| self.is_open() && paths.contains(open)) {
            paths.retain(|path| *path != open);
            let wanted = self.params().with_look(&params);
            if self.params() != wanted {
                self.change(wanted, cx);
                changed.push(open);
            }
            self.show_maker_in_use(cx);
        }
        self.save_now(cx);
        cx.notify();
        let service = self.service.clone();
        cx.spawn(async move |this, cx| {
            // Ghi nốt những gì đang chờ, để bản cũ không đè lên bản vừa áp.
            while this.read_with(cx, |this, _| this.saver.is_busy()).unwrap_or(false) {
                cx.background_executor().timer(Duration::from_millis(20)).await;
            }
            let wanted = params.clone();
            let results = work(cx, move || Ok(service.apply_edit(&paths, &wanted))).await;
            this.update(cx, |this, cx| {
                this.applying = false;
                let results = match results {
                    Ok(results) => results,
                    Err(error) => return this.say("apply", Kind::Error, error.message, cx),
                };
                let mut failed = Vec::new();
                for Applied { path, before, ai, error } in results {
                    // Thư mục khoá ghi: ảnh vẫn đổi trong app, chỉ là chưa lưu được.
                    let applied = error.as_ref().is_none_or(|error| error.kind == "read_only");
                    if let Some(before) = before.filter(|_| applied) {
                        if let Some(ai) = ai {
                            this.asked.entry(path.clone()).or_insert(ai);
                        }
                        let history = this.edits.entry(path.clone()).or_insert_with(|| History::new(before));
                        let wanted = history.now().with_look(&params);
                        if *history.now() != wanted {
                            history.change(wanted, false);
                            changed.push(path.clone());
                        }
                    }
                    match error {
                        Some(error) => failed.push((path, error.message)),
                        None => {
                            this.saver.forget(&path);
                            this.unsaved.remove(&path);
                        }
                    }
                }
                // Ảnh đã được chỉnh tiếp trong lúc chờ thì không còn thuộc về nhóm.
                changed.retain(|path| {
                    this.edits.get(path).is_some_and(|history| *history.now() == history.now().with_look(&params))
                });
                this.group = Some(Batch { paths: changed }).filter(|group| !group.paths.is_empty());
                this.tell_unsaved(cx);
                done -= failed.len();
                let en = photos(done);
                let made = (done > 0).then(|| say!("Đã áp cho {done} ảnh.", "Applied to {en}."));
                let kind = if failed.is_empty() { Kind::Done } else { Kind::Error };
                let text = made.into_iter().chain(list_of(both("Chưa lưu được", "Could not save"), &failed));
                let mut notice = Notice::new("apply", kind, Say::join(text));
                if !failed.is_empty() {
                    let paths = failed.into_iter().map(|(path, _)| path).collect();
                    notice = notice.act(Act::RetryApply { paths, params });
                }
                if this.group.is_some() {
                    notice = notice.act(Act::UndoGroup);
                }
                this.tell(notice, cx);
            })
            .ok();
        })
        .detach();
    }
}
