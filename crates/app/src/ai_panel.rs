//! Bảng AI, hộp đồng ý và chuyển động thanh.

use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use gpui_kit::{
    App, ClipboardItem, Context, Entity, EntityInputHandler as _, FocusHandle, Focusable as _, IntoElement, Role,
    SharedString, Window,
    base::TestSupportExt as _,
    component::input::{InputEvent, Textarea, TextareaState},
    div,
    prelude::*,
    px,
};
use mau_phim_core::{
    edits::{Params, Suggestion},
    lang::{self, both, tr},
    say,
};
use mau_phim_service::Failure;

use crate::{
    commands::{AskAi, CloseDialog, tip},
    controls::{Look, button, link},
    notices::{Act, Ended, Kind, Notice},
    params::{Slider, is_edited},
    shortcuts::dialog,
    theme::*,
    tools::Tool,
    wax::pulse,
    workspace::{Workspace, file_name, short, stem, work_apart},
};

const LONGEST_WISH: usize = 300;
const GLIDE: Duration = Duration::from_millis(500);

/// Thanh đang chạy từ chỗ cũ tới chỗ AI đặt.
struct Glide {
    from: Params,
    start: Instant,
}

pub struct AiPanel {
    wish: Entity<TextareaState>,
    reference: Option<PathBuf>,
    /// Ảnh AI đang chỉnh. Mỗi lúc một ảnh.
    asking: Option<PathBuf>,
    consenting: bool,
    dialog: FocusHandle,
    copied: bool,
    glide: Option<Glide>,
}

fn hint() -> &'static str {
    tr("Bạn muốn ảnh trông thế nào?", "How should the photo look?")
}

impl AiPanel {
    pub fn new(window: &mut Window, cx: &mut Context<Workspace>) -> Self {
        let wish = cx.new(|cx| TextareaState::new(window, cx).rows(2).submit_on_enter(true).placeholder(hint()));
        cx.subscribe_in(&wish, window, |this, _, event: &InputEvent, window, cx| match event {
            InputEvent::PressEnter { shift: false, .. } => {
                // Bộ gõ đang ghép dấu: Enter này là nhận chữ.
                let composing = this.ai.wish.update(cx, |wish, cx| wish.marked_text_range(window, cx).is_some());
                if !composing {
                    this.ask_ai(window, cx);
                }
            }
            // Phím tắt đổi theo việc ô này có đang nhận chữ không.
            InputEvent::Focus | InputEvent::Blur => cx.notify(),
            _ => {}
        })
        .detach();
        Self {
            wish,
            reference: None,
            asking: None,
            consenting: false,
            dialog: cx.focus_handle(),
            copied: false,
            glide: None,
        }
    }

    /// Ô chữ tự giữ câu gợi ý của nó, nên phải được báo khi đổi ngôn ngữ.
    pub fn translate(&self, window: &mut Window, cx: &mut Context<Workspace>) {
        self.wish.update(cx, |wish, cx| wish.set_placeholder(hint(), window, cx));
    }

    pub fn is_typing(&self, window: &Window, cx: &App) -> bool {
        self.wish.focus_handle(cx).is_focused(window)
    }

    pub fn is_consenting(&self) -> bool {
        self.consenting
    }
}

/// Lệnh giúp người dùng tự xử lý lỗi AI.
fn command_for(kind: &str) -> Option<&'static str> {
    match kind {
        "ai_missing" => Some("curl -fsSL https://claude.ai/install.sh | bash"),
        "ai_login" => Some("claude"),
        _ => None,
    }
}

impl Workspace {
    pub fn ask_ai(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.finish_crop(cx);
        self.end_versus(cx);
        if !self.is_open() || self.ai.asking.is_some() || self.ai.consenting {
            return;
        }
        if self.settings.ai_consent {
            return self.send_to_ai(cx);
        }
        self.ai.consenting = true;
        window.focus(&self.ai.dialog, cx);
        cx.notify();
    }

    fn answer(&mut self, agreed: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !self.ai.consenting {
            return;
        }
        self.ai.consenting = false;
        self.focus_photo(window, cx);
        if agreed {
            self.settings.ai_consent = true;
            self.save_settings(cx);
            self.send_to_ai(cx);
        }
        cx.notify();
    }

    pub fn send_to_ai(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.current.clone() else { return };
        self.ai.asking = Some(path.clone());
        self.notices.dismiss("ai");
        self.ai.copied = false;
        cx.notify();
        let wish: String = self.ai.wish.read(cx).value().chars().take(LONGEST_WISH).collect();
        let (service, reference, file) = (self.service.clone(), self.ai.reference.clone(), path.clone());
        let (lang, crop) = (lang::now(), self.params().crop);
        let answer = work_apart(move || service.suggest(&file, &crop, &wish, reference.as_deref(), true, lang));
        cx.spawn(async move |this, cx| {
            let answer = answer.await;
            this.update(cx, |this, cx| {
                this.ai.asking = None;
                match answer {
                    Ok(suggestion) => {
                        this.tell_outside(Ended::Ai { done: true }, cx);
                        this.take_suggestion(path, suggestion, cx);
                    }
                    Err(error) => {
                        this.tell_outside(Ended::Ai { done: false }, cx);
                        this.tell_ai_trouble(&path, error, cx);
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn take_suggestion(&mut self, path: PathBuf, suggestion: Suggestion, cx: &mut Context<Self>) {
        let Some(before) = self.edits.get(&path).map(|history| history.now().clone()) else { return };
        // AI không biết tới khung cắt và các thanh nâng cao, nên chúng giữ nguyên.
        let params = before.with_suggested(&suggestion.params);
        let suggestion = Suggestion { params: params.clone(), ..suggestion };
        self.asked.insert(path.clone(), Suggestion { before: Some(before.clone()), ..suggestion });
        if self.current.as_ref() == Some(&path) {
            // Ở mục khác thì không thấy các thanh chạy, nên nói ra.
            if self.tool() != Tool::Colour {
                let text = both("AI đã chỉnh xong. Xem ở mục Màu.", "AI is done. See the Colour tab.");
                self.tell(Notice::new("ai", Kind::Done, text), cx);
            }
            self.start_glide(before, cx);
        } else {
            let name = short(&path);
            let text = say!("AI đã chỉnh xong {name}.", "AI has edited {name}.");
            self.tell(Notice::new("ai", Kind::Done, text).act(Act::OpenPhoto(path.clone())), cx);
        }
        // Thêm một bước kể cả khi trùng thông số cũ, để hoàn tác luôn bỏ đúng đề xuất này.
        self.edit_photo(&path, cx, false, |history| {
            history.change(params, false);
            true
        });
        if self.current.as_ref() == Some(&path) {
            self.show_maker_in_use(cx);
        }
    }

    fn start_glide(&mut self, from: Params, cx: &mut Context<Self>) {
        if cx.reduce_motion() {
            return;
        }
        self.ai.glide = Some(Glide { from, start: Instant::now() });
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_millis(16)).await;
                let going = this.update(cx, |this, cx| {
                    if this.ai.glide.as_ref().is_some_and(|glide| glide.start.elapsed() >= GLIDE) {
                        this.ai.glide = None;
                    }
                    cx.notify();
                    this.ai.glide.is_some()
                });
                if !going.unwrap_or(false) {
                    return;
                }
            }
        })
        .detach();
    }

    pub fn stop_glide(&mut self) {
        self.ai.glide = None;
    }

    /// Giá trị đang hiện trên thanh; chạy dần khi AI vừa chỉnh để người xem thấy thanh nào được kéo.
    pub fn seen(&self, slider: Slider) -> f32 {
        let to = slider.get(&self.params());
        let Some(glide) = &self.ai.glide else { return to };
        let left = (1. - glide.start.elapsed().as_secs_f32() / GLIDE.as_secs_f32()).max(0.).powi(3);
        to + (slider.get(&glide.from) - to) * left
    }

    fn found(&self) -> Option<&Suggestion> {
        self.asked.get(self.current.as_ref()?)
    }

    /// Lời giải thích của AI, khi trên ảnh vẫn còn thứ AI đã chỉnh.
    fn shown_reason(&self) -> Option<SharedString> {
        let found = self.found()?;
        let film = self.params().film;
        let by_ai = found.params.film == film && found.before.as_ref().is_some_and(|before| before.film != film);
        (by_ai || !self.marks().is_empty()).then(|| found.reason.clone().into())
    }

    /// Bước vừa rồi có phải là của AI.
    fn can_undo_ai(&self) -> bool {
        self.found().is_some_and(|found| found.params == self.params())
            && self.current.as_ref().and_then(|path| self.edits.get(path)).is_some_and(|history| history.can_undo())
    }

    fn tell_ai_trouble(&mut self, path: &Path, error: Failure, cx: &mut Context<Self>) {
        let command = command_for(error.kind);
        // Lỗi cài đặt hay đăng nhập không phải của riêng ảnh nào.
        let text = if command.is_some() { error.message } else { error.message.after(&format!("{}: ", short(path))) };
        let mut notice = Notice::new("ai", Kind::Error, text).act(Act::RetryAi);
        notice.command = command;
        self.tell(notice, cx);
    }

    /// Lệnh cần chạy trong Terminal, kèm nút chép.
    pub fn render_command(&self, command: &'static str, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        div()
            .flex()
            .items_center()
            .gap_2()
            .rounded(px(10.))
            .bg(colour(PANEL))
            .pl_3()
            .pr_2()
            .py_1()
            .child(div().flex_1().min_w_0().font_family("Menlo").caption().child(command))
            .child(link(
                "copy-command",
                if self.ai.copied { tr("Đã chép", "Copied") } else { tr("Sao chép", "Copy") },
                cx.listener(move |this, _, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(command.into()));
                    this.ai.copied = true;
                    cx.notify();
                }),
            ))
    }

    pub fn choose_reference(&mut self, cx: &mut Context<Self>) {
        self.ask_path(tr("Chọn ảnh mẫu", "Choose a reference photo"), false, cx, |this, path, cx| {
            this.ai.reference = Some(path);
            cx.notify();
        });
    }

    pub fn render_ai(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let ready = self.is_open() && self.ai.asking.is_none();
        let label = match &self.ai.asking {
            None => tr("AI chỉnh ảnh", "Edit with AI").to_string(),
            Some(path) if self.current.as_ref() == Some(path) => {
                tr("AI đang xem ảnh…", "AI is looking at the photo…").into()
            }
            Some(path) => {
                let name = short(path);
                say!("AI đang chỉnh {name}…", "AI is editing {name}…").to_string()
            }
        };
        let look = if is_edited(&self.params()) || self.picked.is_some() { Look::Ai } else { Look::Main };
        let reference = match &self.ai.reference {
            Some(path) => div()
                .flex()
                .items_center()
                .gap_2()
                .min_w_0()
                .caption()
                .child(div().min_w_0().truncate().child(format!("{}: {}", tr("Ảnh mẫu", "Reference"), file_name(path))))
                .child(link(
                    "drop-reference",
                    tr("Bỏ", "Remove"),
                    cx.listener(|this, _, _, cx| {
                        this.ai.reference = None;
                        cx.notify();
                    }),
                ))
                .into_any_element(),
            None => link(
                "reference",
                tr("Thêm ảnh mẫu có màu bạn thích", "Add a photo whose colours you like"),
                cx.listener(|this, _, _, cx| this.choose_reference(cx)),
            )
            .into_any_element(),
        };
        let reason = self.shown_reason();
        let ask = div().flex().flex_col().child(button(
            "ask-ai",
            label,
            look,
            !ready,
            Some(tip(&AskAi)),
            cx.listener(|this, _, window, cx| this.ask_ai(window, cx)),
        ));
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div().id("wish").test_support().w_full().rounded(px(10.)).bg(colour(WELL)).child(
                    Textarea::new(&self.ai.wish)
                        .bg(colour(WELL))
                        .aria_label(tr("Bạn muốn ảnh trông thế nào?", "How should the photo look?")),
                ),
            )
            .child(reference)
            .child(if self.ai.asking.is_some() {
                pulse("asking", ask).into_any_element()
            } else {
                // Hai cách nhờ app chỉnh nằm cạnh nhau: AI theo ý mình, và tự cân ngay trên máy.
                let auto = self.render_auto_fix(cx);
                div().flex().gap_2().child(ask.flex_1().min_w_0()).child(auto).into_any_element()
            })
            .children(reason.map(|text| div().child(text)))
            .when(self.can_undo_ai(), |this| {
                this.child(link(
                    "undo-ai",
                    tr("Hoàn tác đề xuất", "Undo the suggestion"),
                    cx.listener(|this, _, _, cx| this.undo_one(cx)),
                ))
            })
    }

    /// Hỏi trước lần gửi ảnh đầu tiên.
    pub fn render_consent(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        if !self.ai.consenting {
            return None;
        }
        let photo = self.current.as_deref().map(stem).unwrap_or_default();
        let sample = if self.ai.reference.is_some() { tr(", ảnh mẫu", ", the reference photo") } else { "" };
        let what = say!(
            "Một bản thu nhỏ của {photo}{sample} và điều bạn ghi sẽ được gửi tới Claude của Anthropic, qua tài khoản \
             Claude trên máy này.",
            "A small copy of {photo}{sample} and what you write will be sent to Claude by Anthropic, through the Claude \
             account on this Mac."
        )
        .to_string();
        let card = div()
            .id("consent")
            .test_support()
            .role(Role::AlertDialog)
            .aria_label(tr("Gửi ảnh cho AI?", "Send the photo to AI?"))
            .w(px(448.))
            .rounded(px(12.))
            .border_1()
            .border_color(colour(LINE))
            .bg(colour(PANEL))
            .p_6()
            .flex()
            .flex_col()
            .gap_3()
            .child(div().title().child(tr("Gửi ảnh cho AI?", "Send the photo to AI?")))
            .child(div().body_large().child(what))
            .child(div().text_color(colour(QUIET)).child(tr(
                "Ngày chụp, máy ảnh và vị trí không được gửi. App chỉ gửi khi bạn nhờ AI chỉnh ảnh, và chỉ hỏi một \
                 lần này.",
                "The date, camera and location are not sent. The app only sends when you ask AI to edit a photo, and only \
                 asks this once.",
            )))
            .child(
                div()
                    .mt_3()
                    .flex()
                    .justify_end()
                    .gap_3()
                    .child(button(
                        "decline",
                        tr("Không gửi", "Do not send"),
                        Look::Plain,
                        false,
                        None,
                        cx.listener(|this, _, window, cx| this.answer(false, window, cx)),
                    ))
                    .child(button(
                        "agree",
                        tr("Đồng ý và chỉnh", "Agree and edit"),
                        Look::Main,
                        false,
                        None,
                        cx.listener(|this, _, window, cx| this.answer(true, window, cx)),
                    )),
            );
        let close = cx.listener(|this, _: &CloseDialog, window, cx| this.answer(false, window, cx));
        Some(dialog("consent-trap", &self.ai.dialog, card, close))
    }
}

#[cfg(test)]
impl Workspace {
    pub fn reason(&self) -> Option<SharedString> {
        self.shown_reason()
    }
    pub fn ai_problem(&self) -> Option<SharedString> {
        self.notice("ai").filter(|notice| notice.kind == Kind::Error).map(|notice| notice.text.to_string().into())
    }
    pub fn wish(&self) -> Entity<TextareaState> {
        self.ai.wish.clone()
    }
    pub fn wish_text(&self, cx: &App) -> String {
        self.ai.wish.read(cx).value().to_string()
    }
    pub fn has_copied(&self) -> bool {
        self.copied.is_some()
    }
    pub fn is_asking(&self) -> bool {
        self.ai.asking.is_some()
    }
    pub fn picked_count(&self) -> Option<usize> {
        self.picked.as_ref().map(|picked| picked.len())
    }
}
