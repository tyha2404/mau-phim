//! Xuất ảnh đang mở hoặc cả bộ đã chọn, và theo dõi tiến độ.

use std::{path::PathBuf, time::Duration};

use gpui_kit::{AnyElement, Context, FontWeight, IntoElement as _, div, prelude::*};
use mau_phim_service::{Item, Job};

use crate::{
    batch::list_of,
    commands::{self, tip},
    controls::{Look, button},
    notices::Kind,
    workspace::{Workspace, file_name},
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

    fn export_to(&mut self, paths: Vec<PathBuf>, folder: PathBuf, cx: &mut Context<Self>) {
        // Hai hộp thoại mở liên tiếp cũng chỉ xuất một lần.
        if self.exporting.is_some() {
            return;
        }
        // Ảnh chưa mở trong phiên này thì phần lõi tự đọc bản chỉnh đã lưu.
        let params = |path: &PathBuf| self.edits.get(path).map(|history| history.now().clone());
        let items: Vec<_> = paths.into_iter().map(|path| Item { params: params(&path), path }).collect();
        let total = items.len();
        let service = self.service.clone();
        let job = service.export(items, folder);
        self.exporting = Some(Exporting { job, done: 0, total, stopping: false });
        self.notices.dismiss("export");
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = loop {
                match service.export_status(job) {
                    Ok(status) if !status.finished => {
                        let shown = this.update(cx, |this, cx| {
                            if let Some(exporting) = &mut this.exporting {
                                exporting.done = status.done;
                                cx.notify();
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
                    Ok(job) => this.tell_export(job, total, cx),
                    Err(error) => this.say("export", Kind::Error, error.message, cx),
                }
            })
            .ok();
        })
        .detach();
    }

    fn tell_export(&mut self, job: Job, total: usize, cx: &mut Context<Self>) {
        let failed: Vec<_> = job.errors.into_iter().map(|failed| (failed.path, failed.error.message)).collect();
        let made = match job.files.as_slice() {
            [file] if total == 1 => Some(format!("Đã xuất {}", file_name(file))),
            files if job.stopped => Some(format!("Đã dừng, xuất được {} ảnh.", files.len())),
            [] => None,
            files => Some(format!("Đã xuất {} ảnh.", files.len())),
        };
        let kind = if failed.is_empty() { Kind::Done } else { Kind::Error };
        let text: Vec<_> = made.into_iter().chain(list_of("Không xuất được", &failed)).collect();
        self.say("export", kind, text.join(" "), cx);
    }

    fn stop_export(&mut self, cx: &mut Context<Self>) {
        let Some(exporting) = &mut self.exporting else { return };
        exporting.stopping = true;
        if let Err(error) = self.service.export_cancel(exporting.job) {
            self.say("export", Kind::Error, error.message, cx);
        }
        cx.notify();
    }

    /// Nút xuất; khi đang xuất thì là tiến độ và nút dừng.
    pub fn render_export(&self, main: bool, cx: &mut Context<Self>) -> AnyElement {
        let Some(Exporting { done, total, stopping, .. }) = &self.exporting else {
            let count = self.picked.as_ref().map(|picked| picked.len());
            return button(
                "export",
                count.map_or("Xuất ảnh".to_string(), |count| format!("Xuất {count} ảnh")),
                if main { Look::Main } else { Look::Plain },
                self.applying || count.map_or(!self.is_open(), |count| count == 0),
                Some(tip(&commands::Export)),
                cx.listener(|this, _, _, cx| this.export(cx)),
            )
            .into_any_element();
        };
        let text = if *stopping {
            "Đang dừng, chờ xong ảnh này…".to_string()
        } else {
            format!("Đang xuất {}/{total}", (done + 1).min(*total))
        };
        let stop = cx.listener(|this, _, _, cx| this.stop_export(cx));
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(div().font_weight(FontWeight::SEMIBOLD).child(text))
            .child(button("stop-export", "Dừng", Look::Plain, *stopping, None, stop))
            .into_any_element()
    }
}
