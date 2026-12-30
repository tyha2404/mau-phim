//! Năm mục của bảng bên phải: mỗi lúc chỉ hiện phần của một việc.

use gpui_kit::{
    AnyElement, Context, FontWeight, IntoElement, Role, Window, base::A11yDisabledExt as _, base::TestSupportExt as _,
    component::tooltip::Tooltip, div, point, prelude::*, px, relative, rgba,
};
use mau_phim_core::{edits::Params, lang::tr};

use crate::{
    commands::{PickTool, tip},
    icons::{Icon, icon},
    params::{ADVANCED, BASIC, DETAIL, Slider},
    theme::*,
    workspace::Workspace,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tool {
    #[default]
    Colour,
    Detail,
    Areas,
    Spots,
    /// Không bao giờ nằm trong `Workspace::tool`: đang cắt nghĩa là đang ở mục này.
    Crop,
}

impl Tool {
    pub const ALL: [Tool; 5] = [Self::Colour, Self::Detail, Self::Areas, Self::Spots, Self::Crop];

    fn face(self) -> (&'static str, &'static str, Icon) {
        match self {
            Self::Colour => ("tool-colour", tr("Màu", "Colour"), Icon::Colour),
            Self::Detail => ("tool-detail", tr("Chi tiết", "Detail"), Icon::Detail),
            Self::Areas => ("tool-areas", tr("Vùng", "Areas"), Icon::Areas),
            Self::Spots => ("tool-spots", tr("Xoá vết", "Spots"), Icon::Spots),
            Self::Crop => ("tool-crop", tr("Cắt", "Crop"), Icon::Crop),
        }
    }

    pub fn name(self) -> &'static str {
        self.face().1
    }

    /// Các thanh của mục mà AI có thể kéo.
    fn sliders(self) -> &'static [Slider] {
        match self {
            Self::Colour => &BASIC,
            Self::Detail => &ADVANCED,
            _ => &[],
        }
    }

    pub fn is_changed(self, params: &Params) -> bool {
        let moved = |sliders: &[Slider]| sliders.iter().any(|slider| slider.get(params) != slider.default());
        match self {
            Self::Colour => params.film != "none" || moved(&BASIC),
            Self::Detail => {
                let mixed = (0..8).flat_map(|colour| (0..3).map(move |part| Slider::Mix(colour, part)));
                params.lens
                    || params.soft
                    || moved(&ADVANCED)
                    || moved(&DETAIL)
                    || moved(&mixed.collect::<Vec<_>>())
                    || !params.curves.is_none()
            }
            Self::Areas => !params.areas.is_empty(),
            Self::Spots => !params.spots.is_empty(),
            Self::Crop => !params.crop.is_none(),
        }
    }
}

impl Workspace {
    pub fn tool(&self) -> Tool {
        if self.cropping.is_some() { Tool::Crop } else { self.tool }
    }

    /// Có ảnh để chỉnh. Đang đọc ảnh cũng tính, để bảng không nháy khi đổi ảnh.
    pub fn has_tools(&self) -> bool {
        self.current.is_some() && self.trouble().is_none()
    }

    pub fn pick_tool(&mut self, tool: Tool, window: &mut Window, cx: &mut Context<Self>) {
        if self.tool() == tool || !self.has_tools() {
            return;
        }
        // Đang cắt dở thì nhận khung, như khi đổi ảnh.
        self.finish_crop(cx);
        self.leave_tool();
        if tool == Tool::Crop {
            self.start_crop(window, cx);
        } else {
            self.tool = tool;
        }
        cx.notify();
    }

    /// Bỏ các việc đang chờ bấm trên ảnh, và đưa bảng về đầu.
    pub fn leave_tool(&mut self) {
        self.sampling = false;
        self.area_grip = None;
        self.panel_scroll.set_offset(point(px(0.), px(0.)));
    }

    pub fn render_tools(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (now, ready, params, marks) = (self.tool(), self.has_tools(), self.params(), self.marks());
        let tabs = Tool::ALL.into_iter().enumerate().map(|(i, tool)| {
            let (id, name, sign) = tool.face();
            let open = tool == now && ready;
            let changed = ready && tool.is_changed(&params);
            let by_ai = tool.sliders().iter().any(|slider| marks.iter().any(|(each, _)| each == slider));
            let hue = if !ready {
                LINE
            } else if open {
                INK
            } else {
                QUIET
            };
            let hint = tip(&PickTool(i));
            let pick = cx.listener(move |this, event: &gpui_kit::ClickEvent, window, cx| {
                this.pick_tool(tool, window, cx);
                // Bấm chuột xong thì phím lại là của ảnh.
                if !event.is_keyboard() {
                    this.focus_photo(window, cx);
                }
            });
            div()
                .id(id)
                .test_support()
                .key_context("Button")
                .role(Role::Tab)
                .aria_label(name)
                .aria_selected(open)
                .when(changed, |this| this.aria_description(tr("đã chỉnh", "changed")))
                .relative()
                .flex_1()
                .min_w_0()
                .h(px(52.))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(3.))
                .rounded(px(8.))
                .caption()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(colour(hue))
                .when(open, |this| this.bg(rgba(FACE)))
                .child(icon(sign, 18., hue))
                .child(name)
                .when(changed, |this| {
                    this.child(
                        div()
                            .absolute()
                            .top(px(7.))
                            .left(relative(0.5))
                            .ml(px(11.))
                            .size(px(6.))
                            .rounded_full()
                            .bg(colour(if by_ai { WAX } else { QUIET })),
                    )
                })
                .tooltip(move |window, cx| Tooltip::new(hint.clone()).build(window, cx))
                .when(ready, |this| {
                    this.focusable()
                        .tab_index(0)
                        .focus_visible(ring)
                        .when(!open, |this| this.hover(|s| s.bg(rgba(FACE_OFF))))
                        .on_click(pick)
                })
                .a11y_disabled(!ready)
                .into_any_element()
        });
        let tabs: Vec<AnyElement> = tabs.collect();
        div()
            .id("tools")
            .role(Role::TabList)
            .aria_label(tr("Công cụ", "Tools"))
            .flex_shrink_0()
            .flex()
            .gap(px(2.))
            .px(px(if self.is_wide() { 12. } else { 6. }))
            .pt(px(TITLE_BAR))
            .children(tabs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::params::{ADVANCED, BASIC, DETAIL, Slider};
    use mau_phim_core::{
        areas::{Area, Shape},
        crop::Crop,
        heal::Spot,
    };

    #[test]
    fn a_tool_knows_what_it_changed() {
        let only = |params: Params| Tool::ALL.into_iter().filter(|tool| tool.is_changed(&params)).collect::<Vec<_>>();
        let plain = Params::default();
        assert!(only(plain.clone()).is_empty());
        assert_eq!(only(Params { film: "velvia".into(), ..plain.clone() }), [Tool::Colour]);
        let moved = |slider: Slider| {
            let mut params = Params::default();
            let (low, high) = slider.range();
            slider.set(&mut params, if slider.default() == low { high } else { low });
            only(params)
        };
        for slider in BASIC {
            assert_eq!(moved(slider), [Tool::Colour], "{slider:?}");
        }
        assert_eq!(only(Params { soft: true, ..plain.clone() }), [Tool::Detail]);
        for slider in ADVANCED.into_iter().chain(DETAIL).chain([Slider::Mix(3, 1)]) {
            assert_eq!(moved(slider), [Tool::Detail], "{slider:?}");
        }
        assert_eq!(only(Params { lens: true, ..plain.clone() }), [Tool::Detail]);
        let mut bent = plain.clone();
        bent.curves.red = vec![[0., 0.], [0.5, 0.6], [1., 1.]];
        assert_eq!(only(bent), [Tool::Detail]);
        let shape = Shape::Fade { from: [0.5, 0.1], to: [0.5, 0.5] };
        let area = Area { shape, exposure: 1., temperature: 0., saturation: 0., only: None };
        assert_eq!(only(Params { areas: vec![area], ..plain.clone() }), [Tool::Areas]);
        let spot = Spot { centre: [0.1, 0.1], radius: 0.01, from: [0.2, 0.1] };
        assert_eq!(only(Params { spots: vec![spot], ..plain.clone() }), [Tool::Spots]);
        assert_eq!(only(Params { crop: Crop { turns: 1, ..Crop::default() }, ..plain }), [Tool::Crop]);
    }
}
