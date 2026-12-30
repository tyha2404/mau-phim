//! Nút sửa ống kính trong mục Chi tiết.

use gpui_kit::{AnyElement, Context, FontWeight, base::TestSupportExt as _, div, prelude::*};
use mau_phim_core::{crop::Map, edits::Params, lang::tr, lens::Help};

use crate::{
    controls::{Look, button},
    sliders::switch,
    theme::*,
    workspace::Workspace,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Now {
    /// Ảnh này không sửa được, hoặc còn đang đọc.
    Locked,
    Off,
    On,
}

/// Câu dưới nút: sẽ sửa gì, hoặc vì sao không sửa được.
fn about(help: &Help) -> String {
    let (bend, corners, fringe) = match help {
        Help::Ready { bend, corners, fringe, .. } => (*bend, *corners, *fringe),
        Help::Done => {
            return tr("Máy ảnh đã sửa ống kính cho ảnh này rồi.", "The camera already corrected the lens here.")
                .into();
        }
        Help::Unknown => {
            return tr("Chưa có số đo cho ống kính này.", "There are no measurements for this lens yet.").into();
        }
        Help::Resized => {
            return tr(
                "Ảnh này đã bị cắt hoặc đổi cỡ, nên không sửa ống kính được. Hãy dùng ảnh gốc từ máy.",
                "This photo was cropped or resized, so its lens cannot be corrected. Use the original from the camera.",
            )
            .into();
        }
    };
    let parts = [
        (bend, tr("Làm thẳng đường bị cong ở rìa ảnh.", "Straightens lines that bend near the edges.")),
        (corners, tr("Làm sáng bốn góc bị tối.", "Brightens dark corners.")),
        (fringe, tr("Bớt viền màu ở các cạnh rõ.", "Reduces colour fringes on sharp edges.")),
        (
            !(bend && corners && fringe),
            tr("Phần khác giữ như máy ảnh đã làm.", "The rest stays as the camera made it."),
        ),
    ];
    parts.into_iter().filter(|(on, _)| *on).map(|(_, text)| text).collect::<Vec<_>>().join(" ")
}

/// Một nút với tên (nếu có) và câu giải thích ngay dưới.
pub fn explained(control: AnyElement, id: &'static str, name: Option<String>, text: String) -> AnyElement {
    let said = name.iter().chain([&text]).cloned().collect::<Vec<_>>().join(" ");
    let name = name.map(|name| div().font_weight(FontWeight::SEMIBOLD).text_color(colour(INK)).child(name));
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(div().flex().flex_col().child(control))
        .child(
            div()
                .id(id)
                .test_support()
                .aria_label(said)
                .min_w_0()
                .caption()
                .text_color(colour(QUIET))
                .children(name)
                .child(text),
        )
        .into_any_element()
}

impl Workspace {
    pub fn lens_now(&self) -> Now {
        match &self.info {
            Some(info) if matches!(info.lens_help, Help::Ready { .. }) && self.is_open() => {
                if self.params().lens {
                    Now::On
                } else {
                    Now::Off
                }
            }
            _ => Now::Locked,
        }
    }

    /// Từ chỗ trên màn hình tới chỗ trên ảnh gốc, nơi vết và vùng được ghi.
    pub fn photo_map(&self) -> Option<Map> {
        let (info, params) = (self.info.as_ref()?, self.params());
        let lens = info.lens_fix.filter(|_| params.lens);
        Some(Map::new(&params.crop, info.width, info.height).through(lens))
    }

    pub fn render_lens(&self, cx: &mut Context<Self>) -> AnyElement {
        let name = tr("Sửa ống kính", "Correct the lens");
        let now = self.lens_now();
        let flip = cx.listener(|this, _, _, cx| {
            let params = this.params();
            this.moving = None;
            this.change(Params { lens: !params.lens, ..params }, cx);
        });
        let control = match now {
            Now::Locked => button("lens-fix", name, Look::Plain, true, None, flip).into_any_element(),
            _ => switch("lens-fix", name, now == Now::On, flip).into_any_element(),
        };
        let help = self.info.as_ref().map(|info| &info.lens_help);
        let lens = help.and_then(|help| match help {
            Help::Ready { name, .. } => Some(name.clone()),
            _ => None,
        });
        let text = help.map_or_else(|| tr("Đang đọc ảnh…", "Reading the photo…").into(), about);
        explained(control, "lens-help", lens, text)
    }
}
