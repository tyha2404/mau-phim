//! Nút chọn nền màu của ảnh RAW trong mục Chi tiết.

use gpui_kit::{AnyElement, Context, prelude::*};
use mau_phim_core::{edits::Params, lang::tr, photo};

use crate::{
    controls::{Look, button},
    lens_view::explained,
    sliders::switch,
    workspace::Workspace,
};

impl Workspace {
    /// `None` với JPEG: ảnh đó đã có màu của máy.
    pub fn render_colours(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.current.as_ref().filter(|path| photo::is_raw(path))?;
        let name = tr("Màu như máy ảnh", "Camera colours");
        let known = self.info.as_ref().filter(|_| self.is_open()).map(|info| info.colours);
        let flip = cx.listener(|this, _, _, cx| {
            let params = this.params();
            this.moving = None;
            this.change(Params { soft: !params.soft, ..params }, cx);
        });
        let control = if known == Some(true) {
            switch("camera-colours", name, !self.params().soft, flip).into_any_element()
        } else {
            button("camera-colours", name, Look::Plain, true, None, flip).into_any_element()
        };
        let text = match known {
            Some(true) => tr(
                "Sáng và màu gần giống ảnh JPEG của máy. Tắt đi thì nền dịu hơn, để bạn tự chỉnh.",
                "Light and colour close to the camera's own JPEG. Turn it off for a softer base to edit yourself.",
            ),
            Some(false) => tr(
                "Không lấy được màu của máy từ ảnh này, nên app dùng nền dịu.",
                "The camera's colours could not be read from this photo, so the app uses its softer base.",
            ),
            None => tr("Đang đọc ảnh…", "Reading the photo…"),
        };
        Some(explained(control, "colours-help", None, text.into()))
    }
}
