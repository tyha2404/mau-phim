//! Bỏ ảnh đã loại, hoặc ảnh đã chọn, vào Thùng rác. Luôn hỏi trước, và không bao giờ xoá hẳn.

use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};

use gpui_kit::{Context, IntoElement, Role, Window, base::TestSupportExt as _, div, prelude::*, px};
use mau_phim_core::{
    lang::{Say, both, photos, tr},
    marks::{self, Mark},
    say,
};
use mau_phim_service::Binned;

use crate::{
    batch::list_of,
    commands::CloseDialog,
    controls::{Look, button, face_button},
    marks_bar::Show,
    notices::{Kind, Notice},
    shortcuts::dialog,
    theme::*,
    workspace::{Workspace, file_name, work},
};

/// Các ảnh sắp vào Thùng rác, chốt ngay lúc hỏi.
pub struct Doomed {
    paths: Vec<PathBuf>,
    /// Lấy theo dấu loại, chứ không phải do người dùng chọn.
    rejected: bool,
}

impl Workspace {
    /// Mọi ảnh đã loại trong thư mục đang mở.
    fn rejected(&self) -> Vec<PathBuf> {
        let all = self.all_photos.iter().flatten().map(|photo| &photo.path);
        all.filter(|path| self.mark_of(path) == Some(Mark::Reject)).cloned().collect()
    }

    fn may_bin(&self) -> bool {
        !self.binning && !self.is_exporting() && !self.applying
    }

    /// Nút ở bộ lọc "Đã loại".
    pub fn ask_bin(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.ask(Doomed { paths: self.rejected(), rejected: true }, window, cx);
    }

    /// Phím Delete và nút của nhóm.
    pub fn ask_trash(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut paths = self.picked_paths();
        if paths.is_empty() {
            paths = self.current.iter().cloned().collect();
        }
        self.ask(Doomed { paths, rejected: false }, window, cx);
    }

    fn ask(&mut self, doomed: Doomed, window: &mut Window, cx: &mut Context<Self>) {
        if self.asking_bin.is_some() || doomed.paths.is_empty() || !self.may_bin() {
            return;
        }
        self.asking_bin = Some(doomed);
        window.focus(&self.bin_focus, cx);
        cx.notify();
    }

    fn answer_bin(&mut self, agreed: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(doomed) = self.asking_bin.take() else { return };
        self.focus_photo(window, cx);
        if agreed {
            self.bin(doomed, cx);
        }
        cx.notify();
    }

    #[cfg(test)]
    pub fn bin_rejected(&mut self, cx: &mut Context<Self>) {
        self.bin(Doomed { paths: self.rejected(), rejected: true }, cx);
    }

    fn bin(&mut self, Doomed { paths, rejected }: Doomed, cx: &mut Context<Self>) {
        let ready = self.may_bin() && !paths.is_empty();
        let Some(folder) = self.settings.folder.clone().filter(|_| ready) else { return };
        self.binning = true;
        // Bản chỉnh đang chờ được ghi trước, để lấy ảnh về thì vẫn còn.
        self.save_now(cx);
        let running = if rejected {
            both("Đang dọn ảnh đã loại…", "Moving rejected photos…")
        } else {
            both("Đang dọn ảnh…", "Moving photos…")
        };
        self.say("bin", Kind::Running, running, cx);
        let (service, round) = (self.service.clone(), self.folder_round);
        cx.spawn(async move |this, cx| {
            let results = work(cx, move || Ok(service.bin(&paths))).await;
            this.update(cx, |this, cx| {
                this.binning = false;
                match results {
                    Ok(results) => this.binned(&folder, round, results, cx),
                    Err(error) => this.say("bin", Kind::Error, error.message, cx),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn binned(&mut self, folder: &Path, round: usize, results: Vec<Binned>, cx: &mut Context<Self>) {
        let (gone, stayed): (Vec<_>, Vec<_>) = results.into_iter().partition(|one| one.error.is_none());
        let count = gone.iter().filter(|one| !one.missing).count();
        let gone: HashSet<_> = gone.into_iter().map(|one| one.path).collect();
        if self.folder_round == round {
            self.forget_photos(&gone, cx);
        } else {
            self.unmark_elsewhere(folder.to_owned(), &gone, cx);
        }
        let en = photos(count);
        let made = (count > 0).then(|| say!("Đã bỏ {count} ảnh vào Thùng rác.", "Moved {en} to the Trash."));
        let none = (count == 0 && stayed.is_empty())
            .then(|| both("Các ảnh này không còn trong thư mục.", "These photos are no longer in the folder.").into());
        let failed: Vec<_> = stayed.into_iter().filter_map(|one| Some((one.path, one.error?.message))).collect();
        let kind = if failed.is_empty() { Kind::Done } else { Kind::Error };
        let text = made.or(none).into_iter().chain(list_of(both("Chưa dọn được", "Could not move"), &failed));
        self.tell(Notice::new("bin", kind, Say::join(text)), cx);
    }

    /// Các ảnh không còn trong thư mục: bỏ khỏi dải ảnh và bỏ dấu.
    fn forget_photos(&mut self, gone: &HashSet<PathBuf>, cx: &mut Context<Self>) {
        if gone.is_empty() {
            return;
        }
        self.notices.forget(gone);
        let all = self.all_photos.take().unwrap_or_default();
        // Ảnh đang mở mà đi mất thì mở ảnh ngay sau nó, hoặc ngay trước khi nó ở cuối.
        let open = self.current.clone().filter(|current| gone.contains(current));
        let next = open.as_ref().and_then(|open| {
            let at = all.iter().position(|photo| photo.path == *open)?;
            let left = |photo: &&mau_phim_service::Entry| !gone.contains(&photo.path);
            let near = all[at..].iter().find(left).or_else(|| all[..at].iter().rev().find(left));
            near.map(|photo| photo.path.clone())
        });
        self.all_photos = Some(all.into_iter().filter(|photo| !gone.contains(&photo.path)).collect());
        for path in gone {
            self.forget_thumb(path, cx);
            self.marks.remove(&file_name(path));
        }
        self.keep_marks(cx);
        // Không còn ảnh loại nào để xem thì về lại mọi ảnh.
        if self.show == Show::Only(Mark::Reject) && self.rejected().is_empty() {
            self.show = Show::All;
        }
        self.rejudge(gone);
        self.sift();
        self.drop_hidden_picks();
        match (open, next) {
            (Some(_), Some(next)) => self.open_photo(next, cx),
            (Some(_), None) => self.close_photo(cx),
            _ => self.scroll_to_open(crate::strip::columns(self.is_wide())),
        }
    }

    /// Người dùng đã sang thư mục khác trong lúc dọn: sửa dấu của thư mục cũ ngay trên đĩa.
    fn unmark_elsewhere(&mut self, folder: PathBuf, gone: &HashSet<PathBuf>, cx: &mut Context<Self>) {
        let names: Vec<_> = gone.iter().map(|path| file_name(path)).collect();
        cx.spawn(async move |this, cx| {
            let home = folder.clone();
            let saved = work(cx, move || {
                let mut marks = marks::load(&folder)?;
                marks.retain(|name, _| !names.contains(name));
                Ok(marks::save(&folder, &marks)?)
            });
            // Lỗi đã vào log. Dấu còn sót chỉ là của file không còn nữa.
            let _ = saved.await;
            this.update(cx, |this, cx| {
                // Mở lại đúng thư mục đó khi ảnh chưa đi hết: đọc lại cho đúng.
                if this.settings.folder.as_ref() == Some(&home) {
                    this.load_folder(cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// Nút dọn, chỉ khi đang xem các ảnh đã loại.
    pub fn render_bin(&self, wide: bool, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let count = self.count(Mark::Reject);
        if self.show != Show::Only(Mark::Reject) || count == 0 {
            return None;
        }
        let en = photos(count);
        let label = say!("Bỏ {count} ảnh vào Thùng rác", "Move {en} to the Trash").to_string();
        let short = if self.binning {
            tr("Đang dọn…", "Moving…").to_string()
        } else if wide {
            label.clone()
        } else {
            say!("Dọn {count} ảnh", "Trash {count}").to_string()
        };
        let face = div().min_w_0().truncate().caption().child(short);
        let ask = cx.listener(|this, _, window, cx| this.ask_bin(window, cx));
        let tip = Some(label.clone().into());
        Some(div().px_4().pb_2().flex().flex_col().child(face_button(
            "bin-rejected",
            label,
            face,
            Look::Plain,
            !self.may_bin(),
            tip,
            ask,
        )))
    }

    pub fn render_bin_dialog(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let doomed = self.asking_bin.as_ref()?;
        let count = doomed.paths.len();
        let en = photos(count);
        let title = if doomed.rejected {
            say!("Bỏ {count} ảnh đã loại vào Thùng rác?", "Move {en} you rejected to the Trash?")
        } else {
            say!("Bỏ {count} ảnh vào Thùng rác?", "Move {en} to the Trash?")
        }
        .to_string();
        let kept = doomed.paths.iter().filter(|path| self.mark_of(path) == Some(Mark::Keep)).count();
        let kept = (kept > 0).then(|| {
            let en = photos(kept);
            let said = say!("Trong đó có {kept} ảnh đang được giữ.", "{en} of these are marked Keep.").to_string();
            div().id("bin-kept").test_support().aria_label(said.clone()).body_large().child(said)
        });
        let card = div()
            .id("bin-dialog")
            .test_support()
            .role(Role::AlertDialog)
            .aria_label(title.clone())
            .w(px(448.))
            .rounded(px(12.))
            .border_1()
            .border_color(colour(LINE))
            .bg(colour(PANEL))
            .p_6()
            .flex()
            .flex_col()
            .gap_3()
            .child(div().title().child(title))
            .children(kept)
            .child(div().body_large().child(tr(
                "File ảnh gốc sẽ rời khỏi thư mục này. Đổi ý thì lấy lại từ Thùng rác, tới khi bạn đổ Thùng rác.",
                "The original files will leave this folder. You can put them back from the Trash until you empty it.",
            )))
            .child(
                div()
                    .mt_3()
                    .flex()
                    .justify_end()
                    .gap_3()
                    .child(button(
                        "bin-cancel",
                        tr("Huỷ", "Cancel"),
                        Look::Plain,
                        false,
                        Some("Esc".into()),
                        cx.listener(|this, _, window, cx| this.answer_bin(false, window, cx)),
                    ))
                    .child(button(
                        "bin-confirm",
                        tr("Bỏ vào Thùng rác", "Move to Trash"),
                        Look::Main,
                        false,
                        None,
                        cx.listener(|this, _, window, cx| this.answer_bin(true, window, cx)),
                    )),
            );
        let close = cx.listener(|this, _: &CloseDialog, window, cx| this.answer_bin(false, window, cx));
        Some(dialog("bin-trap", &self.bin_focus, card, close))
    }
}
