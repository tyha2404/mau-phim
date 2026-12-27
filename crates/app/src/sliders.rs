//! Các thanh kéo: ba thanh cơ bản, còn lại nằm trong tr("Nâng cao", "More controls").

use gpui_kit::{
    App, Bounds, Context, CursorStyle, FontWeight, HighlightStyle, IntoElement, MouseButton, MouseMoveEvent,
    MouseUpEvent, PathBuilder, Pixels, Role, SharedString, StyledText, Window, base::A11yDisabledExt as _,
    base::TestSupportExt as _, canvas, div, fill, point, prelude::*, px, size,
};

use crate::{
    params::{ADVANCED, BASIC, Slider},
    theme::*,
    wax::wax_stroke,
    workspace::Workspace,
};
use mau_phim_core::{lang::tr, say};

/// Bán kính núm; núm không ra ngoài hai đầu rãnh.
const KNOB: f32 = 9.;

/// Vị trí 0..1 trên rãnh của điểm `x`.
fn part_at(x: Pixels, bounds: Bounds<Pixels>) -> f32 {
    let room = f32::from(bounds.size.width) - 2. * KNOB;
    ((f32::from(x - bounds.left()) - KNOB) / room.max(1.)).clamp(0., 1.)
}

impl Workspace {
    pub fn render_sliders(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let params = self.params();
        let marks = self.marks();
        let ready = self.is_open();
        let mut row = |slider: Slider| {
            let was = marks.iter().find(|(each, _)| *each == slider).map(|(_, was)| *was);
            let disabled = !ready || (slider == Slider::Strength && params.film == "none");
            self.render_slider(slider, self.seen(slider), was, disabled, cx)
        };
        let basic: Vec<_> = BASIC.into_iter().map(&mut row).collect();
        let advanced: Vec<_> = if self.advanced { ADVANCED.into_iter().map(&mut row).collect() } else { Vec::new() };
        let by_ai = ADVANCED.iter().filter(|slider| marks.iter().any(|(each, _)| each == *slider)).count();
        let changed = ADVANCED.iter().filter(|slider| slider.get(&params) != slider.default()).count();
        let note = match (by_ai, changed) {
            (0, 0) => None,
            (0, changed) => Some((say!("đã chỉnh {changed}", "{changed} changed").to_string(), QUIET)),
            (by_ai, _) => Some((say!("AI đã chỉnh {by_ai} thanh", "AI changed {by_ai}").to_string(), WAX)),
        };
        let open = self.advanced;
        let toggle = div()
            .id("advanced")
            .test_support()
            .key_context("Button")
            .role(Role::Button)
            .aria_label(tr("Nâng cao", "More controls"))
            .aria_expanded(open)
            .focusable()
            .tab_index(0)
            .flex()
            .items_center()
            .gap_2()
            .min_h(px(40.))
            .font_weight(FontWeight::SEMIBOLD)
            .hover(|s| s.text_color(colour(QUIET)))
            .rounded(px(4.))
            .focus_visible(|s| ring(s, PANEL))
            .child(arrow(open))
            .child(div().flex_1().child(tr("Nâng cao", "More controls")))
            .children(note.map(|(text, hue)| div().caption().text_color(colour(hue)).child(text)))
            .on_click(cx.listener(|this, _, _, cx| {
                this.advanced = !this.advanced;
                cx.notify();
            }));
        div().flex().flex_col().gap_4().children(basic).child(toggle).children(advanced)
    }

    fn render_slider(
        &self,
        slider: Slider,
        value: f32,
        was: Option<f32>,
        disabled: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let (low, high) = slider.range();
        let part = move |value: f32| ((value - low) / (high - low)).clamp(0., 1.);
        let knob = if was.is_some() { WAX } else { INK };
        let view = cx.entity();
        let dragging = self.dragging == Some(slider);
        let track = canvas(
            |_, _, _| (),
            move |bounds: Bounds<Pixels>, _, window: &mut Window, _: &mut App| {
                paint_track(bounds, part(value), was.map(part), knob, window);
                if !dragging {
                    return;
                }
                // Nghe cả cửa sổ, để chuột trượt ra ngoài rãnh vẫn kéo tiếp được.
                let mover = view.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                    if phase.capture() {
                        let to = low + (high - low) * part_at(event.position.x, bounds);
                        mover.update(cx, |this, cx| this.slide(slider, to, cx));
                    }
                });
                window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
                    if phase.capture() {
                        view.update(cx, |this, cx| this.let_go(cx));
                    }
                });
            },
        )
        .size_full();
        let spot = self.spots.clone();
        let place = canvas(move |bounds, _, _| spot.borrow_mut().insert(slider, bounds), |_, _, _, _| ())
            .absolute()
            .size_full();
        let spots = self.spots.clone();
        let written: SharedString = slider.written(value).into();
        // Dấu AI nối ngay sau câu giúp, để bảng không dài thêm một dòng cho mỗi thanh.
        let mark = was.map(|was| slider.written(was));
        let mark = mark.map(|was| say!(" AI đã kéo từ {was}.", " AI: was {was}.").to_string()).unwrap_or_default();
        let start = slider.help().len();
        let help = StyledText::new(format!("{}{mark}", slider.help()))
            .with_highlights([(start..start + mark.len(), HighlightStyle::color(colour(WAX).into()))]);
        div()
            .child(
                div()
                    .flex()
                    .justify_between()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(slider.name())
                    .child(div().steady_digits().child(written.clone())),
            )
            .child(
                div()
                    .id(SharedString::from(format!("slider-{}", slider.id())))
                    .test_support()
                    .key_context("Slider")
                    .role(Role::Slider)
                    .aria_label(slider.name())
                    .aria_description(slider.help())
                    .aria_value(written)
                    .aria_numeric_value(value.into())
                    .aria_min_numeric_value(low.into())
                    .aria_max_numeric_value(high.into())
                    .relative()
                    .mt_1()
                    .h(px(24.))
                    .rounded(px(4.))
                    .when(disabled, |this| this.opacity(0.4))
                    .when(!disabled, |this| {
                        this.focusable()
                            .tab_index(0)
                            .cursor(CursorStyle::PointingHand)
                            .focus_visible(|s| ring(s, PANEL))
                            .on_action(cx.listener(move |this, _: &crate::commands::SliderDown, _, cx| {
                                this.nudge(slider, -1., cx)
                            }))
                            .on_action(
                                cx.listener(move |this, _: &crate::commands::SliderUp, _, cx| {
                                    this.nudge(slider, 1., cx)
                                }),
                            )
                            .on_key_up(cx.listener(|this, _, _, _| this.moving = None))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, event: &gpui_kit::MouseDownEvent, _, cx| {
                                    if event.click_count == 2 {
                                        this.moving = None;
                                        this.slide(slider, slider.default(), cx);
                                        return this.let_go(cx);
                                    }
                                    let Some(bounds) = spots.borrow().get(&slider).copied() else { return };
                                    this.dragging = Some(slider);
                                    this.moving = None;
                                    this.slide(slider, low + (high - low) * part_at(event.position.x, bounds), cx);
                                }),
                            )
                    })
                    .child(place)
                    .child(track)
                    .a11y_disabled(disabled),
            )
            .child(div().caption().text_color(colour(QUIET)).child(help))
    }
}

fn paint_track(bounds: Bounds<Pixels>, at: f32, was: Option<f32>, knob: u32, window: &mut Window) {
    let room = bounds.size.width - px(2. * KNOB);
    let x = |part: f32| bounds.left() + px(KNOB) + room * part;
    let middle = bounds.center().y;
    let rail = Bounds::new(point(bounds.left(), middle - px(1.5)), size(bounds.size.width, px(3.)));
    window.paint_quad(fill(rail, colour(TRACK)).corner_radii(px(1.5)));
    if let Some(was) = was {
        wax_stroke(x(was), x(at), middle, window);
    }
    let round = |centre: Pixels, radius: f32, hue| {
        let corner = point(centre - px(radius), middle - px(radius));
        fill(Bounds::new(corner, size(px(2. * radius), px(2. * radius))), hue).corner_radii(px(radius))
    };
    window.paint_quad(round(x(at), KNOB + 1., gpui_kit::rgba(0x00000060)));
    window.paint_quad(round(x(at), KNOB, colour(knob)));
}

fn arrow(open: bool) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds: Bounds<Pixels>, _, window, _| {
            let points = if open { [(3., 6.), (8., 11.), (13., 6.)] } else { [(6., 3.), (11., 8.), (6., 13.)] };
            let place = |(x, y): (f32, f32)| bounds.origin + point(px(x), px(y));
            let mut path = PathBuilder::stroke(px(2.));
            path.move_to(place(points[0]));
            path.line_to(place(points[1]));
            path.line_to(place(points[2]));
            if let Ok(path) = path.build() {
                window.paint_path(path, colour(INK));
            }
        },
    )
    .size(px(16.))
}
