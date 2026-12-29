//! Xuất ảnh đang mở hoặc cả bộ đã chọn, và theo dõi tiến độ.

use std::{path::PathBuf, time::Duration};

use gpui_kit::{AnyElement, Context, IntoElement, Role, base::TestSupportExt as _, div, prelude::*, px};
use mau_phim_core::{
    export::{Output, Size},
    lang::{Say, both, photos, tr},
    say,
};
use mau_phim_service::{Item, Job};

use crate::{
    batch::list_of,
    commands::{self, tip},
    controls::{Look, button},
    icons::{Icon, icon},
    notices::{Act, Ended, Kind, Notice},
    sliders::{choice, face_choice},
    theme::*,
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
        if self.exporting.is_some() || self.applying || self.binning || paths.is_empty() {
            return;
        }
        self.ask_path(tr("Chọn nơi lưu ảnh", "Choose where to save"), true, cx, |this, folder, cx| {
            this.export_to(paths, folder, cx)
        });
    }

    pub fn export_to(&mut self, paths: Vec<PathBuf>, folder: PathBuf, cx: &mut Context<Self>) {
        // Hai hộp thoại mở liên tiếp cũng chỉ xuất một lần. Đang dọn thì ảnh cần xuất có thể vừa đi mất.
        if self.exporting.is_some() || self.binning {
            return;
        }
        // Ảnh chưa mở trong phiên này thì phần lõi tự đọc bản chỉnh đã lưu.
        let params = |path: &PathBuf| self.edits.get(path).map(|history| history.now().clone());
        let items: Vec<_> = paths.into_iter().map(|path| Item { params: params(&path), path }).collect();
        let total = items.len();
        let service = self.service.clone();
        let job = service.export(items, self.settings.output, folder.clone());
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
        // Nói ngay trên nút, để không ai vô ý xuất ảnh nhỏ.
        let purpose = match self.settings.output.size {
            Size::Full => "",
            Size::Share => tr(" để đăng mạng", " to post"),
            Size::Send => tr(" để gửi nhanh", " to send"),
        };
        let label = match count {
            _ if self.is_exporting() => tr("Đang xuất…", "Exporting…").to_string(),
            Some(count) => {
                let en = photos(count);
                say!("Xuất {count} ảnh{purpose}", "Export {en}{purpose}").to_string()
            }
            None => say!("Xuất ảnh{purpose}", "Export{purpose}").to_string(),
        };
        button(
            "export",
            label,
            if main { Look::Main } else { Look::Plain },
            self.is_exporting() || self.applying || self.binning || count.map_or(!self.is_open(), |count| count == 0),
            Some(tip(&commands::Export)),
            cx.listener(|this, _, _, cx| this.export(cx)),
        )
        .into_any_element()
    }

    fn change_output(&mut self, output: Output, cx: &mut Context<Self>) {
        self.settings.output = output;
        self.save_settings(cx);
        cx.notify();
    }

    /// Dòng nói ảnh sẽ được xuất ra sao; bấm vào thì đổi được.
    pub fn render_output(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let open = self.output_open;
        let wide = self.is_wide();
        let now = self.settings.output;
        let sizes = [
            (
                "size-full",
                Size::Full,
                tr("Đầy đủ", "Full"),
                tr("Đủ mọi điểm ảnh, để in hoặc cất giữ.", "Every pixel, for printing or keeping."),
            ),
            (
                "size-share",
                Size::Share,
                tr("Đăng mạng", "Post"),
                tr(
                    "Cạnh dài 2048 điểm ảnh, hợp với Facebook và Instagram.",
                    "2048 pixels on the long side, good for Facebook and Instagram.",
                ),
            ),
            (
                "size-send",
                Size::Send,
                tr("Gửi nhanh", "Send"),
                tr(
                    "Cạnh dài 1280 điểm ảnh, nhẹ để gửi tin nhắn hoặc email.",
                    "1280 pixels on the long side, light enough for messages and email.",
                ),
            ),
        ];
        let (_, _, name, help) = sizes[sizes.iter().position(|size| size.1 == now.size).unwrap_or(0)];
        let flip = cx.listener(|this, _, _, cx| {
            this.output_open = !this.output_open;
            cx.notify();
        });
        let summary = if now.info {
            say!("{name}, kèm thông tin chụp", "{name}, with shooting information")
        } else {
            say!("{name}, không kèm thông tin chụp", "{name}, without shooting information")
        }
        .to_string();
        let body = open.then(|| {
            let sizes = sizes.map(|(id, size, name, _)| {
                let pick = cx.listener(move |this, _, _, cx| {
                    this.change_output(Output { size, ..this.settings.output }, cx);
                });
                // Cửa sổ hẹp thì chữ nhỏ hơn, để "Đăng mạng" nằm gọn trong nút.
                let face = div().whitespace_nowrap().when(!wide, |this| this.caption()).child(name);
                face_choice(id, name, face, size == now.size, None, pick)
            });
            let infos = [("info-keep", tr("Giữ", "Keep"), true), ("info-drop", tr("Bỏ", "Remove"), false)].map(
                |(id, name, info)| {
                    let pick = cx.listener(move |this, _, _, cx| {
                        this.change_output(Output { info, ..this.settings.output }, cx);
                    });
                    choice(id, name, info == now.info, None, pick)
                },
            );
            let about = if now.info {
                tr(
                    "Ảnh xuất ghi ngày chụp, máy và ống kính. Vị trí không bao giờ được ghi.",
                    "Exported photos carry the date, camera and lens. The location is never included.",
                )
            } else {
                tr(
                    "Ảnh xuất không ghi ngày chụp, máy hay ống kính. Ảnh gốc giữ nguyên.",
                    "Exported photos carry no date, camera or lens. The original is unchanged.",
                )
            };
            let quiet = |text: &'static str| div().caption().text_color(colour(QUIET)).child(text);
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(div().flex().gap_2().children(sizes))
                .child(quiet(help))
                .child(div().mt_2().child(tr("Thông tin chụp", "Shooting information")))
                .child(div().flex().gap_2().children(infos))
                .child(quiet(about))
        });
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .id("output")
                    .test_support()
                    .key_context("Button")
                    .role(Role::Button)
                    .aria_label(tr("Cách xuất", "Export settings"))
                    .aria_description(summary.clone())
                    .aria_expanded(open)
                    .focusable()
                    .tab_index(0)
                    .min_h(px(24.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .rounded(px(4.))
                    .caption()
                    .text_color(colour(QUIET))
                    .hover(|s| s.text_color(colour(INK)))
                    .focus_visible(|s| ring(s, PANEL))
                    .child(div().min_w_0().truncate().child(summary))
                    .child(icon(if open { Icon::Down } else { Icon::Up }, 16., QUIET))
                    .on_click(flip),
            )
            .children(body)
    }
}
