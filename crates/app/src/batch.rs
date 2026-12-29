//! Chọn nhiều ảnh, áp một kiểu chỉnh cho cả bộ.

use std::{collections::HashSet, path::PathBuf, time::Duration};

use gpui_kit::{Context, Modifiers};
use mau_phim_core::{
    edits::Params,
    lang::{Both, Say, both, photos},
    say,
};
use mau_phim_service::Applied;

use crate::{
    history::History,
    notices::{Act, Kind, Notice},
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
