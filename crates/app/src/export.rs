//! Xuất ảnh đang mở hoặc cả bộ đã chọn, và theo dõi tiến độ.

use std::{path::PathBuf, time::Duration};

use gpui_kit::{AnyElement, Context, IntoElement as _};
use mau_phim_core::{
    lang::{Say, both, photos, tr},
    say,
};
use mau_phim_service::{Item, Job};

use crate::{
    batch::list_of,
    commands::{self, tip},
    controls::{Look, button},
    notices::{Act, Ended, Kind, Notice},
    workspace::{Workspace, short_file},
};

pub struct Exporting {
    job: u64,
    done: usize,
    total: usize,
    stopping: bool,
}

impl Workspace {
    pub fn is_exporting(&self) -> bool {
        self.exporting.is_some()
    }

    pub fn export(&mut self, cx: &mut Context<Self>) {
        self.finish_crop(cx);
        let paths = match &self.picked {
            Some(_) => self.picked_paths(),
            None => self.current.iter().filter(|_| self.is_open()).cloned().collect(),
        };
        if self.exporting.is_some() || self.applying || paths.is_empty() {
            return;
        }
        self.ask_path(tr("Chọn nơi lưu ảnh", "Choose where to save"), true, cx, |this, folder, cx| {
            this.export_to(paths, folder, cx)
        });
    }

    pub fn export_to(&mut self, paths: Vec<PathBuf>, folder: PathBuf, cx: &mut Context<Self>) {
        // Hai hộp thoại mở liên tiếp cũng chỉ xuất một lần.
        if self.exporting.is_some() {
            return;
        }
        // Ảnh chưa mở trong phiên này thì phần lõi tự đọc bản chỉnh đã lưu.
        let params = |path: &PathBuf| self.edits.get(path).map(|history| history.now().clone());
        let items: Vec<_> = paths.into_iter().map(|path| Item { params: params(&path), path }).collect();
        let total = items.len();
        let service = self.service.clone();
        let job = service.export(items, folder.clone());
        self.exporting = Some(Exporting { job, done: 0, total, stopping: false });
        self.show_progress(cx);
        cx.spawn(async move |this, cx| {
            let result = loop {
                match service.export_status(job) {
                    Ok(status) if !status.finished => {
                        let shown = this.update(cx, |this, cx| {
                            if let Some(exporting) = &mut this.exporting {
                                exporting.done = status.done;
                                this.show_progress(cx);
                            }
                        });
                        if shown.is_err() {
                            return;
                        }
                        cx.background_executor().timer(Duration::from_millis(100)).await;
                    }
                    done => break done,
                }
            };
            this.update(cx, |this, cx| {
                this.exporting = None;
                match result {
                    Ok(job) => this.tell_export(job, total, folder, cx),
                    Err(error) => this.say("export", Kind::Error, error.message, cx),
                }
            })
            .ok();
        })
        .detach();
    }

    fn show_progress(&mut self, cx: &mut Context<Self>) {
        let Some(Exporting { done, total, stopping, .. }) = self.exporting else { return };
        let text = if stopping {
            both("Đang dừng, chờ xong ảnh này…", "Stopping after this photo…").into()
        } else {
            let now = (done + 1).min(total);
            say!("Đang xuất {now}/{total}", "Exporting {now} of {total}")
        };
        let mut notice = Notice::new("export", Kind::Running, text);
        notice.progress = Some(done as f32 / total as f32);
        if !stopping {
            notice = notice.act(Act::StopExport);
        }
        self.tell(notice, cx);
    }

    fn tell_export(&mut self, job: Job, total: usize, folder: PathBuf, cx: &mut Context<Self>) {
        // Chỗ cũ không ghi được thì xuất lại vào đó cũng vô ích.
        let blocked = job.errors.iter().any(|failed| ["read_only", "disk_full"].contains(&failed.error.kind));
        let failed: Vec<_> = job.errors.into_iter().map(|failed| (failed.path, failed.error.message)).collect();
        let count = job.files.len();
        let en = photos(count);
        let made = match job.files.as_slice() {
            [file] if total == 1 => {
                let name = short_file(file);
                Some(say!("Đã xuất {name}", "Exported {name}"))
            }
            _ if job.stopped => Some(say!("Đã dừng, xuất được {count} ảnh.", "Stopped. Exported {en}.")),
            [] => None,
            _ => Some(say!("Đã xuất {count} ảnh.", "Exported {en}.")),
        };
        let kind = if failed.is_empty() { Kind::Done } else { Kind::Error };
        let text = made.into_iter().chain(list_of(both("Không xuất được", "Could not export"), &failed));
        let mut notice = Notice::new("export", kind, Say::join(text));
        if !failed.is_empty() {
            let paths = failed.iter().map(|(path, _)| path.clone()).collect();
            notice = notice.act(Act::RetryExport { paths, folder: (!blocked).then_some(folder) });
        }
        if let Some(file) = job.files.last() {
            notice = notice.act(Act::Reveal(file.clone()));
        }
        self.tell(notice, cx);
        self.tell_outside(Ended::Export { made: job.files.len(), failed: failed.len() }, cx);
    }

    pub fn stop_export(&mut self, cx: &mut Context<Self>) {
        let Some(exporting) = &mut self.exporting else { return };
        exporting.stopping = true;
        match self.service.export_cancel(exporting.job) {
            Ok(()) => self.show_progress(cx),
            Err(error) => self.say("export", Kind::Error, error.message, cx),
        }
    }

    pub fn render_export(&self, main: bool, cx: &mut Context<Self>) -> AnyElement {
        let count = self.picked.as_ref().map(|picked| picked.len());
        let label = match count {
            _ if self.is_exporting() => tr("Đang xuất…", "Exporting…").to_string(),
            Some(count) => {
                let en = photos(count);
                say!("Xuất {count} ảnh", "Export {en}").to_string()
            }
            None => tr("Xuất ảnh", "Export").into(),
        };
        button(
            "export",
            label,
            if main { Look::Main } else { Look::Plain },
            self.is_exporting() || self.applying || count.map_or(!self.is_open(), |count| count == 0),
            Some(tip(&commands::Export)),
            cx.listener(|this, _, _, cx| this.export(cx)),
        )
        .into_any_element()
    }
}
