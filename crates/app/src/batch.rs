//! Chọn nhiều ảnh, áp một kiểu chỉnh cho cả bộ.

use std::{collections::HashSet, path::PathBuf, time::Duration};

use gpui_kit::{Context, Modifiers};
use mau_phim_service::Applied;

use crate::{
    history::History,
    notices::Kind,
    workspace::{Workspace, short, work},
};

/// "Không xuất được IMG_4. Lý do." Nhiều ảnh thì nêu vài tên đầu.
pub fn list_of(what: &str, failed: &[(PathBuf, String)]) -> Option<String> {
    let (_, why) = failed.first()?;
    let names: Vec<_> = failed.iter().take(3).map(|(path, _)| short(path)).collect();
    let rest = match failed.len() - names.len() {
        0 => String::new(),
        more => format!(" và {more} ảnh khác"),
    };
    Some(format!("{what} {}{rest}. {why}", names.join(", ")))
}

impl Workspace {
    /// ⌘-bấm và ⇧-bấm chọn được ngay, không cần bật chế độ chọn trước.
    pub fn click_photo(&mut self, path: PathBuf, keys: Modifiers, cx: &mut Context<Self>) {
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

    pub fn apply_to_picked(&mut self, cx: &mut Context<Self>) {
        let others = self.others();
        if self.applying || self.is_exporting() || others.is_empty() || !self.is_open() {
            return;
        }
        self.applying = true;
        self.notices.dismiss("apply");
        self.save_now(cx);
        cx.notify();
        let (service, params) = (self.service.clone(), self.params());
        cx.spawn(async move |this, cx| {
            // Ghi nốt những gì đang chờ, để bản cũ không đè lên bản vừa áp.
            while this.read_with(cx, |this, _| this.saver.is_busy()).unwrap_or(false) {
                cx.background_executor().timer(Duration::from_millis(20)).await;
            }
            let wanted = params.clone();
            let results = work(cx, move || Ok(service.apply_edit(&others, &wanted))).await;
            this.update(cx, |this, cx| {
                this.applying = false;
                match results {
                    Ok(results) => {
                        let mut failed = Vec::new();
                        let total = results.len();
                        for Applied { path, before, error } in results {
                            let changed = error.as_ref().is_none_or(|error| error.kind == "read_only");
                            if let Some(before) = before.filter(|_| changed) {
                                let known = this.edits.entry(path.clone());
                                known.or_insert_with(|| History::new(before)).change(params.clone(), false);
                            }
                            match error {
                                Some(error) => failed.push((path, error.message)),
                                None => {
                                    this.saver.forget(&path);
                                    this.unsaved.remove(&path);
                                }
                            }
                        }
                        this.tell_unsaved(cx);
                        let done = total - failed.len();
                        let done = (done > 0).then(|| format!("Đã áp cho {done} ảnh."));
                        let kind = if failed.is_empty() { Kind::Done } else { Kind::Error };
                        let text: Vec<_> = done.into_iter().chain(list_of("Chưa lưu được", &failed)).collect();
                        this.say("apply", kind, text.join(" "), cx);
                    }
                    Err(error) => this.say("apply", Kind::Error, error.message, cx),
                }
            })
            .ok();
        })
        .detach();
    }
}
