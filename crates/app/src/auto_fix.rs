//! Hai nút tự chỉnh, chạy ngay trên máy: sáng và màu, và làm thẳng.

use gpui_kit::{AnyElement, Context, IntoElement as _};
use mau_phim_core::{
    edits::Params,
    lang::{both, tr},
};
use mau_phim_service::Failure;

use crate::{
    commands::{AutoFix, tip},
    controls::{Look, button},
    notices::Kind,
    workspace::{Workspace, work},
};

impl Workspace {
    pub fn auto_fix(&mut self, cx: &mut Context<Self>) {
        let (Some(path), false) = (self.current.clone(), self.fixing || !self.is_open() || self.cropping.is_some())
        else {
            return;
        };
        self.fixing = true;
        cx.notify();
        let (service, params) = (self.service.clone(), self.params());
        cx.spawn(async move |this, cx| {
            let file = path.clone();
            let result = work(cx, move || service.auto_tone(&file, &params)).await;
            this.update(cx, |this, cx| {
                this.fixing = false;
                cx.notify();
                // Đã sang ảnh khác thì thôi.
                if this.current.as_ref() != Some(&path) {
                    return;
                }
                match result {
                    Ok(tone) => {
                        let (now, params) = (this.params(), tone.apply(&this.params()));
                        if params == now {
                            let text = both(
                                "Sáng và màu đã cân, không cần chỉnh thêm.",
                                "Light and colour are already balanced.",
                            );
                            return this.say("auto", Kind::Done, text, cx);
                        }
                        this.moving = None;
                        this.change(params, cx);
                    }
                    Err(error) => this.auto_failed(error, cx),
                }
            })
            .ok();
        })
        .detach();
    }

    pub fn auto_level(&mut self, cx: &mut Context<Self>) {
        let (Some(path), Some(cropping), false) = (self.current.clone(), &self.cropping, self.fixing) else { return };
        let asked = cropping.chosen;
        self.fixing = true;
        cx.notify();
        let (service, params) = (self.service.clone(), Params { crop: asked, ..self.params() });
        cx.spawn(async move |this, cx| {
            let file = path.clone();
            let result = work(cx, move || service.auto_level(&file, &params)).await;
            this.update(cx, |this, cx| {
                this.fixing = false;
                cx.notify();
                // Đã sang ảnh khác, thôi cắt, hoặc xoay tiếp thì góc này không còn đúng.
                let now = this.cropping.as_ref().map(|cropping| cropping.chosen);
                let same = now.is_some_and(|now| (now.turns, now.flip) == (asked.turns, asked.flip));
                if this.current.as_ref() != Some(&path) || !same {
                    return;
                }
                match result {
                    Ok(Some(angle)) => {
                        if now.is_some_and(|now| now.angle == angle) {
                            this.say("auto", Kind::Done, both("Ảnh đã thẳng.", "The photo is already level."), cx);
                        }
                        this.straighten(angle, cx);
                    }
                    Ok(None) => {
                        let text = both(
                            "Không thấy đường ngang hay dọc nào đủ rõ. Bạn kéo thanh Làm thẳng theo mắt nhé.",
                            "No clear horizontal or vertical line to go by. Drag the Straighten slider by eye.",
                        );
                        this.say("auto", Kind::Done, text, cx);
                    }
                    Err(error) => this.auto_failed(error, cx),
                }
            })
            .ok();
        })
        .detach();
    }

    fn auto_failed(&mut self, error: Failure, cx: &mut Context<Self>) {
        self.say("auto", Kind::Error, error.message, cx);
    }

    pub fn render_auto_fix(&self, cx: &mut Context<Self>) -> AnyElement {
        button(
            "auto-fix",
            tr("Tự chỉnh", "Auto"),
            Look::Plain,
            !self.is_open() || self.fixing,
            Some(tip(&AutoFix)),
            cx.listener(|this, _, _, cx| this.auto_fix(cx)),
        )
        .into_any_element()
    }

    pub fn render_auto_level(&self, cx: &mut Context<Self>) -> AnyElement {
        button(
            "auto-level",
            tr("Tự làm thẳng", "Straighten for me"),
            Look::Plain,
            !self.is_open() || self.fixing,
            None,
            cx.listener(|this, _, _, cx| this.auto_level(cx)),
        )
        .into_any_element()
    }
}
