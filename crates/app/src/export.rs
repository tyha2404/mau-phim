//! Xuất ảnh đang mở hoặc cả bộ đã chọn, và theo dõi tiến độ.

use std::{path::PathBuf, time::Duration};

use gpui_kit::{AnyElement, Context, IntoElement as _};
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
        let paths = match &self.picked {
            Some(_) => self.picked_paths(),
            None => self.current.iter().filter(|_| self.is_open()).cloned().collect(),
        };
        if self.exporting.is_some() || self.applying || paths.is_empty() {
            return;
        }
        self.ask_path("Chọn nơi lưu ảnh", true, cx, |this, folder, cx| this.export_to(paths, folder, cx));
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
            "Đang dừng, chờ xong ảnh này…".to_string()
        } else {
            format!("Đang xuất {}/{total}", (done + 1).min(total))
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
        let made = match job.files.as_slice() {
            [file] if total == 1 => Some(format!("Đã xuất {}", short_file(file))),
            files if job.stopped => Some(format!("Đã dừng, xuất được {} ảnh.", files.len())),
            [] => None,
            files => Some(format!("Đã xuất {} ảnh.", files.len())),
        };
        let kind = if failed.is_empty() { Kind::Done } else { Kind::Error };
        let text: Vec<_> = made.into_iter().chain(list_of("Không xuất được", &failed)).collect();
        let mut notice = Notice::new("export", kind, text.join(" "));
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
            _ if self.is_exporting() => "Đang xuất…".to_string(),
            Some(count) => format!("Xuất {count} ảnh"),
            None => "Xuất ảnh".into(),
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
