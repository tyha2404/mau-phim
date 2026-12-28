//! Chỉnh từng vùng: nhóm trong bảng, và hình kéo được trên ảnh.

use gpui_kit::{
    AnyElement, Bounds, ContentMask, Context, CursorStyle, FontWeight, Hitbox, HitboxBehavior, IntoElement,
    MouseButton, PathBuilder, Pixels, Point, Window, base::TestSupportExt as _, div, fill, point, prelude::*, px, size,
};
use mau_phim_core::{
    areas::{Area, MOST, Near, Shape},
    crop::Map,
    edits::Params,
    lang::tr,
    say,
};

use crate::{
    controls::{Look, button, link},
    notices::Kind,
    params::Slider,
    sliders::{Fold, choice, fold},
    theme::*,
    workspace::{Workspace, work},
};

/// Bấm cách chấm hoặc vòng chừng này vẫn là nắm nó.
const REACH: f32 = 14.;
const KNOB: f32 = 7.;

/// Việc có sẵn, gọi bằng điều người dùng muốn.
#[derive(Clone, Copy)]
enum Aim {
    Sky,
    Spot,
    Around,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Part {
    Whole,
    From,
    To,
    Ring,
}

pub struct AreaGrip {
    part: Part,
    from: Point<Pixels>,
    shape: Shape,
    /// Lần kéo này đã thành một bước trong lịch sử.
    moved: bool,
}

/// Vùng đang chọn và chỗ của nó trên ảnh, đủ để vẽ.
#[derive(Clone, Copy)]
pub struct Overlay {
    shape: Shape,
    map: Map,
}

fn between(a: Point<Pixels>, b: Point<Pixels>) -> f32 {
    f32::from(a.x - b.x).hypot(f32::from(a.y - b.y))
}

impl Overlay {
    fn place(&self, at: [f32; 2], image: Bounds<Pixels>) -> Point<Pixels> {
        let [x, y] = self.map.shown(at);
        image.origin + point(image.size.width * x, image.size.height * y)
    }

    fn radius(&self, radius: f32, image: Bounds<Pixels>) -> f32 {
        radius / self.map.width() * f32::from(image.size.width)
    }

    fn part_at(&self, at: Point<Pixels>, image: Bounds<Pixels>) -> Option<Part> {
        match self.shape {
            Shape::Fade { from, to } => {
                let (from, to) = (self.place(from, image), self.place(to, image));
                if between(at, from) <= REACH {
                    return Some(Part::From);
                }
                if between(at, to) <= REACH {
                    return Some(Part::To);
                }
                let (line, away) = (to - from, at - from);
                let dot = |a: Point<Pixels>, b: Point<Pixels>| {
                    f32::from(a.x) * f32::from(b.x) + f32::from(a.y) * f32::from(b.y)
                };
                let along = (dot(away, line) / dot(line, line).max(1.)).clamp(0., 1.);
                (between(at, from + point(line.x * along, line.y * along)) <= REACH).then_some(Part::Whole)
            }
            Shape::Round { centre, radius, .. } => {
                let away = between(at, self.place(centre, image)) - self.radius(radius, image);
                if away.abs() <= REACH { Some(Part::Ring) } else { (away < 0.).then_some(Part::Whole) }
            }
        }
    }

    /// Các chấm để nắm: chấm vàng ở phía đổi nhiều nhất.
    fn knobs(&self, image: Bounds<Pixels>) -> Vec<Point<Pixels>> {
        match self.shape {
            Shape::Fade { from, to } => vec![self.place(from, image), self.place(to, image)],
            Shape::Round { centre, radius, .. } => {
                let (centre, radius) = (self.place(centre, image), px(self.radius(radius, image)));
                let none = px(0.);
                // Chấm trên vòng nằm ở phía còn thấy được.
                let sides = [point(radius, none), point(none, radius), point(-radius, none), point(none, -radius)];
                let ring = sides.into_iter().map(|side| centre + side).find(|at| image.contains(at));
                [Some(centre), ring].into_iter().flatten().collect()
            }
        }
    }

    pub fn cursors(&self, image: Bounds<Pixels>, window: &mut Window) -> Vec<Hitbox> {
        let side = px(2. * REACH);
        let around = |at: Point<Pixels>| Bounds::new(at - point(px(REACH), px(REACH)), size(side, side));
        self.knobs(image).into_iter().map(|at| window.insert_hitbox(around(at), HitboxBehavior::Normal)).collect()
    }

    pub fn paint(&self, image: Bounds<Pixels>, hitboxes: &[Hitbox], window: &mut Window) {
        window.with_content_mask(Some(ContentMask { bounds: image }), |window| {
            // Nét tối nằm dưới nét sáng, để thấy được trên cả trời trắng lẫn đất đen.
            let mut line = |points: &[Point<Pixels>], width: f32| {
                for (width, hue) in [(width + 2., gpui_kit::rgba(0x0e0e0e99)), (width, colour(INK))] {
                    let mut path = PathBuilder::stroke(px(width));
                    path.move_to(points[0]);
                    points[1..].iter().for_each(|at| path.line_to(*at));
                    if let Ok(path) = path.build() {
                        window.paint_path(path, hue);
                    }
                }
            };
            match self.shape {
                Shape::Fade { from, to } => {
                    let (from, to) = (self.place(from, image), self.place(to, image));
                    let long = between(from, to).max(1.);
                    let reach = 2. * (f32::from(image.size.width) + f32::from(image.size.height)) / long;
                    let side = point(-(to.y - from.y) * reach, (to.x - from.x) * reach);
                    line(&[from - side, from + side], 2.);
                    line(&[to - side, to + side], 1.);
                    line(&[from, to], 1.);
                }
                Shape::Round { centre, radius, .. } => {
                    let (centre, radius) = (self.place(centre, image), self.radius(radius, image));
                    let ring: Vec<_> = (0..=96)
                        .map(|i| (i as f32 / 96. * std::f32::consts::TAU).sin_cos())
                        .map(|(sin, cos)| centre + point(px(radius * cos), px(radius * sin)))
                        .collect();
                    line(&ring, 2.);
                }
            }
            let most = matches!(self.shape, Shape::Round { outside: true, .. }) as usize;
            for (i, at) in self.knobs(image).into_iter().enumerate() {
                let mut dot = |radius: f32, hue| {
                    let bounds =
                        Bounds::new(at - point(px(radius), px(radius)), size(px(2. * radius), px(2. * radius)));
                    window.paint_quad(fill(bounds, hue).corner_radii(px(radius)));
                };
                dot(KNOB + 2., colour(FILM));
                dot(KNOB, colour(if i == most { WAX } else { INK }));
            }
        });
        for hitbox in hitboxes {
            window.set_cursor_style(CursorStyle::OpenHand, hitbox);
        }
    }
}

fn area_name(shape: &Shape) -> &'static str {
    match shape {
        Shape::Fade { .. } => tr("Dải chuyển", "Gradient"),
        Shape::Round { outside: false, .. } => tr("Trong vòng", "Inside circle"),
        Shape::Round { .. } => tr("Ngoài vòng", "Outside circle"),
    }
}

fn area_help(shape: &Shape) -> &'static str {
    match shape {
        Shape::Fade { .. } => tr(
            "Kéo hai chấm trên ảnh. Phía chấm vàng đổi nhiều nhất, qua chấm trắng thì giữ nguyên.",
            "Drag the two dots on the photo. The yellow side changes most; past the white dot nothing changes.",
        ),
        Shape::Round { outside: false, .. } => tr(
            "Kéo bên trong vòng để dời, kéo vòng để đổi cỡ. Bên ngoài vòng giữ nguyên.",
            "Drag inside the circle to move it, or its edge to resize. Outside it nothing changes.",
        ),
        Shape::Round { .. } => tr(
            "Kéo bên trong vòng để dời, kéo vòng để đổi cỡ. Giữa vòng giữ nguyên.",
            "Drag inside the circle to move it, or its edge to resize. Its middle does not change.",
        ),
    }
}

impl Workspace {
    fn area_map(&self) -> Option<Map> {
        let info = self.info.as_ref()?;
        Some(Map::new(&self.params().crop, info.width, info.height))
    }

    /// Vùng đang chọn. Xoá hay hoàn tác có thể làm danh sách ngắn đi.
    fn area_at(&self, params: &Params) -> Option<usize> {
        Some(self.area.min(params.areas.len().checked_sub(1)?))
    }

    /// Hình trên ảnh, chỉ khi người dùng đang chỉnh vùng.
    pub fn area_overlay(&self) -> Option<Overlay> {
        let busy =
            self.sampling || self.cropping.is_some() || self.versus.is_some() || self.is_zoomed() || self.comparing;
        if busy || !self.is_unfolded(Fold::Areas) {
            return None;
        }
        let params = self.params();
        Some(Overlay { shape: params.areas[self.area_at(&params)?].shape, map: self.area_map()? })
    }

    fn add_area(&mut self, aim: Aim, cx: &mut Context<Self>) {
        let Some(map) = self.area_map() else { return };
        let mut params = self.params();
        if params.areas.len() >= MOST {
            return;
        }
        let short = map.width().min(map.height());
        let round = |down: f32, part: f32, outside| Shape::Round {
            centre: map.source(0.5, down),
            radius: short * part,
            outside,
        };
        let (shape, exposure, temperature, saturation) = match aim {
            Aim::Sky => (Shape::Fade { from: map.source(0.5, 0.1), to: map.source(0.5, 0.55) }, -0.8, -10., 20.),
            Aim::Spot => (round(0.42, 0.32, false), 0.7, 0., 0.),
            Aim::Around => (round(0.5, 0.72, true), -0.9, 0., 0.),
        };
        params.areas.push(Area { shape, exposure, temperature, saturation, only: None });
        self.sampling = false;
        self.area = params.areas.len() - 1;
        self.moving = None;
        self.change(params, cx);
    }

    fn change_area(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut Vec<Area>, usize)) {
        let mut params = self.params();
        let Some(at) = self.area_at(&params) else { return };
        change(&mut params.areas, at);
        self.moving = None;
        self.change(params, cx);
    }

    /// Bấm vào ảnh lúc này là chọn màu cho vùng.
    pub fn is_sampling(&self) -> bool {
        let busy = self.cropping.is_some() || self.versus.is_some() || self.comparing;
        self.sampling
            && !busy
            && self.is_open()
            && self.is_unfolded(Fold::Areas)
            && self.area_at(&self.params()).is_some()
    }

    fn wait_for_colour(&mut self, on: bool, cx: &mut Context<Self>) {
        self.sampling = on;
        cx.notify();
    }

    /// Vùng đang chọn chỉ đổi màu ở chỗ vừa bấm.
    pub fn sample_at(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        let (Some(map), Some(shown), Some(path)) = (self.area_map(), self.zoom.shown.get(), self.current.clone())
        else {
            return;
        };
        let Some([x, y]) = shown.part_at(at) else { return };
        let (service, file, spot) = (self.service.clone(), path.clone(), map.source(x, y));
        self.sampling = false;
        cx.spawn(async move |this, cx| {
            let result = work(cx, move || service.colour_at(&file, spot)).await;
            this.update(cx, |this, cx| {
                if this.current.as_ref() != Some(&path) {
                    return;
                }
                match result {
                    Ok(colour) => this.change_area(cx, |areas, at| {
                        let spread = areas[at].only.map_or(Near::SPREAD, |only| only.spread);
                        areas[at].only = Some(Near { colour, spread });
                    }),
                    Err(error) => this.say("areas", Kind::Error, error.message, cx),
                }
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    /// Màu mà vùng đi theo: nút chọn, hoặc màu đã chọn cùng thanh và hai việc còn lại.
    fn render_only(&self, now: usize, params: &Params, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if self.is_sampling() {
            let help = tr(
                "Bấm vào màu muốn đổi trên ảnh, ví dụ bầu trời.",
                "Click the colour to change on the photo, such as the sky.",
            );
            return vec![
                div().id("area-sampling").test_support().child(help).into_any_element(),
                div()
                    .flex()
                    .child(link(
                        "area-sample-stop",
                        tr("Thôi", "Cancel"),
                        cx.listener(|this, _, _, cx| this.wait_for_colour(false, cx)),
                    ))
                    .into_any_element(),
            ];
        }
        let Some(only) = params.areas[now].only else {
            let name = tr("Chỉ đổi màu tôi chọn", "Only a colour I pick");
            return vec![
                button(
                    "area-sample",
                    name,
                    Look::Plain,
                    !self.is_open(),
                    None,
                    cx.listener(|this, _, _, cx| this.wait_for_colour(true, cx)),
                )
                .into_any_element(),
            ];
        };
        let hue = only.colour.map(|v| (mau_phim_core::develop::encode(v * v) * 255.) as u32);
        let swatch = div()
            .flex()
            .items_center()
            .gap_2()
            .child(
                div()
                    .size(px(20.))
                    .flex_none()
                    .rounded(px(4.))
                    .border_1()
                    .border_color(colour(LINE))
                    .bg(gpui_kit::rgb(hue[0] << 16 | hue[1] << 8 | hue[2])),
            )
            .child(div().min_w_0().truncate().child(tr("Chỉ đổi màu này trong vùng", "Only this colour in the area")));
        let slider = Slider::Area(now as u8, 3);
        let all = cx.listener(|this, _, _, cx| this.change_area(cx, |areas, at| areas[at].only = None));
        vec![
            swatch.into_any_element(),
            self.render_slider(slider, slider.get(params), None, !self.is_open(), cx).into_any_element(),
            div()
                .flex()
                .justify_between()
                .gap_3()
                .child(link(
                    "area-sample",
                    tr("Chọn màu khác", "Pick another colour"),
                    cx.listener(|this, _, _, cx| this.wait_for_colour(true, cx)),
                ))
                .child(link("area-all", tr("Đổi mọi màu", "Change every colour"), all))
                .into_any_element(),
        ]
    }

    pub fn grab_area(&mut self, at: Point<Pixels>) {
        let (Some(overlay), Some(shown)) = (self.area_overlay(), self.zoom.shown.get()) else { return };
        let part = overlay.part_at(at, shown.image).filter(|_| shown.image.contains(&at));
        self.area_grip = part.map(|part| AreaGrip { part, from: at, shape: overlay.shape, moved: false });
    }

    /// Trả về `true` khi con trỏ đang kéo một vùng.
    pub fn drag_area(&mut self, event: &gpui_kit::MouseMoveEvent, cx: &mut Context<Self>) -> bool {
        let Some(AreaGrip { part, from, shape, moved }) = &self.area_grip else { return false };
        let (part, from, shape, moved) = (*part, *from, *shape, *moved);
        let (Some(map), Some(shown)) = (self.area_map(), self.zoom.shown.get()) else { return true };
        if event.pressed_button != Some(MouseButton::Left) {
            self.area_grip = None;
            return true;
        }
        let image = shown.image;
        let by = [
            f32::from(event.position.x - from.x) / f32::from(image.size.width),
            f32::from(event.position.y - from.y) / f32::from(image.size.height),
        ];
        // Các điểm đi cùng nhau và không ra khỏi ảnh, để lúc nào cũng nắm lại được.
        let shift = |points: &[[f32; 2]]| {
            let shown: Vec<_> = points.iter().map(|at| map.shown(*at)).collect();
            let by = [0, 1].map(|i| {
                let low = shown.iter().map(|at| at[i]).fold(f32::MAX, f32::min);
                let high = shown.iter().map(|at| at[i]).fold(f32::MIN, f32::max);
                by[i].clamp(-low.max(0.), (1. - high).max(0.))
            });
            shown.iter().map(|at| map.source(at[0] + by[0], at[1] + by[1])).collect::<Vec<_>>()
        };
        let next = match shape {
            Shape::Fade { from, to } => {
                let (from, to) = match part {
                    Part::From => (shift(&[from])[0], to),
                    Part::To => (from, shift(&[to])[0]),
                    _ => {
                        let both = shift(&[from, to]);
                        (both[0], both[1])
                    }
                };
                Shape::Fade { from, to }
            }
            Shape::Round { centre, radius, outside } if part == Part::Ring => {
                let middle = Overlay { shape, map }.place(centre, image);
                let grown = (between(event.position, middle) - between(from, middle)) / f32::from(image.size.width);
                Shape::Round { centre, radius: (radius + grown * map.width()).clamp(0.02, 2.), outside }
            }
            Shape::Round { centre, radius, outside } => Shape::Round { centre: shift(&[centre])[0], radius, outside },
        };
        let mut params = self.params();
        let Some(at) = self.area_at(&params) else { return true };
        params.areas[at].shape = next;
        let params = params.in_range();
        if params == self.params() {
            return true;
        }
        self.edit(cx, true, |history| {
            history.change(params, moved);
            true
        });
        if let Some(grip) = &mut self.area_grip {
            grip.moved = true;
        }
        true
    }

    pub fn render_areas(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let params = self.params();
        let open = self.is_unfolded(Fold::Areas);
        let count = params.areas.len();
        let note = (count > 0).then(|| {
            let en = if count == 1 { "area" } else { "areas" };
            (say!("{count} vùng", "{count} {en}").to_string(), QUIET)
        });
        let flip = cx.listener(|this, _, _, cx| this.flip_fold(Fold::Areas, cx));
        let mut parts: Vec<AnyElement> = Vec::new();
        if open {
            let full = count >= MOST;
            let adds = [
                ("area-sky", tr("Trời đậm hơn", "Richer sky"), Aim::Sky),
                ("area-spot", tr("Làm sáng một chỗ", "Brighten a spot"), Aim::Spot),
                ("area-around", tr("Tối xung quanh", "Darken around"), Aim::Around),
            ];
            let off = !self.is_open() || full;
            let adds = adds.map(|(id, name, aim)| {
                button(id, name, Look::Plain, off, None, cx.listener(move |this, _, _, cx| this.add_area(aim, cx)))
            });
            let text = if full {
                say!(
                    "Đã đủ {MOST} vùng. Xoá bớt một vùng để thêm vùng khác.",
                    "That is all {MOST} areas. Delete one to add another."
                )
                .to_string()
            } else {
                tr("Chỉ đổi một phần ảnh, phần còn lại giữ nguyên.", "Change one part of the photo and leave the rest.")
                    .into()
            };
            parts.push(div().id("areas-help").test_support().text_color(colour(QUIET)).child(text).into_any_element());
            parts.push(div().flex().flex_col().gap_2().children(adds).into_any_element());
        }
        if open && let Some(now) = self.area_at(&params) {
            const IDS: [&str; MOST] = ["area-1", "area-2", "area-3", "area-4", "area-5", "area-6"];
            let shape = params.areas[now].shape;
            if count > 1 {
                let list = params.areas.iter().enumerate().map(|(i, area)| {
                    let label = format!("{}. {}", i + 1, area_name(&area.shape));
                    let pick = cx.listener(move |this, _, _, cx| {
                        this.area = i;
                        this.sampling = false;
                        this.moving = None;
                        cx.notify();
                    });
                    div().flex().child(choice(IDS[i], label, i == now, None, pick))
                });
                parts.push(div().flex().flex_col().gap_2().children(list).into_any_element());
            }
            parts.push(
                div()
                    .child(div().font_weight(FontWeight::SEMIBOLD).child(area_name(&shape)))
                    .child(div().caption().text_color(colour(QUIET)).child(area_help(&shape)))
                    .into_any_element(),
            );
            // Đứng trước các thanh, vì nó quyết định thứ gì sẽ đổi.
            parts.extend(self.render_only(now, &params, cx));
            parts.extend((0..3).map(|part| {
                let slider = Slider::Area(now as u8, part);
                self.render_slider(slider, slider.get(&params), None, !self.is_open(), cx).into_any_element()
            }));
            let invert = cx.listener(|this, _, _, cx| {
                this.change_area(cx, |areas, at| areas[at].shape = areas[at].shape.inverted())
            });
            let delete = cx.listener(|this, _, _, cx| {
                this.change_area(cx, |areas, at| {
                    areas.remove(at);
                })
            });
            parts.push(
                div()
                    .flex()
                    .justify_between()
                    .gap_3()
                    .child(link("area-invert", tr("Đảo vùng", "Swap sides"), invert))
                    .child(link("area-delete", tr("Xoá vùng này", "Delete this area"), delete))
                    .into_any_element(),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(fold("areas", tr("Từng vùng", "Parts of the photo"), open, note, flip))
            .children(parts)
    }
}

#[cfg(test)]
impl Workspace {
    /// Các chấm của vùng đang hiện trên ảnh.
    pub fn area_knobs(&self) -> Option<Vec<Point<Pixels>>> {
        Some(self.area_overlay()?.knobs(self.zoom.shown.get()?.image))
    }
}
