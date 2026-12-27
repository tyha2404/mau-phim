//! Chế độ cắt: khung trên ảnh, và bảng việc bên phải.

use std::sync::Arc;

use gpui_kit::{
    AnyElement, Bounds, Context, CursorStyle, FontWeight, Hitbox, HitboxBehavior, MouseButton, Pixels, Point,
    RenderImage, Role, Window, base::TestSupportExt as _, div, fill, point, prelude::*, px, size,
};
use mau_phim_core::{
    crop::{Crop, SMALLEST},
    edits::Params,
    lang::tr,
};

use crate::{
    controls::{Look, button, link},
    params::Slider,
    theme::*,
    workspace::{Workspace, drop_later},
};

/// Bấm cách mép khung chừng này vẫn là nắm mép.
const REACH: f32 = 14.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ratio {
    Free,
    Original,
    /// Cạnh dài và cạnh ngắn; chiều dọc hay ngang theo `Cropping::upright`.
    Of(u8, u8),
}

const RATIOS: [(&str, Ratio); 6] = [
    ("ratio-free", Ratio::Free),
    ("ratio-original", Ratio::Original),
    ("ratio-1-1", Ratio::Of(1, 1)),
    ("ratio-5-4", Ratio::Of(5, 4)),
    ("ratio-3-2", Ratio::Of(3, 2)),
    ("ratio-16-9", Ratio::Of(16, 9)),
];

/// Phần khung đang được nắm: −1 là mép trái hoặc trên, 1 là mép phải hoặc dưới, 0 là không.
type Side = (i8, i8);

struct Grip {
    side: Side,
    from: Point<Pixels>,
    crop: Crop,
}

pub struct Cropping {
    /// Khung đang thấy; chỉ vào bản chỉnh khi người dùng bấm Xong.
    pub crop: Crop,
    /// Khung người dùng chọn, trước khi bị thu lại vì nghiêng.
    chosen: Crop,
    ratio: Ratio,
    upright: bool,
    grip: Option<Grip>,
    pub picture: Option<Arc<RenderImage>>,
}

/// Chỗ của khung trên màn hình.
fn on_screen(crop: Crop, image: Bounds<Pixels>) -> Bounds<Pixels> {
    let origin = image.origin + point(image.size.width * crop.x, image.size.height * crop.y);
    Bounds::new(origin, size(image.size.width * crop.width, image.size.height * crop.height))
}

fn side_at(at: Point<Pixels>, frame: Bounds<Pixels>) -> Option<Side> {
    let near = |at: Pixels, low: Pixels, high: Pixels| -> Option<i8> {
        let (from_low, from_high) = (f32::from(at - low), f32::from(at - high));
        if from_low < -REACH || from_high > REACH {
            None
        } else if from_low.abs() <= REACH && from_low.abs() <= from_high.abs() {
            Some(-1)
        } else {
            Some((from_high.abs() <= REACH) as i8)
        }
    };
    Some((near(at.x, frame.left(), frame.right())?, near(at.y, frame.top(), frame.bottom())?))
}

/// Con trỏ nói trước kéo ở đó thì chuyện gì xảy ra.
pub fn cursors(
    crop: Crop,
    image: Bounds<Pixels>,
    view: Bounds<Pixels>,
    window: &mut Window,
) -> Vec<(Hitbox, CursorStyle)> {
    let frame = on_screen(crop, image);
    let mut found = vec![(window.insert_hitbox(frame, HitboxBehavior::Normal), CursorStyle::OpenHand)];
    let long = px(2. * REACH);
    let half = point(px(REACH), px(REACH));
    for x in [-1i8, 0, 1] {
        for y in [-1i8, 0, 1] {
            let style = match (x, y) {
                (0, 0) => continue,
                (0, _) => CursorStyle::ResizeUpDown,
                (_, 0) => CursorStyle::ResizeLeftRight,
                (x, y) if x == y => CursorStyle::ResizeUpLeftDownRight,
                _ => CursorStyle::ResizeUpRightDownLeft,
            };
            let place = |side: i8, low: Pixels, high: Pixels, whole: Pixels| match side {
                -1 => (low, long),
                0 => (low + px(2. * REACH), (whole - px(2. * REACH)).max(px(0.))),
                _ => (high, long),
            };
            let (left, width) = place(x, frame.left(), frame.right(), frame.size.width);
            let (top, height) = place(y, frame.top(), frame.bottom(), frame.size.height);
            let bounds = Bounds::new(point(left, top) - half, size(width, height)).intersect(&view);
            found.push((window.insert_hitbox(bounds, HitboxBehavior::Normal), style));
        }
    }
    found
}

pub fn paint_frame(crop: Crop, image: Bounds<Pixels>, grips: &[(Hitbox, CursorStyle)], window: &mut Window) {
    let frame = on_screen(crop, image);
    let shade = gpui_kit::rgba(0x0e0e0eb8);
    let mut quad = |left: Pixels, top: Pixels, right: Pixels, bottom: Pixels, hue: gpui_kit::Rgba| {
        if right > left && bottom > top {
            window.paint_quad(fill(Bounds::from_corners(point(left, top), point(right, bottom)), hue));
        }
    };
    // Phần sẽ bị cắt thì tối đi.
    quad(image.left(), image.top(), image.right(), frame.top(), shade);
    quad(image.left(), frame.bottom(), image.right(), image.bottom(), shade);
    quad(image.left(), frame.top(), frame.left(), frame.bottom(), shade);
    quad(frame.right(), frame.top(), image.right(), frame.bottom(), shade);
    let thin = gpui_kit::rgba(0xf2f2f280);
    for part in [1. / 3., 2. / 3.] {
        let (x, y) = (frame.left() + frame.size.width * part, frame.top() + frame.size.height * part);
        quad(x, frame.top(), x + px(1.), frame.bottom(), thin);
        quad(frame.left(), y, frame.right(), y + px(1.), thin);
    }
    let line = colour(INK);
    quad(frame.left(), frame.top(), frame.right(), frame.top() + px(1.), line);
    quad(frame.left(), frame.bottom() - px(1.), frame.right(), frame.bottom(), line);
    quad(frame.left(), frame.top(), frame.left() + px(1.), frame.bottom(), line);
    quad(frame.right() - px(1.), frame.top(), frame.right(), frame.bottom(), line);
    // Bốn góc đậm để thấy chỗ nắm.
    let (thick, arm) = (px(4.), px(20.).min(frame.size.width / 2.).min(frame.size.height / 2.));
    for right in [false, true] {
        for bottom in [false, true] {
            let x = if right { frame.right() - arm } else { frame.left() };
            let y = if bottom { frame.bottom() - thick } else { frame.top() };
            quad(x, y, x + arm, y + thick, colour(WAX));
            let x = if right { frame.right() - thick } else { frame.left() };
            let y = if bottom { frame.bottom() - arm } else { frame.top() };
            quad(x, y, x + thick, y + arm, colour(WAX));
        }
    }
    for (hitbox, style) in grips {
        window.set_cursor_style(*style, hitbox);
    }
}

/// Đi từ `from` (đang hợp lệ) về phía `to` xa nhất có thể.
fn as_far(from: Crop, to: Crop, holds: impl Fn(&Crop) -> bool) -> Crop {
    if holds(&to) {
        return to;
    }
    let between = |t: f32| {
        let mix = |a: f32, b: f32| a + (b - a) * t;
        Crop {
            x: mix(from.x, to.x),
            y: mix(from.y, to.y),
            width: mix(from.width, to.width),
            height: mix(from.height, to.height),
            ..from
        }
    };
    let (mut low, mut high) = (0., 1.);
    for _ in 0..16 {
        let middle = (low + high) / 2.;
        if holds(&between(middle)) { low = middle } else { high = middle }
    }
    between(low)
}

impl Workspace {
    fn file_size(&self) -> (usize, usize) {
        self.info.as_ref().map_or((1, 1), |info| (info.width, info.height))
    }

    pub fn start_crop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.is_open() || self.cropping.is_some() {
            return;
        }
        self.compare(false, cx);
        self.leave_zoom(cx);
        let crop = self.params().crop;
        let (width, height) = self.file_size();
        let (w, h) = crop.size(width, height);
        self.cropping =
            Some(Cropping { crop, chosen: crop, ratio: Ratio::Free, upright: h > w, grip: None, picture: None });
        self.focus_photo(window, cx);
        self.redraw(cx);
        cx.notify();
    }

    /// Nhận khung đang thấy. Không ở chế độ cắt thì không làm gì.
    pub fn finish_crop(&mut self, cx: &mut Context<Self>) {
        let Some(cropping) = self.leave_crop(cx) else { return };
        let mut crop = cropping.crop.in_range();
        if crop.angle == 0. && crop.width > 0.9995 && crop.height > 0.9995 {
            crop = Crop { turns: crop.turns, flip: crop.flip, ..Crop::default() };
        }
        let params = Params { crop, ..self.params() };
        if params == self.params() {
            return self.redraw(cx);
        }
        self.change(params, cx);
    }

    pub fn cancel_crop(&mut self, cx: &mut Context<Self>) {
        if self.leave_crop(cx).is_some() {
            self.redraw(cx);
        }
    }

    fn leave_crop(&mut self, cx: &mut Context<Self>) -> Option<Cropping> {
        let mut cropping = self.cropping.take()?;
        if let Some(picture) = cropping.picture.take() {
            drop_later(picture, cx);
        }
        self.dragging = None;
        cx.notify();
        Some(cropping)
    }

    /// Đặt khung do người dùng chọn, rồi thu lại nếu ảnh đang nghiêng.
    fn choose_crop(&mut self, chosen: Crop, cx: &mut Context<Self>) {
        let (width, height) = self.file_size();
        let Some(cropping) = &mut self.cropping else { return };
        let old = cropping.crop;
        cropping.chosen = chosen;
        cropping.crop = chosen.fitted(width, height);
        // Đổi khung thì ảnh phía sau vẫn vậy.
        if (old.angle, old.turns, old.flip) != (chosen.angle, chosen.turns, chosen.flip) {
            self.redraw(cx);
        }
        cx.notify();
    }

    pub fn straighten(&mut self, angle: f32, cx: &mut Context<Self>) {
        let Some(cropping) = &self.cropping else { return };
        let mut params = Params { crop: cropping.chosen, ..Params::default() };
        Slider::Angle.set(&mut params, angle);
        self.choose_crop(params.crop, cx);
    }

    pub fn turn(&mut self, clockwise: bool, cx: &mut Context<Self>) {
        if !self.is_open() {
            return;
        }
        let Some(cropping) = &mut self.cropping else {
            let params = self.params();
            return self.change(Params { crop: params.crop.turned(clockwise), ..params }, cx);
        };
        cropping.upright = !cropping.upright;
        let chosen = cropping.chosen.turned(clockwise);
        self.choose_crop(chosen, cx);
    }

    fn flip(&mut self, cx: &mut Context<Self>) {
        let Some(cropping) = &self.cropping else { return };
        self.choose_crop(cropping.chosen.flipped(), cx);
    }

    fn uncrop(&mut self, cx: &mut Context<Self>) {
        let (width, height) = self.file_size();
        let Some(cropping) = &mut self.cropping else { return };
        cropping.ratio = Ratio::Free;
        cropping.upright = height > width;
        self.choose_crop(Crop::default(), cx);
    }

    /// Rộng chia cao theo điểm ảnh; `None` là tự do.
    fn wanted_ratio(&self) -> Option<f32> {
        let cropping = self.cropping.as_ref()?;
        let (width, height) = self.file_size();
        let (w, h) = cropping.crop.frame(width, height);
        let long = match cropping.ratio {
            Ratio::Free => return None,
            Ratio::Original => w.max(h) as f32 / w.min(h) as f32,
            Ratio::Of(long, short) => long as f32 / short as f32,
        };
        Some(if cropping.upright { 1. / long } else { long })
    }

    /// Khung lớn nhất có tỉ lệ đang chọn, quanh tâm hiện tại.
    fn pick_ratio(&mut self, ratio: Ratio, upright: bool, cx: &mut Context<Self>) {
        let (width, height) = self.file_size();
        let Some(cropping) = &mut self.cropping else { return };
        cropping.ratio = ratio;
        cropping.upright = upright;
        let now = cropping.chosen;
        let Some(wanted) = self.wanted_ratio() else { return cx.notify() };
        let (w, h) = now.frame(width, height);
        // Tỉ lệ theo phần của khung, vì khung tính bằng 0..1 mỗi chiều.
        let shape = wanted * h as f32 / w as f32;
        let (wide, tall) = if shape > 1. { (1., 1. / shape) } else { (shape, 1.) };
        let keep = |centre: f32, side: f32| (centre - side / 2.).clamp(0., 1. - side);
        let (x, y) = (keep(now.x + now.width / 2., wide), keep(now.y + now.height / 2., tall));
        self.choose_crop(Crop { x, y, width: wide, height: tall, ..now }, cx);
    }

    pub fn grab_crop(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(shown) = self.zoom.shown.get() else { return };
        let Some(cropping) = &mut self.cropping else { return };
        if let Some(side) = side_at(at, on_screen(cropping.crop, shown.image)) {
            cropping.grip = Some(Grip { side, from: at, crop: cropping.crop });
            cx.notify();
        }
    }

    pub fn drop_crop_grip(&mut self, cx: &mut Context<Self>) {
        if self.cropping.as_mut().is_some_and(|cropping| cropping.grip.take().is_some()) {
            cx.notify();
        }
    }

    /// Trả về `true` khi con trỏ đang kéo khung.
    pub fn drag_crop(&mut self, event: &gpui_kit::MouseMoveEvent, cx: &mut Context<Self>) -> bool {
        let Some(Grip { side: (across, down), from, crop }) = self.cropping.as_ref().and_then(|c| c.grip.as_ref())
        else {
            return false;
        };
        let (across, down, from, start) = (*across, *down, *from, *crop);
        if event.pressed_button != Some(MouseButton::Left) {
            self.drop_crop_grip(cx);
            return true;
        }
        let Some(shown) = self.zoom.shown.get() else { return true };
        let (width, height) = self.file_size();
        let (w, h) = start.frame(width, height);
        let dx = f32::from(event.position.x - from.x) / f32::from(shown.image.size.width);
        let dy = f32::from(event.position.y - from.y) / f32::from(shown.image.size.height);
        let holds = |crop: &Crop| crop.is_inside(width, height);

        let next = if (across, down) == (0, 0) {
            // Mỗi chiều đi riêng, để chạm một mép vẫn trượt dọc theo mép đó.
            let moved = as_far(start, Crop { x: start.x + dx, ..start }, holds);
            as_far(moved, Crop { y: start.y + dy, ..moved }, holds)
        } else {
            let least = |whole: usize, now: f32| (SMALLEST / whole as f32).min(now);
            let (least_w, least_h) = (least(w, start.width), least(h, start.height));
            let mut wide = (start.width + dx * across as f32).max(least_w);
            let mut tall = (start.height + dy * down as f32).max(least_h);
            let ratio = self.wanted_ratio().map(|ratio| ratio * h as f32 / w as f32);
            if let Some(shape) = ratio {
                // Theo chiều bị kéo nhiều hơn; kéo một cạnh thì chiều kia theo cạnh đó.
                if down == 0 || (across != 0 && wide / start.width > tall / start.height) {
                    tall = wide / shape;
                } else {
                    wide = tall * shape;
                }
                let grow = (least_w / wide).max(least_h / tall).max(1.);
                (wide, tall) = (wide * grow, tall * grow);
            }
            // Mép đối diện đứng yên; cạnh không được nắm thì nở đều hai bên.
            let edge = |side: i8, from: f32, was: f32, now: f32| match side {
                -1 => from + was - now,
                0 => from + (was - now) / 2.,
                _ => from,
            };
            let to = Crop {
                x: edge(across, start.x, start.width, wide),
                y: edge(down, start.y, start.height, tall),
                width: wide,
                height: tall,
                ..start
            };
            if ratio.is_some() {
                as_far(start, to, holds)
            } else {
                let moved = as_far(start, Crop { x: to.x, width: to.width, ..start }, holds);
                as_far(moved, Crop { y: to.y, height: to.height, ..moved }, holds)
            }
        };
        if let Some(cropping) = &mut self.cropping {
            cropping.crop = next;
            cropping.chosen = next;
        }
        cx.notify();
        true
    }

    pub fn render_crop_button(&self, cx: &mut Context<Self>) -> impl IntoElement {
        button(
            "start-crop",
            tr("Cắt", "Crop"),
            Look::Plain,
            !self.is_open(),
            Some(crate::commands::tip(&crate::commands::StartCrop)),
            cx.listener(|this, _, window, cx| this.start_crop(window, cx)),
        )
    }

    pub fn render_crop_panel(&self, wide: bool, cx: &mut Context<Self>) -> Option<AnyElement> {
        let cropping = self.cropping.as_ref()?;
        let pad = px(if wide { 24. } else { 16. });
        let upright = cropping.upright;
        let choices = RATIOS.map(|(id, ratio)| {
            let label = match ratio {
                Ratio::Free => tr("Tự do", "Free").to_string(),
                Ratio::Original => tr("Như gốc", "Original").to_string(),
                Ratio::Of(long, short) if upright => format!("{short}:{long}"),
                Ratio::Of(long, short) => format!("{long}:{short}"),
            };
            let chosen = cropping.ratio == ratio;
            div().w(gpui_kit::relative(0.31)).flex().flex_col().child(
                div()
                    .id(id)
                    .test_support()
                    .key_context("Button")
                    .role(Role::RadioButton)
                    .aria_label(label.clone())
                    .aria_toggled(if chosen { gpui_kit::Toggled::True } else { gpui_kit::Toggled::False })
                    .focusable()
                    .tab_index(0)
                    .focus_visible(|s| ring(s, PANEL))
                    .min_h(px(36.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(6.))
                    .border_1()
                    .border_color(colour(if chosen { WAX } else { LINE }))
                    .text_color(colour(if chosen { WAX } else { INK }))
                    .font_weight(FontWeight::SEMIBOLD)
                    .hover(|s| s.bg(colour(RAISED)))
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| this.pick_ratio(ratio, upright, cx))),
            )
        });
        let ratio = cropping.ratio;
        let turnable = !matches!(ratio, Ratio::Free | Ratio::Of(1, 1));
        let angle = cropping.chosen.angle;
        let straight = self.render_slider(Slider::Angle, angle, None, false, cx).into_any_element();
        let plain = |id, label, run: fn(&mut Self, &mut Context<Self>)| {
            div().flex_1().min_w_0().flex().flex_col().child(button(
                id,
                label,
                Look::Plain,
                false,
                None,
                cx.listener(move |this, _, _, cx| run(this, cx)),
            ))
        };
        let steps = div()
            .flex()
            .gap_2()
            .child(plain("turn-left", tr("Xoay trái", "Left"), |this, cx| this.turn(false, cx)))
            .child(plain("turn-right", tr("Xoay phải", "Right"), |this, cx| this.turn(true, cx)));
        let body = div()
            .id("panel")
            .test_support()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p(pad)
            .flex()
            .flex_col()
            .gap_5()
            .child(div().child(div().headline(wide).child(tr("Cắt và xoay", "Crop and rotate"))).child(
                div().mt_1().text_color(colour(QUIET)).child(tr(
                    "Kéo góc, cạnh hoặc cả khung trên ảnh. Phần bị cắt vẫn còn, lúc nào cũng lấy lại được.",
                    "Drag a corner, an edge or the whole frame. What you crop is kept, so you can bring it back.",
                )),
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(div().font_weight(FontWeight::SEMIBOLD).child(tr("Tỉ lệ khung", "Frame shape")))
                    .child(div().flex().flex_wrap().gap_2().children(choices))
                    .when(turnable, |this| {
                        let label = if upright {
                            tr("Đổi sang khung ngang", "Switch to landscape")
                        } else {
                            tr("Đổi sang khung dọc", "Switch to portrait")
                        };
                        this.child(link(
                            "turn-ratio",
                            label,
                            cx.listener(move |this, _, _, cx| this.pick_ratio(ratio, !upright, cx)),
                        ))
                    }),
            )
            .child(straight)
            .child(steps)
            .child(div().flex().flex_col().child(plain("flip", tr("Lật ngang", "Flip sideways"), Self::flip)))
            .when(!cropping.crop.is_none(), |this| {
                let whole = cx.listener(|this, _, _, cx| this.uncrop(cx));
                this.child(link("uncrop", tr("Lấy lại cả ảnh", "Bring back the whole photo"), whole))
            });
        let bar = div()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap_2()
            .border_t_1()
            .border_color(colour(RAISED))
            .px(pad)
            .py_4()
            .child(button(
                "cancel-crop",
                tr("Bỏ", "Cancel"),
                Look::Plain,
                false,
                Some(tr("Bỏ Esc", "Cancel Esc").into()),
                cx.listener(|this, _, _, cx| this.cancel_crop(cx)),
            ))
            .child(button(
                "finish-crop",
                tr("Xong", "Done"),
                Look::Main,
                false,
                Some(tr("Xong ↩", "Done ↩").into()),
                cx.listener(|this, _, _, cx| this.finish_crop(cx)),
            ));
        Some(
            div()
                .flex()
                .flex_col()
                .flex_shrink_0()
                .h_full()
                .w(px(if wide { 330. } else { 264. }))
                .bg(colour(PANEL))
                .child(body)
                .child(bar)
                .into_any_element(),
        )
    }
}

#[cfg(test)]
impl Workspace {
    pub fn crop_frame(&self) -> Option<Bounds<Pixels>> {
        Some(on_screen(self.cropping.as_ref()?.crop, self.zoom.shown.get()?.image))
    }
}
