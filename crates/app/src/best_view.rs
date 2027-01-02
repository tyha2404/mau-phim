//! Tìm ảnh nét nhất trong các loạt ảnh giống nhau. Chỉ gợi ý: không tự đánh dấu ảnh nào.

use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    sync::Arc,
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

use gpui_kit::{
    AnyElement, Context, FontWeight, IntoElement, Role, Window, base::TestSupportExt as _, div, prelude::*, px,
};
use mau_phim_core::{
    best::{Opinions, Verdict, asks, judge_with, series},
    lang::{self, Say, both, photos, tr},
    marks::Mark,
    say,
};
use mau_phim_service::{Failure, Seen, Survey};

use crate::{
    ai_panel::command_for,
    commands::CloseDialog,
    controls::{Look, button, face_button, link},
    icons::{Icon, icon},
    marks_bar::Show,
    notices::{Act, Kind, Notice},
    shortcuts::dialog,
    sliders::face_choice,
    theme::*,
    workspace::{Workspace, stem, work_apart},
};

/// Kết quả xem thư mục đang mở; mất khi đóng thư mục.
#[derive(Default)]
pub struct Best {
    running: Option<Arc<Survey>>,
    seen: Seen,
    /// Những gì AI đã nói về từng ảnh.
    opinions: Opinions,
    verdicts: HashMap<PathBuf, Verdict>,
    /// Các lần hỏi AI còn lại; tính cùng lúc với nhãn vì gom loạt không đủ nhanh để làm mỗi khung hình.
    pending: Vec<Vec<Vec<PathBuf>>>,
    consenting: bool,
    /// Ảnh có ý kiến cũ cần hỏi lại; ý kiến cũ vẫn dùng cho tới khi có câu mới.
    stale: HashSet<PathBuf>,
    asking: Option<Asking>,
}

/// Một đợt hỏi AI đang chạy.
struct Asking {
    stop: Arc<AtomicBool>,
    done: usize,
    total: usize,
}

impl Best {
    fn judge(&mut self) {
        self.verdicts = judge_with(&self.seen, &self.opinions);
        let mut answered = self.opinions.clone();
        answered.retain(|path, _| !self.stale.contains(path));
        self.pending = asks(&self.seen, &answered);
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

    /// Một nút cho cả hai: đo trên máy, rồi hỏi AI về các loạt còn thiếu ý kiến.
    pub fn find_best(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.look_through(false, window, cx);
    }

    /// `again`: đo lại mọi ảnh và hỏi lại AI mọi loạt.
    fn look_through(&mut self, again: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.best.running.is_some() {
            return;
        }
        let paths: Vec<_> = self.all_photos.iter().flatten().map(|photo| photo.path.clone()).collect();
        let survey = Arc::new(if again { Survey::again() } else { Survey::default() });
        // Tìm lại thì giữ nhãn cũ trên màn hình cho tới khi có kết quả mới.
        if !again {
            self.best = Best { stale: std::mem::take(&mut self.best.stale), ..Best::default() };
        }
        self.best.running = Some(survey.clone());
        self.notices.dismiss("best");
        self.notices.dismiss("ai-sharp");
        cx.notify();

        let (service, round) = (self.service.clone(), self.folder_round);
        let shared = survey.clone();
        cx.spawn_in(window, async move |this, cx| {
            let seen = work_apart(move || {
                let seen = service.survey(paths.clone(), &shared);
                Ok(seen.map(|seen| (seen, service.opinions(&paths))))
            })
            .await;
            this.update_in(cx, |this, window, cx| {
                // Đã sang thư mục khác, hoặc đã bấm thôi.
                if this.folder_round != round || !this.is_running(&survey) {
                    return;
                }
                this.best.running = None;
                match seen {
                    Ok(Some((seen, opinions))) => {
                        if again {
                            this.best.stale = opinions.keys().cloned().collect();
                        }
                        this.best.opinions = opinions;
                        this.take_seen(seen, cx);
                        this.offer_sharpness(window, cx);
                    }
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

    /// Ảnh kém nét hoặc mờ mà chưa có dấu nào: ảnh đã giữ thì người dùng đã quyết rồi.
    fn softer(&self) -> Vec<PathBuf> {
        let all = self.all_photos.iter().flatten().map(|photo| &photo.path);
        let worse = |path: &&PathBuf| matches!(self.verdict_of(path), Some(Verdict::Softer | Verdict::Blurry));
        all.filter(worse).filter(|path| self.mark_of(path).is_none()).cloned().collect()
    }

    pub fn reject_softer(&mut self, cx: &mut Context<Self>) {
        self.mark_group(self.softer(), Some(Mark::Reject), cx);
    }

    /// Nói ra khi việc loại vừa rồi không chừa lại tấm nào của một loạt.
    pub fn emptied_series(&self, just_marked: &[PathBuf]) -> Option<Say> {
        let lost = |files: &Vec<PathBuf>| {
            files.iter().all(|file| self.mark_of(file) == Some(Mark::Reject))
                && files.iter().any(|file| just_marked.contains(file))
        };
        let count = series(&self.best.seen).iter().filter(|files| lost(files)).count();
        let en = if count == 1 { "1 series has".to_string() } else { format!("{count} series have") };
        (count > 0).then(|| say!("{count} loạt không còn tấm nào.", "{en} no photos left."))
    }

    fn render_reject_softer(&self, wide: bool, cx: &mut Context<Self>) -> Option<AnyElement> {
        let count = self.softer().len();
        if count == 0 {
            return None;
        }
        let en = photos(count);
        let label = say!("Loại {count} ảnh kém nét và mờ", "Reject {en} that are soft or blurry").to_string();
        // Dải hẹp chỉ đủ chỗ cho câu ngắn; câu đầy đủ nằm trong lời nhắc.
        let press = cx.listener(|this, _, window, cx| {
            this.reject_softer(cx);
            this.focus_photo(window, cx);
        });
        let tip = Some(label.clone().into());
        let busy = self.binning || self.applying || self.is_exporting();
        let (face, look) = if wide {
            (div().min_w_0().truncate().caption().child(label.clone()).into_any_element(), Look::Plain)
        } else {
            // Chữ, không phải dấu chéo: dấu chéo ngay trên là bộ lọc ảnh đã loại.
            let word = div().whitespace_nowrap().caption().child(tr("Loại", "Cull"));
            (word.into_any_element(), Look::Icon)
        };
        Some(face_button("reject-softer", label, face, look, busy, tip, press).into_any_element())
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

    /// Những gì đã xem từ lần trước: có nhãn ngay mà không phải bấm.
    pub fn remember(&mut self, seen: Seen, opinions: Opinions) {
        self.best.seen = seen;
        self.best.opinions = opinions;
        self.best.judge();
    }

    /// Số ảnh chưa xem, khi đã xem được một phần thư mục.
    fn unseen(&self) -> usize {
        if self.best.seen.is_empty() {
            return 0;
        }
        let seen: HashSet<_> = self.best.seen.iter().map(|(path, _)| path).collect();
        self.all_photos.iter().flatten().filter(|photo| !seen.contains(&photo.path)).count()
    }

    fn render_find(&self, wide: bool, cx: &mut Context<Self>) -> AnyElement {
        let unseen = self.unseen();
        let (id, label, short) = if unseen > 0 {
            let en = photos(unseen);
            let label = say!("Xem tiếp {unseen} ảnh", "Check {en} more").to_string();
            ("best-more", label.clone(), label)
        } else {
            let label = tr("Tìm ảnh nét nhất", "Find the sharpest").to_string();
            let short = if wide { label.clone() } else { tr("Tìm ảnh nét", "Find sharp").to_string() };
            ("best-find", label, short)
        };
        let tip = tr(
            "So các ảnh chụp giống nhau và tìm ảnh mờ trên máy, rồi hỏi thêm Claude về từng loạt. Chỉ gợi ý.",
            "Compares similar photos and looks for blur on your Mac, then asks Claude about each series. Only \
             suggestions.",
        );
        let find = cx.listener(|this, _, window, cx| this.find_best(window, cx));
        let face = div().min_w_0().truncate().caption().child(short);
        face_button(id, label, face, Look::Plain, false, Some(tip.into()), find).into_any_element()
    }

    /// Dừng việc đang chạy và quên mọi nhãn.
    pub fn forget_best(&mut self) {
        let best = std::mem::take(&mut self.best);
        if let Some(survey) = best.running {
            survey.stop();
        }
        if let Some(asking) = best.asking {
            asking.stop.store(true, Ordering::Relaxed);
        }
        self.notices.dismiss("ai-sharp");
    }

    pub fn is_consenting_sharpness(&self) -> bool {
        self.best.consenting
    }

    /// Hỏi AI tiếp ngay sau khi đo xong. Lần đầu thì hỏi đồng ý, trừ khi đang có hộp thoại khác.
    fn offer_sharpness(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.settings.ai_sharp_consent {
            return self.start_asking(cx);
        }
        if self.best.pending.is_empty() || self.ai.is_consenting() || self.listing || self.asking_bin.is_some() {
            return;
        }
        self.best.consenting = true;
        window.focus(self.ai.dialog_focus(), cx);
        cx.notify();
    }

    fn answer_sharpness(&mut self, agreed: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !self.best.consenting {
            return;
        }
        self.best.consenting = false;
        self.focus_photo(window, cx);
        if agreed {
            self.settings.ai_sharp_consent = true;
            self.save_settings(cx);
            self.start_asking(cx);
        }
        cx.notify();
    }

    /// Hỏi lần lượt từng loạt còn thiếu; dừng ở lỗi đầu tiên.
    pub fn start_asking(&mut self, cx: &mut Context<Self>) {
        if self.best.asking.is_some() || self.best.pending.is_empty() {
            return;
        }
        let pending = self.best.pending.clone();
        let stop = Arc::new(AtomicBool::new(false));
        self.best.asking = Some(Asking { stop: stop.clone(), done: 0, total: pending.len() });
        self.notices.dismiss("best");
        self.tell_progress(cx);

        let (service, lang) = (self.service.clone(), lang::now());
        cx.spawn(async move |this, cx| {
            for shots in pending {
                if stop.load(Ordering::Relaxed) {
                    break;
                }
                let service = service.clone();
                let answer = work_apart(move || service.ask_sharpness(&shots, true, lang)).await;
                let more = this.update(cx, |this, cx| this.take_answer(&stop, answer, cx));
                if !more.unwrap_or(false) {
                    return;
                }
            }
            this.update(cx, |this, cx| {
                if this.asking_is(&stop) {
                    this.best.asking = None;
                    this.notices.dismiss("ai-sharp");
                    this.summarise(cx);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// Việc chạy lâu: thông báo nổi có thanh tiến độ và "Dừng", như khi xuất ảnh.
    fn tell_progress(&mut self, cx: &mut Context<Self>) {
        let Some(asking) = &self.best.asking else { return };
        let (next, total) = (asking.done + 1, asking.total);
        let stopping = asking.stop.load(Ordering::Relaxed);
        let text: Say = if stopping {
            both("Đang dừng…", "Stopping…").into()
        } else {
            say!("AI đang xem từng loạt: {next} / {total}", "AI is checking each series: {next} / {total}")
        };
        let mut notice = Notice::new("ai-sharp", Kind::Running, text);
        notice.progress = Some(asking.done as f32 / total as f32);
        if !stopping {
            notice = notice.act(Act::StopSharpness);
        }
        self.tell(notice, cx);
    }

    pub fn stop_asking(&mut self, cx: &mut Context<Self>) {
        if let Some(asking) = &self.best.asking {
            asking.stop.store(true, Ordering::Relaxed);
            self.tell_progress(cx);
        }
    }

    fn asking_is(&self, stop: &Arc<AtomicBool>) -> bool {
        self.best.asking.as_ref().is_some_and(|asking| Arc::ptr_eq(&asking.stop, stop))
    }

    /// `false` khi không hỏi tiếp nữa.
    fn take_answer(
        &mut self,
        stop: &Arc<AtomicBool>,
        answer: Result<Opinions, Failure>,
        cx: &mut Context<Self>,
    ) -> bool {
        // Đã sang thư mục khác.
        if !self.asking_is(stop) {
            return false;
        }
        cx.notify();
        match answer {
            Ok(said) => {
                self.best.stale.retain(|path| !said.contains_key(path));
                self.best.opinions.extend(said);
                self.best.judge();
                if let Some(asking) = &mut self.best.asking {
                    asking.done += 1;
                }
                // Loạt cuối thì thông báo tóm tắt sẽ thay ngay.
                if self.best.asking.as_ref().is_some_and(|asking| asking.done < asking.total) {
                    self.tell_progress(cx);
                }
                true
            }
            Err(error) => {
                self.best.asking = None;
                let command = command_for(error.kind);
                let mut notice = Notice::new("ai-sharp", Kind::Error, error.message).act(Act::RetrySharpness);
                notice.command = command;
                self.tell(notice, cx);
                false
            }
        }
    }

    /// Lý do của AI về ảnh đang mở, thành nhãn nổi trên chính ảnh đó.
    pub fn render_ai_reason(&self) -> Option<impl IntoElement + use<>> {
        let path = self.current.as_ref().filter(|_| self.best.running.is_none())?;
        let why = &self.best.opinions.get(path)?.why;
        let verdict = self.verdict_of(path).map(|verdict| format!("{} · ", verdict_name(verdict)));
        let text = format!("{}AI: {why}", verdict.unwrap_or_default());
        let face = div()
            .id("ai-reason")
            .test_support()
            .aria_label(text.clone())
            .min_w_0()
            .line_clamp(2)
            .rounded(px(4.))
            .bg(colour(FILM))
            .px_3()
            .py_1()
            .caption()
            .font_weight(FontWeight::SEMIBOLD)
            .child(text);
        Some(div().absolute().top_6().left_0().right_0().px_4().flex().justify_center().child(face))
    }

    /// Cạnh tên thư mục: tìm lại cả thư mục, hoặc hỏi nốt những loạt AI chưa xem.
    pub fn render_search_again(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let busy = self.best.running.is_some() || self.best.asking.is_some();
        if busy || self.best.verdicts.is_empty() || self.unseen() > 0 {
            return None;
        }
        let again = self.best.pending.is_empty();
        let (id, label) = if again {
            ("best-again", tr("Tìm ảnh nét lại", "Search again"))
        } else {
            ("best-find", tr("Hỏi AI phần còn lại", "Ask AI about the rest"))
        };
        let press = cx.listener(move |this, _, window, cx| {
            this.focus_photo(window, cx);
            this.look_through(again, window, cx);
        });
        let face = icon(Icon::Focus, 18., INK);
        Some(face_button(id, label, face, Look::Icon, false, Some(label.into()), press).into_any_element())
    }

    /// Hỏi trước lần gửi đầu tiên: phần cắt ở độ phân giải thật có thể thấy rõ mặt người.
    pub fn render_sharp_consent(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.best.consenting {
            return None;
        }
        let series = self.best.pending.len();
        let count: usize = self.best.pending.iter().map(Vec::len).sum();
        let en = photos(count);
        let what = say!(
            "Phần cắt quanh chỗ lấy nét, ở độ phân giải thật, của {count} ảnh trong {series} lượt hỏi sẽ được gửi tới \
             Claude của Anthropic, qua tài khoản Claude trên máy này.",
            "Full-resolution cut-outs around the focus point of {en}, in {series} requests, will be sent to Claude by \
             Anthropic through the Claude account on this Mac."
        )
        .to_string();
        let note = tr(
            "Phần cắt có thể thấy rõ khuôn mặt. Ngày chụp, máy ảnh và vị trí không được gửi. App chỉ gửi khi bạn bấm \
             Tìm ảnh nét nhất, và chỉ hỏi đồng ý một lần này.",
            "Faces may be clearly visible. The date, camera and location are not sent. The app only sends when you press Find the sharpest, \
             and only asks for your agreement this once.",
        );
        let title = tr("Gửi ảnh cho AI chấm nét?", "Send photos to AI to check sharpness?");
        let decline = cx.listener(|this, _, window, cx| this.answer_sharpness(false, window, cx));
        let agree = cx.listener(|this, _, window, cx| this.answer_sharpness(true, window, cx));
        let buttons = div()
            .mt_3()
            .flex()
            .justify_end()
            .gap_3()
            .child(button("sharp-decline", tr("Không gửi", "Do not send"), Look::Plain, false, None, decline))
            .child(button("sharp-agree", tr("Đồng ý và hỏi", "Agree and ask"), Look::Main, false, None, agree));
        let card = div()
            .id("sharp-consent")
            .test_support()
            .role(Role::AlertDialog)
            .aria_label(title)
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
            .child(div().body_large().child(what))
            .child(div().text_color(colour(QUIET)).child(note))
            .child(buttons);
        let close = cx.listener(|this, _: &CloseDialog, window, cx| this.answer_sharpness(false, window, cx));
        Some(dialog("sharp-consent-trap", self.ai.dialog_focus(), card, close))
    }

    fn take_seen(&mut self, seen: Seen, cx: &mut Context<Self>) {
        // Ảnh có thể đã bị dọn trong lúc xem.
        let here: HashSet<_> = self.all_photos.iter().flatten().map(|photo| &photo.path).collect();
        self.best.seen = seen.into_iter().filter(|(path, _)| here.contains(path)).collect();
        self.best.judge();
        self.summarise(cx);
    }

    fn summarise(&mut self, cx: &mut Context<Self>) {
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
                if let Some(survey) = this.best.running.take() {
                    survey.stop();
                    cx.notify();
                }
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
            return Some(frame().flex_col().child(self.render_find(wide, cx)).into_any_element());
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
        let filters = div().flex().gap_1().children(row);
        let reject = self.render_reject_softer(wide, cx);
        // Dải hẹp không còn chỗ theo chiều cao (cửa sổ nhỏ nhất phải thấy trọn ba ảnh), nên nút nằm cùng hàng.
        let (beside, below) = if wide { (None, reject) } else { (reject, None) };
        let filters = filters.children(beside.map(|button| div().flex_shrink_0().flex().flex_col().child(button)));
        let more = (self.unseen() > 0).then(|| self.render_find(wide, cx));
        Some(frame().flex_col().gap_1().child(filters).children(below).children(more).into_any_element())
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
    pub fn is_asking_sharpness(&self) -> bool {
        self.best.asking.is_some()
    }

    pub fn is_finding(&self) -> bool {
        self.best.running.is_some()
    }

    pub fn has_verdicts(&self) -> bool {
        !self.best.verdicts.is_empty()
    }
}
