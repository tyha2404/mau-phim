//! Hai nút đổi ngôn ngữ ngay trong cửa sổ. "Theo máy" chỉ có trong menu.

use gpui_kit::{Context, IntoElement, Role, base::TestSupportExt as _, div, prelude::*};
use mau_phim_core::lang::{self, Lang, tr};

use crate::{settings::Language, sliders::face_choice, workspace::Workspace};

impl Workspace {
    /// `short` thì chỉ ghi VI và EN, cho dải ảnh hẹp.
    pub fn render_language(&self, short: bool, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        // Tên của mỗi ngôn ngữ viết bằng chính nó.
        let all = [
            ("language-vi", "Tiếng Việt", "VI", Lang::Vi, Language::Vi),
            ("language-en", "English", "EN", Lang::En, Language::En),
        ];
        let choices = all.map(|(id, name, code, lang, language)| {
            let pick = cx.listener(move |this, _, window, cx| this.set_language(language, window, cx));
            let tip = short.then(|| name.into());
            face_choice(id, name, if short { code } else { name }, lang::now() == lang, tip, pick)
        });
        div()
            .id("language")
            .test_support()
            .role(Role::RadioGroup)
            .aria_label(tr("Ngôn ngữ", "Language"))
            .flex()
            .gap_2()
            .children(choices)
    }
}
