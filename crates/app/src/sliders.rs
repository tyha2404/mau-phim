//! Các thanh kéo: ba thanh cơ bản, còn lại nằm trong "Nâng cao".

use gpui_kit::{
    AnyElement, App, Bounds, ClickEvent, Context, CursorStyle, FontWeight, HighlightStyle, IntoElement, MouseButton,
    MouseMoveEvent, MouseUpEvent, PathBuilder, Pixels, Role, SharedString, StyledText, Toggled, Window,
    base::A11yDisabledExt as _, base::TestSupportExt as _, canvas, component::tooltip::Tooltip, div, fill, point,
    prelude::*, px, size,
};

use crate::{
    params::{ADVANCED, BASIC, DETAIL, Slider, colours},
    theme::*,
    wax::wax_stroke,
    workspace::Workspace,
};
use mau_phim_core::{lang::tr, say};

/// Bán kính núm; núm không ra ngoài hai đầu rãnh.
const KNOB: f32 = 9.;

/// Các nhóm gập trong "Nâng cao".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fold {
    Mixer,
    Curve,
    Detail,
    Light,
    /// Các nhóm này nằm ngoài "Nâng cao".
    Areas,
    Spots,
    Looks,
    Output,
}

/// Hàng bấm để mở hoặc gập một nhóm; `note` nói trong nhóm có gì đã chỉnh.
pub fn fold(
    id: &'static str,
    name: &'static str,
    open: bool,
    note: Option<(String, u32)>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .test_support()
        .key_context("Button")
        .role(Role::Button)
        .aria_label(name)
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
        .child(div().flex_1().child(name))
        .children(note.map(|(text, hue)| div().caption().text_color(colour(hue)).child(text)))
        .on_click(on_click)
}

/// Một trong vài lựa chọn nằm cạnh nhau, chia đều chỗ.
pub fn choice(
    id: &'static str,
    label: impl Into<SharedString>,
    chosen: bool,
    // Chấm nhỏ ở góc: phần này đã được chỉnh.
    mark: Option<u32>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let label = label.into();
    face_choice(id, label.clone(), label, chosen, None, on_click).children(
        mark.map(|hue| div().absolute().top(px(3.)).right(px(3.)).size(px(5.)).rounded_full().bg(colour(hue))),
    )
}

/// Như `choice`, nhưng mặt nút là hình bất kỳ.
pub fn face_choice(
    id: &'static str,
    label: impl Into<SharedString>,
    face: impl IntoElement,
    chosen: bool,
    tip: Option<SharedString>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement + ParentElement {
    let label = label.into();
    div()
        .id(id)
        .test_support()
        .key_context("Button")
        .role(Role::RadioButton)
        .aria_label(label.clone())
        .aria_toggled(if chosen { Toggled::True } else { Toggled::False })
        .focusable()
        .tab_index(0)
        .focus_visible(|s| ring(s, PANEL))
        .relative()
        .flex_1()
        .min_w_0()
        .min_h(px(30.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(10.))
        .bg(gpui_kit::rgba(if chosen { WAX_FACE } else { FACE }))
        .text_color(colour(if chosen { WAX } else { INK }))
        .font_weight(FontWeight::SEMIBOLD)
        .when(!chosen, |this| this.hover(|s| s.bg(gpui_kit::rgba(FACE_OVER))))
        .child(face)
        .when_some(tip, |this, tip| this.tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx)))
        .on_click(on_click)
}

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
        let moved = |sliders: &[Slider]| sliders.iter().filter(|s| s.get(&params) != s.default()).count();
        let mixed: Vec<_> = (0..8).flat_map(|colour| (0..3).map(move |part| Slider::Mix(colour, part))).collect();
        let curves = &params.curves;
        let bent = [&curves.all, &curves.red, &curves.green, &curves.blue].iter().filter(|c| !c.is_empty()).count();
        let (mixed, detail) = (moved(&mixed), moved(&DETAIL));
        let changed = moved(&ADVANCED) + mixed + detail + bent;
        let edited =
            |count: usize| (count > 0).then(|| (say!("đã chỉnh {count}", "{count} changed").to_string(), QUIET));
        let note = if by_ai > 0 {
            Some((say!("AI đã chỉnh {by_ai} thanh", "AI changed {by_ai}").to_string(), WAX))
        } else {
            edited(changed)
        };
        let open = self.advanced;
        let toggle = fold(
            "advanced",
            tr("Nâng cao", "More controls"),
            open,
            note,
            cx.listener(|this, _, _, cx| {
                this.advanced = !this.advanced;
                cx.notify();
            }),
        );
        let mut groups = Vec::new();
        if open {
            for (each, id, name, note) in [
                (Fold::Mixer, "group-mixer", tr("Từng màu", "Single colours"), edited(mixed)),
                (Fold::Curve, "group-curve", tr("Đường cong", "Curve"), edited(bent)),
                (Fold::Detail, "group-detail", tr("Nét và nhiễu", "Detail and noise"), edited(detail)),
                (Fold::Light, "group-light", tr("Biểu đồ", "Histogram"), None),
            ] {
                let unfolded = self.is_unfolded(each);
                let flip = cx.listener(move |this, _, _, cx| this.flip_fold(each, cx));
                let content = match each {
                    _ if !unfolded => Vec::new(),
                    Fold::Mixer => self.render_mixer(cx),
                    Fold::Curve => self.render_curve(cx),
                    Fold::Detail => DETAIL
                        .into_iter()
                        .map(|slider| {
                            self.render_slider(slider, slider.get(&params), None, !ready, cx).into_any_element()
                        })
                        .collect(),
                    Fold::Light => self.render_light(cx),
                    Fold::Areas | Fold::Spots | Fold::Looks | Fold::Output => Vec::new(),
                };
                groups.push(
                    div()
                        .flex()
                        .flex_col()
                        .gap_4()
                        .border_t_1()
                        .border_color(colour(RAISED))
                        .pt_2()
                        .child(fold(id, name, unfolded, note, flip))
                        .children(content),
                );
            }
        }
        div().flex().flex_col().gap_4().children(basic).child(toggle).children(advanced).children(groups)
    }

    pub fn is_unfolded(&self, each: Fold) -> bool {
        self.unfolded.contains(&each)
    }

    pub fn flip_fold(&mut self, each: Fold, cx: &mut Context<Self>) {
        if self.is_unfolded(each) {
            self.unfolded.retain(|other| *other != each);
            self.sampling = false;
        } else {
            // Hai nhóm này cùng dùng chuột trên ảnh, nên mỗi lúc chỉ mở một.
            let rival = match each {
                Fold::Areas => Some(Fold::Spots),
                Fold::Spots => Some(Fold::Areas),
                _ => None,
            };
            self.unfolded.retain(|other| Some(*other) != rival);
            self.unfolded.push(each);
        }
        cx.notify();
    }

    fn render_mixer(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let params = self.params();
        let now = self.mixing;
        let swatches = colours().into_iter().enumerate().map(|(i, (id, name, hue))| {
            let (chosen, changed) = (i == now as usize, params.mixer[i] != [0.; 3]);
            div()
                .id(id)
                .test_support()
                .key_context("Button")
                .role(Role::RadioButton)
                .aria_label(name)
                .aria_toggled(if chosen { Toggled::True } else { Toggled::False })
                .focusable()
                .tab_index(0)
                .focus_visible(|s| ring(s, PANEL))
                .relative()
                .size(px(26.))
                .rounded(px(6.))
                .border_2()
                .border_color(colour(if chosen { INK } else { PANEL }))
                .bg(colour(hue))
                .cursor(CursorStyle::PointingHand)
                .hover(|s| s.opacity(0.85))
                .tooltip(move |window, cx| Tooltip::new(name).build(window, cx))
                // Chấm: màu này đã được chỉnh.
                .when(changed, |this| {
                    this.child(div().absolute().top(px(8.)).left(px(8.)).size(px(6.)).rounded_full().bg(colour(FILM)))
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.mixing = i as u8;
                    this.moving = None;
                    cx.notify();
                }))
        });
        let row = div().flex().justify_between().children(swatches);
        let name = colours()[now as usize].1;
        let mut parts = vec![
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(row)
                .child(div().font_weight(FontWeight::SEMIBOLD).child(name))
                .into_any_element(),
        ];
        let ready = self.is_open();
        parts.extend((0..3).map(|part| {
            let slider = Slider::Mix(now, part);
            self.render_slider(slider, slider.get(&params), None, !ready, cx).into_any_element()
        }));
        parts
    }

    pub fn render_slider(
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
