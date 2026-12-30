//! Tìm ảnh nét nhất trong các loạt ảnh giống nhau. Chỉ gợi ý: không tự đánh dấu ảnh nào.

use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

use gpui_kit::{AnyElement, Context, IntoElement, base::TestSupportExt as _, div, prelude::*, px};
use mau_phim_core::{
    best::{Verdict, judge},
    lang::{Say, both, photos, tr},
    say,
};
use mau_phim_service::{Seen, Survey};

use crate::{
    controls::{Look, face_button, link},
    marks_bar::Show,
    notices::Kind,
    sliders::face_choice,
    theme::*,
    workspace::{Workspace, stem, work_apart},
};

/// Kết quả xem thư mục đang mở; mất khi đóng thư mục.
#[derive(Default)]
pub struct Best {
    running: Option<Arc<Survey>>,
    seen: Seen,
    verdicts: HashMap<PathBuf, Verdict>,
}

impl Best {
    fn judge(&mut self) {
        self.verdicts = judge(&self.seen);
    }
}

pub fn verdict_name(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Best => tr("Nét nhất", "Sharpest"),
        Verdict::Similar => tr("Tương tự", "Similar"),
        Verdict::Softer => tr("Kém nét", "Softer"),
        Verdict::Blurry => tr("Có thể mờ", "May be blurry"),
    }
}

impl Workspace {
    pub fn verdict_of(&self, path: &Path) -> Option<Verdict> {
        self.best.verdicts.get(path).copied()
    }

    /// Ảnh tương tự, kém nét hoặc mờ: xem lại rồi loại. Ảnh chưa có nhãn thì nên xem.
    pub fn is_rest(&self, path: &Path) -> bool {
        self.verdict_of(path).is_some_and(|verdict| verdict != Verdict::Best)
    }

    pub fn find_best(&mut self, cx: &mut Context<Self>) {
        if self.best.running.is_some() {
            return;
        }
        let paths: Vec<_> = self.all_photos.iter().flatten().map(|photo| photo.path.clone()).collect();
        let survey = Arc::new(Survey::default());
        self.best = Best { running: Some(survey.clone()), ..Best::default() };
        self.notices.dismiss("best");
        cx.notify();

        let (service, round) = (self.service.clone(), self.folder_round);
        let shared = survey.clone();
        cx.spawn(async move |this, cx| {
            let seen = work_apart(move || Ok(service.survey(paths, &shared))).await;
            this.update(cx, |this, cx| {
                // Đã sang thư mục khác, hoặc đã bấm thôi.
                if this.folder_round != round || !this.is_running(&survey) {
                    return;
                }
                this.best.running = None;
                match seen {
                    Ok(Some(seen)) => this.take_seen(seen, cx),
                    Ok(None) => {}
                    Err(error) => this.say("best", Kind::Error, error.message, cx),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        self.follow_best(cx);
    }

    fn is_running(&self, survey: &Arc<Survey>) -> bool {
        self.best.running.as_ref().is_some_and(|running| Arc::ptr_eq(running, survey))
    }

    /// Vẽ lại tiến độ cho tới khi xong.
    fn follow_best(&self, cx: &mut Context<Self>) {
        let Some(survey) = self.best.running.clone() else { return };
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_millis(200)).await;
                let more = this.update(cx, |this, cx| {
                    let more = this.is_running(&survey);
                    if more {
                        cx.notify();
                    }
                    more
                });
                if !more.unwrap_or(false) {
                    return;
                }
            }
        })
        .detach();
    }

    /// Dừng việc đang chạy và quên mọi nhãn.
    pub fn forget_best(&mut self) {
        if let Some(survey) = std::mem::take(&mut self.best).running {
            survey.stop();
        }
    }

    fn take_seen(&mut self, seen: Seen, cx: &mut Context<Self>) {
        // Ảnh có thể đã bị dọn trong lúc xem.
        let here: HashSet<_> = self.all_photos.iter().flatten().map(|photo| &photo.path).collect();
        self.best.seen = seen.into_iter().filter(|(path, _)| here.contains(path)).collect();
        self.best.judge();
        let broken = self.best.seen.iter().filter(|(_, look)| look.is_none()).count();
        let of = |wanted| self.best.verdicts.values().filter(|verdict| **verdict == wanted).count();
        let (blurry, rest) = (of(Verdict::Blurry), of(Verdict::Similar) + of(Verdict::Softer));
        let found: Say = if self.best.verdicts.is_empty() {
            both("Không thấy ảnh nào giống nhau hay bị mờ.", "No similar or blurry photos found.").into()
        } else {
            let en = photos(rest);
            say!(
                "Xem xong: {rest} ảnh giống một ảnh nét hơn hoặc bằng, {blurry} ảnh có thể mờ.",
                "Done: {en} similar to one at least as sharp, {blurry} may be blurry."
            )
        };
        let en = photos(broken);
        let unread = (broken > 0).then(|| say!("Không đọc được {broken} ảnh.", "{en} could not be read."));
        self.say("best", Kind::Done, Say::join(std::iter::once(found).chain(unread)), cx);
    }

    /// Ảnh vừa rời thư mục: tính lại nhãn của các ảnh còn lại.
    pub fn rejudge(&mut self, gone: &HashSet<PathBuf>) {
        self.best.seen.retain(|(path, _)| !gone.contains(path));
        self.best.judge();
        if self.best.verdicts.is_empty() && matches!(self.show, Show::Worth | Show::Rest) {
            self.show = Show::All;
        }
    }

    /// Nút tìm, tiến độ, hoặc hai bộ lọc khi đã có nhãn.
    pub fn render_best(&self, wide: bool, cx: &mut Context<Self>) -> Option<AnyElement> {
        let total = self.all_photos.as_ref().map_or(0, Vec::len);
        let frame = || div().px_4().pb_2().flex();
        if let Some(survey) = &self.best.running {
            let done = survey.done();
            let text = if wide {
                say!("Đã xem {done} / {total} ảnh", "Checked {done} / {total}").to_string()
            } else {
                format!("{done} / {total}")
            };
            let stop = cx.listener(|this, _, _, cx| {
                this.forget_best();
                cx.notify();
            });
            let shown = frame()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    div()
                        .id("best-progress")
                        .test_support()
                        .aria_label(text.clone())
                        .min_w_0()
                        .truncate()
                        .caption()
                        .steady_digits()
                        .text_color(colour(QUIET))
                        .child(text),
                )
                .child(link("best-stop", tr("Thôi", "Stop"), stop));
            return Some(shown.into_any_element());
        }
        if self.best.verdicts.is_empty() {
            if total < 2 {
                return None;
            }
            let label = tr("Tìm ảnh nét nhất", "Find the sharpest");
            let short = if wide { label } else { tr("Tìm ảnh nét", "Find sharp") };
            let tip = tr(
                "So các ảnh chụp giống nhau và tìm ảnh mờ, ngay trên máy. App chỉ gợi ý.",
                "Compares similar photos and looks for blur, on your Mac. Only suggestions.",
            );
            let find = cx.listener(|this, _, _, cx| this.find_best(cx));
            let face = div().min_w_0().truncate().caption().child(short);
            let find = face_button("best-find", label, face, Look::Plain, false, Some(tip.into()), find);
            return Some(frame().flex_col().child(find).into_any_element());
        }
        let rest = self.all_photos.iter().flatten().filter(|photo| self.is_rest(&photo.path)).count();
        let choices = [
            ("show-worth", tr("Nên xem", "Worth it"), "✓", Show::Worth, total - rest),
            ("show-rest", tr("Xem lại", "Recheck"), "?", Show::Rest, rest),
        ];
        // Dải hẹp chỉ đủ chỗ cho dấu và số; tên có trong lời nhắc.
        let row = choices.map(|(id, name, sign, show, count)| {
            let label = format!("{name}: {count}");
            let tip = match show {
                Show::Worth => tr(
                    "Ảnh nét nhất của mỗi loạt, và các ảnh đứng riêng",
                    "The sharpest of each series, and photos on their own",
                ),
                _ => tr("Ảnh tương tự, kém nét hoặc có thể mờ", "Similar, softer or possibly blurry photos"),
            };
            let face = div().caption().whitespace_nowrap().child(format!("{} {count}", if wide { name } else { sign }));
            let pick = cx.listener(move |this, _, _, cx| this.show_only(show, cx));
            div().h(px(32.)).flex_1().min_w_0().flex().child(face_choice(
                id,
                label,
                face,
                self.show == show,
                Some(format!("{name}: {tip}").into()),
                pick,
            ))
        });
        Some(frame().gap_1().children(row).into_any_element())
    }

    /// Nhãn ở góc ảnh thu nhỏ.
    pub fn render_verdict(&self, path: &Path) -> Option<impl IntoElement + use<>> {
        let verdict = self.verdict_of(path)?;
        let name = verdict_name(verdict);
        let best = verdict == Verdict::Best;
        Some(
            div()
                .id(gpui_kit::SharedString::from(format!("verdict-{}", stem(path))))
                .test_support()
                .aria_label(name)
                .absolute()
                .bottom_1()
                .right_1()
                .px_1()
                .rounded(px(4.))
                .bg(colour(FILM))
                .caption()
                .whitespace_nowrap()
                .text_color(colour(if best { WAX } else { INK }))
                .child(name),
        )
    }
}

#[cfg(test)]
impl Workspace {
    pub fn is_finding(&self) -> bool {
        self.best.running.is_some()
    }

    pub fn has_verdicts(&self) -> bool {
        !self.best.verdicts.is_empty()
    }
}
