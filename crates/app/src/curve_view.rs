//! Nhóm "Đường cong": bấm để thêm điểm, kéo điểm, bấm đúp để bỏ.

use std::{cell::Cell, rc::Rc};

use gpui_kit::{
    AnyElement, Bounds, Context, CursorStyle, FontWeight, MouseButton, MouseMoveEvent, MouseUpEvent, PathBuilder,
    Pixels, Point, Role, Window, base::TestSupportExt as _, canvas, div, fill, point, prelude::*, px, size,
};
use mau_phim_core::{
    curves::{APART, Curves, MOST, Points, at, straight},
    lang::tr,
};

use crate::{controls::link, sliders::choice, theme::*, workspace::Workspace};

/// Bấm cách một điểm chừng này vẫn là nắm điểm đó.
const REACH: f32 = 14.;
const HEIGHT: f32 = 190.;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Channel {
    #[default]
    All,
    Red,
    Green,
    Blue,
}

impl Channel {
    const EACH: [(&'static str, Self); 4] = [
        ("channel-all", Self::All),
        ("channel-red", Self::Red),
        ("channel-green", Self::Green),
        ("channel-blue", Self::Blue),
    ];

    fn name(self) -> &'static str {
        match self {
            Self::All => tr("Sáng tối", "Light"),
            Self::Red => tr("Đỏ", "Red"),
            Self::Green => tr("Lục", "Green"),
            Self::Blue => tr("Lam", "Blue"),
        }
    }

    fn hue(self) -> u32 {
        match self {
            Self::All => INK,
            Self::Red => 0xff7b72,
            Self::Green => 0x7bd88f,
            Self::Blue => 0x79b0ff,
        }
    }

    fn of(self, curves: &Curves) -> &Points {
        match self {
            Self::All => &curves.all,
            Self::Red => &curves.red,
            Self::Green => &curves.green,
            Self::Blue => &curves.blue,
        }
    }

    fn of_mut(self, curves: &mut Curves) -> &mut Points {
        match self {
            Self::All => &mut curves.all,
            Self::Red => &mut curves.red,
            Self::Green => &mut curves.green,
            Self::Blue => &mut curves.blue,
        }
    }
}

#[derive(Default)]
pub struct CurveState {
    channel: Channel,
    /// Điểm chọn gần nhất, cho phím mũi tên.
    point: Option<usize>,
    dragging: bool,
    /// Đang trong một lần kéo, nên không tạo thêm bước hoàn tác.
    moving: bool,
    spot: Rc<Cell<Option<Bounds<Pixels>>>>,
}

impl CurveState {
    /// Sang ảnh khác thì điểm đang chọn không còn nghĩa.
    pub fn forget(&mut self) {
        (self.point, self.dragging, self.moving) = (None, false, false);
    }
}

fn place(bounds: Bounds<Pixels>, [x, y]: [f32; 2]) -> Point<Pixels> {
    bounds.origin + point(bounds.size.width * x, bounds.size.height * (1. - y))
}

fn value(bounds: Bounds<Pixels>, at: Point<Pixels>) -> [f32; 2] {
    let x = f32::from(at.x - bounds.left()) / f32::from(bounds.size.width).max(1.);
    let y = 1. - f32::from(at.y - bounds.top()) / f32::from(bounds.size.height).max(1.);
    [x.clamp(0., 1.), y.clamp(0., 1.)]
}

fn paint(bounds: Bounds<Pixels>, points: &Points, chosen: Option<usize>, hue: u32, window: &mut Window) {
    window.paint_quad(fill(bounds, colour(WELL)).corner_radii(px(4.)));
    let grid = colour(RAISED);
    for part in [0.25, 0.5, 0.75] {
        let at = place(bounds, [part, part]);
        window.paint_quad(fill(Bounds::new(point(at.x, bounds.top()), size(px(1.), bounds.size.height)), grid));
        window.paint_quad(fill(Bounds::new(point(bounds.left(), at.y), size(bounds.size.width, px(1.))), grid));
    }
    let mut line = |path: &mut dyn Iterator<Item = [f32; 2]>, width: f32, hue: u32| {
        let mut builder = PathBuilder::stroke(px(width));
        if let Some(first) = path.next() {
            builder.move_to(place(bounds, first));
        }
        for each in path {
            builder.line_to(place(bounds, each));
        }
        if let Ok(path) = builder.build() {
            window.paint_path(path, colour(hue));
        }
    };
    line(&mut [[0., 0.], [1., 1.]].into_iter(), 1., LINE);
    line(
        &mut (0..=96).map(|step| {
            let x = step as f32 / 96.;
            [x, at(points, x).clamp(0., 1.)]
        }),
        2.,
        hue,
    );
    let shown = if points.is_empty() { &straight() } else { points };
    for (i, each) in shown.iter().enumerate() {
        let centre = place(bounds, *each);
        let mut round = |radius: f32, hue: u32| {
            let corner = centre - point(px(radius), px(radius));
            let side = px(2. * radius);
            window.paint_quad(fill(Bounds::new(corner, size(side, side)), colour(hue)).corner_radii(px(radius)));
        };
        round(7., WELL);
        round(5., if chosen == Some(i) { WAX } else { hue });
    }
}

impl Workspace {
    fn curve_points(&self) -> Points {
        let curves = self.params().curves;
        let points = self.curve.channel.of(&curves);
        if points.is_empty() { straight() } else { points.clone() }
    }

    fn set_curve(&mut self, points: Points, cx: &mut Context<Self>) {
        let (same, channel) = (self.curve.moving, self.curve.channel);
        let mut changed = false;
        self.stop_glide();
        self.edit(cx, true, |history| {
            let mut params = history.now().clone();
            *channel.of_mut(&mut params.curves) = points;
            let params = params.in_range();
            changed = params != *history.now();
            if changed {
                history.change(params, same);
            }
            changed
        });
        self.curve.moving |= changed;
        cx.notify();
    }

    fn press_curve(&mut self, event: &gpui_kit::MouseDownEvent, cx: &mut Context<Self>) {
        let Some(bounds) = self.curve.spot.get() else { return };
        let mut points = self.curve_points();
        let far = |each: &[f32; 2]| {
            let gap = place(bounds, *each) - event.position;
            f32::from(gap.x).hypot(f32::from(gap.y))
        };
        let near = (0..points.len()).min_by(|a, b| far(&points[*a]).total_cmp(&far(&points[*b])));
        let near = near.filter(|i| far(&points[*i]) <= REACH);
        self.curve.moving = false;
        if event.click_count >= 2 {
            if let Some(i) = near {
                // Hai đầu thì về chỗ cũ, các điểm khác thì bỏ.
                if i == 0 {
                    points[0] = [0., 0.];
                } else if i == points.len() - 1 {
                    points[i] = [1., 1.];
                } else {
                    points.remove(i);
                }
                self.curve.point = None;
                self.set_curve(points, cx);
            }
            return self.drop_curve(cx);
        }
        let to = value(bounds, event.position);
        let chosen = match near {
            Some(i) => i,
            None => {
                let close = points.iter().position(|each| (each[0] - to[0]).abs() < APART);
                match close {
                    Some(i) => i,
                    None if points.len() < MOST => {
                        let i = points.iter().position(|each| each[0] > to[0]).unwrap_or(points.len());
                        points.insert(i, to);
                        self.set_curve(points, cx);
                        i
                    }
                    None => return,
                }
            }
        };
        self.curve.point = Some(chosen);
        self.curve.dragging = true;
        cx.notify();
    }

    fn move_point(&mut self, to: [f32; 2], cx: &mut Context<Self>) {
        let mut points = self.curve_points();
        let Some(i) = self.curve.point.filter(|i| *i < points.len()) else { return };
        // Không vượt qua hai điểm bên cạnh.
        let low = if i == 0 { 0. } else { points[i - 1][0] + APART };
        let high = points.get(i + 1).map_or(1., |next| next[0] - APART);
        points[i] = [to[0].max(low).min(high), to[1].clamp(0., 1.)];
        self.set_curve(points, cx);
    }

    fn nudge_point(&mut self, by: f32, cx: &mut Context<Self>) {
        let points = self.curve_points();
        let Some(now) = self.curve.point.and_then(|i| points.get(i)).copied() else {
            // Chưa chọn điểm nào thì bắt đầu từ điểm giữa.
            let mut points = points;
            let middle = at(&points, 0.5);
            let i = points.iter().position(|each| each[0] > 0.5 - APART).unwrap_or(points.len() - 1);
            if (points[i][0] - 0.5).abs() >= APART && points.len() < MOST {
                points.insert(i, [0.5, (middle + by).clamp(0., 1.)]);
                self.set_curve(points, cx);
            }
            self.curve.point = Some(i);
            return cx.notify();
        };
        self.move_point([now[0], now[1] + by], cx);
    }

    fn drop_curve(&mut self, cx: &mut Context<Self>) {
        self.curve.dragging = false;
        self.curve.moving = false;
        cx.notify();
    }

    pub fn render_curve(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let curves = self.params().curves;
        let channel = self.curve.channel;
        let points = channel.of(&curves).clone();
        let channels = Channel::EACH.map(|(id, each)| {
            let changed = !each.of(&curves).is_empty();
            choice(
                id,
                each.name(),
                each == channel,
                changed.then_some(each.hue()),
                cx.listener(move |this, _, _, cx| {
                    this.curve.channel = each;
                    this.curve.point = None;
                    cx.notify();
                }),
            )
        });
        let (view, spot) = (cx.entity(), self.curve.spot.clone());
        let (chosen, dragging, shown) = (self.curve.point, self.curve.dragging, points.clone());
        let graph = canvas(
            move |bounds, _, _| spot.set(Some(bounds)),
            move |bounds, _, window, _| {
                paint(bounds, &shown, chosen, channel.hue(), window);
                if !dragging {
                    return;
                }
                let mover = view.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                    if phase.capture() {
                        mover.update(cx, |this, cx| match event.pressed_button {
                            Some(MouseButton::Left) => this.move_point(value(bounds, event.position), cx),
                            _ => this.drop_curve(cx),
                        });
                    }
                });
                window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
                    if phase.capture() {
                        view.update(cx, |this, cx| this.drop_curve(cx));
                    }
                });
            },
        )
        .size_full();
        let ready = self.is_open();
        let area = div()
            .id("curve")
            .test_support()
            .key_context("Slider")
            .role(Role::Slider)
            .aria_label(tr("Đường cong", "Curve"))
            .aria_description(tr("Mũi tên nâng hoặc hạ điểm đang chọn", "Arrow keys raise or lower the chosen point"))
            .h(px(HEIGHT))
            .rounded(px(4.))
            .when(!ready, |this| this.opacity(0.4))
            .when(ready, |this| {
                this.focusable()
                    .tab_index(0)
                    .cursor(CursorStyle::Crosshair)
                    .focus_visible(|s| ring(s, PANEL))
                    .on_action(cx.listener(|this, _: &crate::commands::SliderDown, _, cx| this.nudge_point(-0.01, cx)))
                    .on_action(cx.listener(|this, _: &crate::commands::SliderUp, _, cx| this.nudge_point(0.01, cx)))
                    .on_key_up(cx.listener(|this, _, _, _| this.curve.moving = false))
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, event, _, cx| this.press_curve(event, cx)))
            })
            .child(graph);
        let ends = div()
            .flex()
            .justify_between()
            .caption()
            .text_color(colour(QUIET))
            .child(tr("Vùng tối", "Shadows"))
            .child(tr("Vùng sáng", "Highlights"));
        let help = match channel {
            Channel::All => tr(
                "Bấm vào đường để thêm điểm. Kéo lên thì chỗ đó sáng hơn, kéo xuống thì tối hơn. Bấm đúp để bỏ điểm.",
                "Click the line to add a point. Drag up for lighter, down for darker. Double-click a point to remove it.",
            ),
            _ => tr(
                "Kéo lên để thêm màu này, kéo xuống để bớt. Bấm đúp để bỏ điểm.",
                "Drag up for more of this colour, down for less. Double-click a point to remove it.",
            ),
        };
        let mut parts = vec![
            div().flex().gap_1().font_weight(FontWeight::SEMIBOLD).children(channels).into_any_element(),
            div().flex().flex_col().gap_1().child(area).child(ends).into_any_element(),
            div().caption().text_color(colour(QUIET)).child(help).into_any_element(),
        ];
        if !points.is_empty() {
            let clear = cx.listener(|this, _, _, cx| {
                this.curve.point = None;
                this.curve.moving = false;
                this.set_curve(Points::new(), cx);
                this.drop_curve(cx);
            });
            let label = tr("Kéo thẳng lại", "Make it straight again");
            parts.push(link("straighten-curve", label, clear).into_any_element());
        }
        parts
    }
}
