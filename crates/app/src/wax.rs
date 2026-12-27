//! Nét bút sáp vẽ tay, từ các đường SVG của DESIGN.md.

use std::time::Duration;

use gpui_kit::{
    Animation, AnimationExt as _, Bounds, ElementId, IntoElement, ParentElement as _, PathBuilder, Pixels, Styled as _,
    Window, canvas, div, point, px,
};

use crate::theme::{WAX, colour};

type At = (f32, f32);

/// Vòng chưa khép kín, trong khung 108×100.
const CIRCLE: (At, [[At; 3]; 4]) = (
    (20., 12.),
    [
        [(60., 0.), (104., 14.), (102., 48.)],
        [(100., 82.), (66., 100.), (34., 92.)],
        [(2., 84.), (0., 60.), (8., 34.)],
        [(16., 8.), (40., 6.), (74., 10.)],
    ],
);
const STEPS: usize = 24;

/// Các điểm trên phần đầu của vòng; `drawn` từ 0 tới 1.
fn circle(drawn: f32) -> Vec<At> {
    let (mut from, curves) = CIRCLE;
    let mut points = vec![from];
    for [a, b, to] in curves {
        for step in 1..=STEPS {
            let t = step as f32 / STEPS as f32;
            let u = 1. - t;
            let mix = |p: f32, q: f32, r: f32, s: f32| {
                u * u * u * p + 3. * u * u * t * q + 3. * u * t * t * r + t * t * t * s
            };
            points.push((mix(from.0, a.0, b.0, to.0), mix(from.1, a.1, b.1, to.1)));
        }
        from = to;
    }
    let keep = (points.len() as f32 * drawn.clamp(0., 1.)).ceil() as usize;
    points.truncate(keep.max(2));
    points
}

fn stroke(points: Vec<At>, frame: (f32, f32), width: f32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds: Bounds<Pixels>, _, window, _| {
            let place = |(x, y): At| {
                bounds.origin + point(bounds.size.width * (x / frame.0), bounds.size.height * (y / frame.1))
            };
            let mut path = PathBuilder::stroke(px(width));
            path.move_to(place(points[0]));
            for each in &points[1..] {
                path.line_to(place(*each));
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, colour(WAX));
            }
        },
    )
    .size_full()
}

/// Vòng bút sáp quanh ảnh đang mở, tự vẽ ra. Phần tử cha phải là `relative`.
/// Khi máy bật Giảm chuyển động, GPUI hiện ngay vòng đã vẽ xong.
pub fn wax_circle(id: impl Into<ElementId>) -> impl IntoElement {
    let ease = |t: f32| 1. - (1. - t).powi(4);
    div().absolute().left(px(-6.)).right(px(-6.)).top(px(-8.)).bottom(px(-8.)).with_animation(
        id,
        Animation::new(Duration::from_millis(550)).with_easing(ease),
        |frame, drawn| frame.child(stroke(circle(drawn), (108., 100.), 4.)),
    )
}

/// Vệt bút sáp từ chỗ cũ tới chỗ AI kéo; vạch chéo là chỗ cũ.
pub fn wax_stroke(from: Pixels, to: Pixels, middle: Pixels, window: &mut Window) {
    let mut line = PathBuilder::stroke(px(5.));
    let (start, end) = (from.min(to), from.max(to));
    let along = |part: f32, dy: f32| point(start + (end - start) * part, middle + px(dy));
    line.move_to(along(0., 1.));
    line.cubic_bezier_to(along(0.52, 0.), along(0.18, -2.), along(0.34, 2.5));
    line.cubic_bezier_to(along(1., 0.5), along(0.7, -2.), along(0.84, -1.5));
    let mut tick = PathBuilder::stroke(px(2.5));
    tick.move_to(point(from + px(1.5), middle - px(8.)));
    tick.curve_to(point(from - px(1.5), middle + px(8.)), point(from + px(0.5), middle));
    for path in [line, tick].into_iter().filter_map(|path| path.build().ok()) {
        window.paint_path(path, colour(WAX));
    }
}

/// Nhịp mờ tỏ nhẹ cho chỗ đang chờ. Máy bật Giảm chuyển động thì đứng yên.
pub fn pulse(id: impl Into<ElementId>, waiting: gpui_kit::Div) -> impl IntoElement {
    waiting.with_animation(id, Animation::new(Duration::from_millis(1400)).repeat(), |waiting, at| {
        waiting.opacity(1. - 0.45 * (at * std::f32::consts::PI).sin())
    })
}
