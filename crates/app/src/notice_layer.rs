//! Vẽ và đếm giờ các thông báo nổi trên vùng ảnh, và gửi thông báo qua macOS.

use std::time::Duration;

use gpui_kit::{
    AnyElement, Bounds, BoxShadow, Context, FontWeight, IntoElement, PathBuilder, Pixels, Role, SharedString,
    SystemNotification, base::TestSupportExt as _, canvas, div, point, prelude::*, px, relative,
};
use mau_phim_core::lang::tr;

use crate::{
    controls::link,
    notices::{Act, Ended, Kind, Notice, outside},
    theme::*,
    workspace::Workspace,
};

const TICK: Duration = Duration::from_millis(250);

impl Workspace {
    pub fn tell(&mut self, notice: Notice, cx: &mut Context<Self>) {
        self.notices.push(notice);
        cx.notify();
        if self.fading.is_some() || !self.notices.is_fading() {
            return;
        }
        self.fading = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                let more = this.update(cx, |this, cx| {
                    this.notices.pass(TICK);
                    cx.notify();
                    let more = this.notices.is_fading();
                    if !more {
                        this.fading = None;
                    }
                    more
                });
                if !more.unwrap_or(false) {
                    return;
                }
            }
        }));
    }

    /// Báo qua macOS khi người dùng đang ở app khác. Họ tắt quyền thì macOS tự bỏ qua.
    pub fn tell_outside(&self, ended: Ended, cx: &mut Context<Self>) {
        if let Some(body) = outside(self.active, ended) {
            let tag = if matches!(ended, Ended::Ai { .. }) { "ai" } else { "export" };
            cx.show_system_notification(SystemNotification {
                tag: tag.into(),
                title: "MauPhim".into(),
                body: body.to_string().into(),
                actions: Vec::new(),
            });
        }
    }

    fn run_act(&mut self, act: Act, cx: &mut Context<Self>) {
        match act {
            Act::Reveal(path) => cx.reveal_path(&path),
            Act::StopExport => self.stop_export(cx),
            Act::RetryExport { paths, folder: Some(folder) } => self.export_to(paths, folder, cx),
            Act::RetryExport { paths, folder: None } => {
                self.ask_path(tr("Chọn nơi lưu ảnh", "Choose where to save"), true, cx, |this, folder, cx| {
                    this.export_to(paths, folder, cx)
                })
            }
            Act::UndoGroup if self.group.is_some() => self.undo(cx),
            Act::UndoGroup => {}
            Act::UndoMarks(before) => self.restore_marks(before, cx),
            Act::RetryApply { paths, params } => self.apply(paths, params, cx),
            Act::SaveAgain => self.save_now(cx),
            Act::RestoreLook(look) => self.restore_look(look, cx),
            Act::RetryDraw => self.redraw(cx),
            Act::RetryAi => self.send_to_ai(cx),
            Act::RetrySharpness => self.start_asking(cx),
            Act::StopSharpness => self.stop_asking(cx),
            Act::OpenPhoto(path) => {
                self.notices.dismiss("ai");
                self.open_photo(path, cx)
            }
        }
    }

    pub fn render_notices(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let shown: Vec<_> =
            self.notices.shown().into_iter().cloned().map(|notice| self.render_notice(notice, cx)).collect();
        div()
            .absolute()
            .bottom_4()
            .left_4()
            .right_4()
            .flex()
            .justify_center()
            .child(div().w_full().max_w(px(560.)).flex().flex_col().gap_2().children(shown))
    }

    fn render_notice(&self, notice: Notice, cx: &mut Context<Self>) -> AnyElement {
        let Notice { key, kind, text, acts, command, progress, .. } = notice;
        let text = SharedString::from(text.to_string());
        let bad = kind == Kind::Error;
        let acts = acts
            .into_iter()
            .map(|act| link(act.id(), act.label(), cx.listener(move |this, _, _, cx| this.run_act(act.clone(), cx))));
        let acts: Vec<_> = acts.map(IntoElement::into_any_element).collect();
        let close = (kind != Kind::Running).then(|| {
            let key = key.clone();
            link(
                SharedString::from(format!("close-{key}")),
                tr("Đóng", "Close"),
                cx.listener(move |this, _, _, cx| {
                    this.notices.dismiss(&key);
                    cx.notify();
                }),
            )
        });
        let shadow = BoxShadow {
            color: gpui_kit::rgba(0x00000080).into(),
            offset: point(px(0.), px(4.)),
            blur_radius: px(16.),
            spread_radius: px(0.),
            inset: false,
        };
        let words = div()
            .id(SharedString::from(format!("text-{key}")))
            .test_support()
            .flex_1()
            .min_w_0()
            .line_clamp(if bad { 5 } else { 3 })
            .font_weight(FontWeight::SEMIBOLD)
            .steady_digits()
            .text_color(colour(if bad { ALARM } else { INK }))
            .child(text.clone());
        let links = div().flex_shrink_0().flex().justify_end().gap_4().children(acts).children(close);
        // Câu lỗi dài và phần nói cách làm nằm ở cuối, nên các lệnh không được lấy chỗ của nó.
        let (beside, below) = if bad { (None, Some(links)) } else { (Some(links), None) };
        let hovered = key.clone();
        div()
            .id(SharedString::from(format!("notice-{key}")))
            .test_support()
            .role(if bad { Role::Alert } else { Role::Status })
            .aria_label(text.clone())
            .occlude()
            .on_hover(cx.listener(move |this, on: &bool, _, _| this.notices.hover(hovered.clone(), *on)))
            .rounded(px(12.))
            .border_1()
            .border_color(colour(if bad { ALARM } else { LINE }))
            .bg(colour(FILM))
            .shadow(vec![shadow])
            .px_4()
            .py_2()
            .flex()
            .flex_col()
            .gap_1()
            .child(div().flex().items_center().gap_3().child(icon(kind)).child(words).children(beside))
            .children(below)
            .children(command.map(|command| self.render_command(command, cx)))
            .children(progress.map(|done| {
                div()
                    .h(px(4.))
                    .w_full()
                    .rounded(px(2.))
                    .bg(colour(RAISED))
                    .child(div().h_full().w(relative(done)).rounded(px(2.)).bg(colour(INK)))
            }))
            .into_any_element()
    }
}

/// Hình khác nhau cho từng loại, để không chỉ phân biệt bằng màu.
fn icon(kind: Kind) -> impl IntoElement {
    let name = match kind {
        Kind::Done => "icon-done",
        Kind::Running => "icon-running",
        Kind::Error => "icon-error",
    };
    let lines: &[&[(f32, f32)]] = match kind {
        Kind::Done => &[&[(4., 10.5), (8., 14.5), (16., 5.5)]],
        Kind::Running => &[&[(10., 3.), (10., 13.)], &[(5.5, 9.), (10., 13.5), (14.5, 9.)], &[(4., 17.), (16., 17.)]],
        Kind::Error => &[
            &[(10., 2.), (18.5, 17.), (1.5, 17.), (10., 2.), (18.5, 17.)],
            &[(10., 7.5), (10., 11.5)],
            &[(10., 13.5), (10., 14.5)],
        ],
    };
    let ink = colour(if kind == Kind::Error { ALARM } else { INK });
    let draw = canvas(
        |_, _, _| (),
        move |bounds: Bounds<Pixels>, _, window, _| {
            for line in lines {
                let mut path = PathBuilder::stroke(px(2.));
                for (at, (x, y)) in line.iter().enumerate() {
                    let place = bounds.origin + point(px(*x), px(*y));
                    if at == 0 { path.move_to(place) } else { path.line_to(place) }
                }
                if let Ok(path) = path.build() {
                    window.paint_path(path, ink);
                }
            }
        },
    );
    div().id(name).test_support().flex_shrink_0().size(px(20.)).child(draw.size_full())
}
