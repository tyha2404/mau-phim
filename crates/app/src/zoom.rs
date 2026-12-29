//! Đặt ảnh lên màn hình: vừa khung, hoặc phóng tới 400% để soi nét.
//!
//! 100% là một điểm ảnh của file trên một điểm vật lý của màn hình, kể cả Retina.

use std::{cell::Cell, rc::Rc, sync::Arc};

use gpui_kit::{
    Bounds, Context, CursorStyle, IntoElement, MouseButton, Pixels, Point, RenderImage, Role, ScrollDelta, Size,
    Window, base::TestSupportExt as _, canvas, div, point, prelude::*, px, size,
};
use mau_phim_core::edits::Params;
use mau_phim_service::{Detail, PREVIEW};

use crate::{
    crop_view::{cursors, paint_frame},
    photo_view::to_render,
    workspace::{Glimpse, Workspace, drop_later, work},
};
use mau_phim_core::lang::tr;

/// Chỗ của ảnh trên màn hình ở lần vẽ gần nhất.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shown {
    pub image: Bounds<Pixels>,
    pub view: Bounds<Pixels>,
    pub zoomed: bool,
}

impl Shown {
    /// Chỗ này nằm ở đâu trên ảnh, 0..1. `None` khi ở ngoài ảnh.
    pub fn part_at(&self, at: Point<Pixels>) -> Option<[f32; 2]> {
        let image = self.image;
        image.contains(&at).then(|| {
            [
                f32::from(at.x - image.origin.x) / f32::from(image.size.width),
                f32::from(at.y - image.origin.y) / f32::from(image.size.height),
            ]
        })
    }
}

/// 400%.
const CLOSEST: f32 = 4.;
/// Mỗi lần bấm + hoặc −.
const STEP: f32 = 1.25;

#[derive(Default)]
pub struct Zoom {
    /// Điểm của ảnh nằm giữa khung, theo điểm ảnh của file; `None` là vừa khung.
    centre: Option<Point<f32>>,
    /// Số điểm vật lý trên một điểm ảnh của file khi đang phóng; 1 là 100%.
    level: f32,
    /// Bản đủ mọi điểm ảnh, chỉ giữ khi đang phóng.
    pub full: Option<Arc<RenderImage>>,
    pub full_original: Option<Arc<RenderImage>>,
    /// Đang dựng ảnh gốc cỡ đầy đủ.
    fetching: bool,
    pub shown: Rc<Cell<Option<Shown>>>,
    /// Chỗ con trỏ ở lần kéo gần nhất.
    grip: Option<Point<Pixels>>,
}

/// Mép ảnh trên một chiều. `image` và `view` là độ dài, `centre` là điểm muốn ở giữa khung, cùng đơn vị.
fn edge(image: f32, view: f32, centre: f32) -> f32 {
    if image <= view { (view - image) / 2. } else { (view / 2. - centre).clamp(view - image, 0.) }
}

/// `photo` tính bằng điểm ảnh của file; `preview` là bề rộng bản thu nhỏ; `scale` là số điểm vật lý trên một điểm.
/// `at` là điểm ở giữa khung và mức phóng; `None` là vừa khung.
fn place(
    view: Bounds<Pixels>,
    photo: Size<f32>,
    preview: f32,
    scale: f32,
    at: Option<(Point<f32>, f32)>,
) -> Bounds<Pixels> {
    let (width, height) = (f32::from(view.size.width), f32::from(view.size.height));
    let zoom = match at {
        Some((_, level)) => level / scale,
        // Không phóng quá kích thước thật, và không kéo giãn bản thu nhỏ.
        None => (width / photo.width).min(height / photo.height).min(1. / scale).min(preview / photo.width),
    };
    let centre = at.map(|(centre, _)| centre).unwrap_or_default();
    let (w, h) = (photo.width * zoom, photo.height * zoom);
    // Khớp vào điểm vật lý, để điểm ảnh không nằm vắt qua hai điểm của màn hình.
    let snap = |v: f32| px((v * scale).round() / scale);
    let origin = point(
        snap(f32::from(view.origin.x) + edge(w, width, centre.x * zoom)),
        snap(f32::from(view.origin.y) + edge(h, height, centre.y * zoom)),
    );
    Bounds { origin, size: size(px(w), px(h)) }
}

impl Workspace {
    fn photo_size(&self) -> Option<Size<f32>> {
        let info = self.info.as_ref()?;
        let (width, height) = match &self.cropping {
            Some(cropping) => cropping.crop.frame(info.width, info.height),
            None => self.shown_crop.size(info.width, info.height),
        };
        Some(size(width as f32, height as f32))
    }

    pub fn is_zoomed(&self) -> bool {
        self.zoom.centre.is_some()
    }

    /// Bề rộng bản thu nhỏ của ảnh. Bản nháp có thể nhỏ hơn một chút; ảnh không được co giãn theo nó.
    fn preview_width(photo: Size<f32>) -> f32 {
        photo.width * (PREVIEW as f32 / photo.width.max(photo.height)).min(1.)
    }

    fn zoom_at(&self) -> Option<(Point<f32>, f32)> {
        self.zoom.centre.map(|centre| (centre, self.zoom.level))
    }

    /// Phần trăm đang phóng, để ghi trên nhãn.
    pub fn percent(&self) -> u32 {
        (self.zoom.level * 100.).round() as u32
    }

    /// Bản thu nhỏ bị kéo giãn quá nhiều ở mức này, nên phải có đủ mọi điểm ảnh.
    /// Phóng nhẹ thì chưa cần: bản đầy đủ thu lại nhiều lần trên màn hình sẽ bị gai.
    pub fn wants_full(&self) -> bool {
        let Some(photo) = self.photo_size().filter(|_| self.is_zoomed()) else { return false };
        self.zoom.level >= 1. || self.zoom.level * photo.width > 1.5 * Self::preview_width(photo)
    }

    /// Bản chính xác cần dựng lúc này.
    pub fn exact(&self) -> Detail {
        if self.wants_full() { Detail::Full } else { Detail::Preview }
    }

    /// Phóng tới `at` trên màn hình, hoặc giữa ảnh; đang phóng thì thu về.
    pub fn toggle_zoom(&mut self, at: Option<Point<Pixels>>, cx: &mut Context<Self>) {
        let Some(photo) = self.photo_size() else { return };
        self.zoom.grip = None;
        if self.zoom.centre.take().is_none() {
            let spot = at.zip(self.zoom.shown.get()).map(|(at, shown)| {
                let part =
                    |at: Pixels, from: Pixels, long: Pixels| (f32::from(at - from) / f32::from(long)).clamp(0., 1.);
                point(
                    part(at.x, shown.image.origin.x, shown.image.size.width) * photo.width,
                    part(at.y, shown.image.origin.y, shown.image.size.height) * photo.height,
                )
            });
            self.zoom.level = 1.;
            self.zoom.centre = Some(spot.unwrap_or(point(photo.width / 2., photo.height / 2.)));
        }
        // Bản đang có được kéo giãn hoặc thu lại, tới khi bản đúng cỡ dựng xong.
        self.redraw(cx);
        cx.notify();
    }

    /// Phóng thêm `by` lần, giữ nguyên chỗ của ảnh nằm dưới `at`.
    pub fn zoom_by(&mut self, by: f32, at: Point<Pixels>, scale: f32, cx: &mut Context<Self>) {
        let (Some(photo), Some(shown)) = (self.photo_size(), self.zoom.shown.get()) else { return };
        if self.cropping.is_some() || !by.is_finite() || by <= 0. {
            return;
        }
        let (view, preview) = (shown.view, Self::preview_width(photo));
        // Tính từ mức đang giữ chứ không từ lần vẽ trước: một khung hình có thể nhận nhiều sự kiện.
        let image = match self.zoom_at() {
            Some(at) => place(view, photo, preview, scale, Some(at)),
            None => shown.image,
        };
        let now = self.zoom_at().map_or(f32::from(image.size.width) * scale / photo.width, |(_, level)| level);
        let level = (now * by).min(CLOSEST);
        let fit = f32::from(place(view, photo, preview, scale, None).size.width) * scale / photo.width;
        let full = self.wants_full();
        if by < 1. && level <= fit * 1.001 {
            if self.zoom.centre.take().is_none() {
                return;
            }
            self.zoom.grip = None;
        } else {
            let middle = view.center();
            let along = |at: Pixels, from: Pixels, middle: Pixels| {
                f32::from(at - from) * scale / now - f32::from(at - middle) * scale / level
            };
            let centre = point(along(at.x, image.origin.x, middle.x), along(at.y, image.origin.y, middle.y));
            self.zoom.level = level;
            self.zoom.centre = Some(self.kept(centre, photo, view, scale));
        }
        if full != self.wants_full() || self.zoom.centre.is_none() {
            self.redraw(cx);
        }
        cx.notify();
    }

    /// Giữ điểm giữa trong phần đi tới được, để kéo quá mép rồi kéo ngược lại là ảnh đi ngay.
    fn kept(&self, centre: Point<f32>, photo: Size<f32>, view: Bounds<Pixels>, scale: f32) -> Point<f32> {
        let keep = |centre: f32, photo: f32, view: Pixels| {
            let half = (f32::from(view) * scale / self.zoom.level / 2.).min(photo / 2.);
            centre.clamp(half, photo - half)
        };
        point(keep(centre.x, photo.width, view.size.width), keep(centre.y, photo.height, view.size.height))
    }

    /// Nút + và −: phóng quanh giữa khung.
    pub fn zoom_step(&mut self, closer: bool, scale: f32, cx: &mut Context<Self>) {
        let Some(shown) = self.zoom.shown.get() else { return };
        let by = if closer { STEP } else { 1. / STEP };
        self.zoom_by(by, shown.view.center(), scale, cx);
    }

    pub fn is_closest(&self) -> bool {
        self.is_zoomed() && self.zoom.level >= CLOSEST
    }

    fn scroll_photo(&mut self, event: &gpui_kit::ScrollEvent, window: &Window, cx: &mut Context<Self>) {
        let scale = window.scale_factor();
        let zoom = match event.delta {
            // Nấc bánh xe: hệ thống báo số dòng lớn dần khi lăn nhanh.
            ScrollDelta::Lines(by) if by.y != 0. => Some(by.y.signum() * by.y.abs().clamp(1., 3.) * 0.12),
            ScrollDelta::Pixels(by) if event.modifiers.platform => Some(f32::from(by.y) * 0.005),
            _ => None,
        };
        match zoom {
            Some(by) => self.zoom_by(by.exp(), event.position, scale, cx),
            None => self.pan(event.delta.pixel_delta(window.line_height()), scale, cx),
        }
    }

    pub fn leave_zoom(&mut self, cx: &mut Context<Self>) {
        self.zoom.centre = None;
        self.zoom.grip = None;
        self.zoom.fetching = false;
        self.zoom.shown.set(None);
        self.drop_full(cx);
    }

    pub fn drop_full(&mut self, cx: &mut Context<Self>) {
        for image in self.zoom.full.take().into_iter().chain(self.zoom.full_original.take()) {
            drop_later(image, cx);
        }
    }

    fn pan(&mut self, by: Point<Pixels>, scale: f32, cx: &mut Context<Self>) {
        let (Some(centre), Some(photo), Some(shown)) = (self.zoom.centre, self.photo_size(), self.zoom.shown.get())
        else {
            return;
        };
        let from = self.kept(centre, photo, shown.view, scale);
        let step = scale / self.zoom.level;
        let to = point(from.x - f32::from(by.x) * step, from.y - f32::from(by.y) * step);
        self.zoom.centre = Some(self.kept(to, photo, shown.view, scale));
        cx.notify();
    }

    /// Ảnh gốc cỡ đầy đủ chỉ được dựng khi người dùng so sánh lúc đang phóng.
    pub fn want_full_original(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.current.clone() else { return };
        if !self.wants_full() || self.zoom.fetching || self.zoom.full_original.is_some() {
            return;
        }
        self.zoom.fetching = true;
        let (service, round, crop) = (self.service.clone(), self.photo_round, self.params().crop);
        let plain = Params { crop, ..Params::default() };
        cx.spawn(async move |this, cx| {
            let drawn = work(cx, move || Ok(to_render(service.pixels(&path, &plain, Detail::Full)?))).await;
            this.update(cx, |this, cx| {
                if this.photo_round != round {
                    return;
                }
                this.zoom.fetching = false;
                // Lỗi thì vẫn còn bản thu nhỏ để so sánh.
                if let Ok(image) = drawn
                    && this.wants_full()
                    && this.params().crop == crop
                {
                    this.zoom.full_original = Some(image);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// Bản xem nhanh nằm đúng chỗ của ảnh sắp hiện, nên lúc thay không thấy ảnh nhảy.
    pub fn render_glimpse(&self, glimpse: &Glimpse) -> impl IntoElement + use<> {
        let (picture, photo) = (glimpse.image.clone(), size(glimpse.width as f32, glimpse.height as f32));
        let shown = self.zoom.shown.clone();
        let draw = canvas(
            move |view, window, _| {
                let image = place(view, photo, Self::preview_width(photo), window.scale_factor(), None);
                shown.set(Some(Shown { image, view, zoomed: false }));
                image
            },
            move |view, image, window, _| {
                if let Err(error) = window.paint_image(view, image, Default::default(), picture, 0, false) {
                    eprintln!("mau-phim: paint: {error}");
                }
            },
        );
        div()
            .id("glimpse")
            .test_support()
            .role(Role::Image)
            .aria_label(tr("Bản xem nhanh của ảnh", "Quick view of the photo"))
            .size_full()
            .overflow_hidden()
            .child(draw.size_full())
    }

    pub fn render_picture(&self, picture: Arc<RenderImage>, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let photo = self.photo_size().unwrap_or_default();
        let preview = Self::preview_width(photo);
        let cropping = self.cropping.as_ref().map(|cropping| cropping.crop);
        let (centre, shown) = (self.zoom_at(), self.zoom.shown.clone());
        let zoomed = centre.is_some();
        let marks = self.marks_over();
        let area = self.area_overlay();
        let rings = self.heal_rings();
        let healing = rings.is_some();
        let sampling = self.is_sampling();
        let draw = canvas(
            move |view, window, _| {
                let image = place(view, photo, preview, window.scale_factor(), centre);
                shown.set(Some(Shown { image, view, zoomed }));
                let grips = cropping.map(|crop| (crop, cursors(crop, image, view, window)));
                let area = area.map(|area| (area, area.cursors(image, window)));
                (image, grips, area)
            },
            move |view, (image, grips, area), window, _| {
                if let Err(error) = window.paint_image(view, image, Default::default(), picture, 0, false) {
                    eprintln!("mau-phim: paint: {error}");
                }
                if let Some(marks) = marks {
                    window.paint_image(view, image, Default::default(), marks, 0, false).ok();
                }
                if let Some((area, hitboxes)) = area {
                    area.paint(image, &hitboxes, window);
                }
                if let Some(rings) = &rings {
                    rings.paint(image, view, window);
                }
                if let Some((crop, grips)) = grips {
                    paint_frame(crop, image, &grips, window);
                }
            },
        );
        div()
            .id("picture")
            .test_support()
            .role(Role::Image)
            .aria_label(tr("Ảnh đang chỉnh", "Photo being edited"))
            .size_full()
            .overflow_hidden()
            .child(draw.size_full())
            .when(self.cropping.is_some(), |this| {
                this.on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, event: &gpui_kit::MouseDownEvent, _, cx| this.grab_crop(event.position, cx)),
                )
            })
            .when(area.is_some(), |this| {
                this.on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, event: &gpui_kit::MouseDownEvent, _, _| this.grab_area(event.position)),
                )
            })
            .on_click(cx.listener(|this, event: &gpui_kit::ClickEvent, _, cx| {
                if this.is_sampling() {
                    return this.sample_at(event.position(), cx);
                }
                if this.is_healing() {
                    // Lần bấm thứ hai của một cú bấm đúp không được bỏ vết vừa xoá.
                    if event.click_count() == 1 {
                        this.heal_at(event.position(), cx);
                    }
                    return;
                }
                if event.click_count() == 2 && this.cropping.is_none() {
                    this.toggle_zoom(Some(event.position()), cx);
                }
            }))
            .when(zoomed, |this| {
                let gripping = self.zoom.grip.is_some();
                this.cursor(if gripping { CursorStyle::ClosedHand } else { CursorStyle::OpenHand }).on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, event: &gpui_kit::MouseDownEvent, _, cx| {
                        this.zoom.grip = Some(event.position);
                        cx.notify();
                    }),
                )
            })
            .when(self.cropping.is_none(), |this| {
                this.on_scroll(cx.listener(|this, event, window, cx| this.scroll_photo(event, window, cx))).on_pinch(
                    cx.listener(|this, event: &gpui_kit::PinchEvent, window, cx| {
                        this.zoom_by((1. + event.delta).max(0.1), event.position, window.scale_factor(), cx)
                    }),
                )
            })
            .when(sampling, |this| this.cursor(CursorStyle::Crosshair))
            .when(healing, |this| {
                this.cursor(CursorStyle::Crosshair).on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, event: &gpui_kit::MouseDownEvent, _, _| this.press_heal(event.position)),
                )
            })
    }

    /// Chuột đi khi đang giữ ảnh; nghe ở cả cửa sổ để kéo ra ngoài khung vẫn theo.
    pub fn drag_photo(&mut self, event: &gpui_kit::MouseMoveEvent, scale: f32, cx: &mut Context<Self>) {
        if self.drag_crop(event, cx) || self.drag_area(event, cx) {
            return;
        }
        if self.is_healing() {
            // Vòng cho biết cỡ đi theo con trỏ.
            cx.notify();
        }
        let Some(grip) = self.zoom.grip else { return };
        if event.pressed_button != Some(MouseButton::Left) {
            return self.release_photo(cx);
        }
        self.zoom.grip = Some(event.position);
        self.pan(event.position - grip, scale, cx);
    }

    pub fn release_photo(&mut self, cx: &mut Context<Self>) {
        self.drop_crop_grip(cx);
        self.area_grip = None;
        if self.zoom.grip.take().is_some() {
            cx.notify();
        }
    }
}

#[cfg(test)]
impl Workspace {
    pub fn shown(&self) -> Option<Shown> {
        self.zoom.shown.get()
    }
    /// Đang hiện đúng bản đủ mọi điểm ảnh.
    pub fn is_sharp(&self) -> bool {
        let full = if self.comparing { &self.zoom.full_original } else { &self.zoom.full };
        self.is_zoomed() && full.is_some()
    }
    pub fn has_full(&self) -> bool {
        self.zoom.full.is_some() || self.zoom.full_original.is_some()
    }
}
