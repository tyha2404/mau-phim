//! Xoá vết: nhóm trong bảng, vòng đánh dấu và việc bấm trên ảnh.

use gpui_kit::{
    AnyElement, Bounds, ContentMask, Context, IntoElement, PathBuilder, Pixels, Point, Window,
    base::TestSupportExt as _, div, point, prelude::*, px,
};
use mau_phim_core::{
    crop::Map,
    heal::{MOST, Spot},
    lang::{both, tr},
    say,
};

use crate::{
    controls::link,
    notices::Kind,
    sliders::{Fold, choice, fold},
    theme::*,
    workspace::{Workspace, work},
};

/// Nhỏ, vừa, lớn: bán kính theo cạnh dài của ảnh gốc.
const SIZES: [f32; 3] = [0.005, 0.012, 0.025];

pub struct Heal {
    size: usize,
    /// Chỗ vừa nhấn chuột, để phân biệt bấm với kéo ảnh.
    press: Option<Point<Pixels>>,
    /// Đã thử bao nhiêu chỗ lấy mẫu cho vết cuối.
    tried: usize,
}

impl Default for Heal {
    fn default() -> Self {
        Self { size: 1, press: None, tried: 0 }
    }
}

/// Các vòng cần vẽ trên ảnh.
pub struct Rings {
    map: Map,
    spots: Vec<Spot>,
    next: f32,
}

impl Rings {
    pub fn paint(&self, image: Bounds<Pixels>, view: Bounds<Pixels>, window: &mut Window) {
        let mouse = window.mouse_position();
        let size = |radius: f32| radius / self.map.width() * f32::from(image.size.width);
        window.with_content_mask(Some(ContentMask { bounds: image.intersect(&view) }), |window| {
            let mut ring = |centre: Point<Pixels>, radius: f32, hue: u32| {
                // Nét tối nằm dưới nét sáng, để thấy được trên mọi nền.
                for (width, hue) in [(3., gpui_kit::rgba(0x0e0e0e80)), (1.5, colour(hue))] {
                    let mut path = PathBuilder::stroke(px(width));
                    for i in 0..=40 {
                        let (sin, cos) = (i as f32 / 40. * std::f32::consts::TAU).sin_cos();
                        let at = centre + point(px(radius * cos), px(radius * sin));
                        if i == 0 { path.move_to(at) } else { path.line_to(at) }
                    }
                    if let Ok(path) = path.build() {
                        window.paint_path(path, hue);
                    }
                }
            };
            for spot in &self.spots {
                let [x, y] = self.map.shown(spot.centre);
                let centre = image.origin + point(image.size.width * x, image.size.height * y);
                ring(centre, size(spot.radius).max(3.), QUIET);
            }
            if image.contains(&mouse) && view.contains(&mouse) {
                ring(mouse, size(self.next).max(3.), INK);
            }
        });
    }
}

impl Workspace {
    /// Bấm vào ảnh lúc này là xoá vết.
    pub fn is_healing(&self) -> bool {
        self.is_unfolded(Fold::Spots)
            && self.is_open()
            && self.cropping.is_none()
            && self.versus.is_none()
            && !self.comparing
    }

    fn heal_map(&self) -> Option<Map> {
        let info = self.info.as_ref()?;
        Some(Map::new(&self.params().crop, info.width, info.height))
    }

    pub fn heal_rings(&self) -> Option<Rings> {
        let map = self.is_healing().then(|| self.heal_map()).flatten()?;
        Some(Rings { map, spots: self.params().spots, next: SIZES[self.heal.size] })
    }

    pub fn press_heal(&mut self, at: Point<Pixels>) {
        self.heal.press = Some(at);
    }

    /// Bấm xong ở `at`. Kéo ảnh rồi thả thì không tính là bấm.
    pub fn heal_at(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        let far = |from: Point<Pixels>| f32::from(at.x - from.x).hypot(f32::from(at.y - from.y));
        if self.heal.press.take().is_some_and(|from| far(from) > 4.) {
            return;
        }
        let (Some(map), Some(shown), Some(path)) = (self.heal_map(), self.zoom.shown.get(), self.current.clone())
        else {
            return;
        };
        let image = shown.image;
        if !image.contains(&at) {
            return;
        }
        let centre = map.source(
            f32::from(at.x - image.origin.x) / f32::from(image.size.width),
            f32::from(at.y - image.origin.y) / f32::from(image.size.height),
        );
        let mut params = self.params();
        // Vết nhỏ vẫn phải bấm trúng được, nên vòng nào cũng rộng ít nhất vài điểm trên màn hình.
        let least = 5. / f32::from(image.size.width) * map.width();
        let over =
            |spot: &Spot| (spot.centre[0] - centre[0]).hypot(spot.centre[1] - centre[1]) <= spot.radius.max(least);
        if let Some(at) = params.spots.iter().rposition(over) {
            params.spots.remove(at);
            self.heal.tried = 0;
            return self.change(params, cx);
        }
        if params.spots.len() >= MOST {
            let text = say!(
                "Mỗi ảnh xoá được {MOST} vết. Bấm vào một vòng để bỏ bớt.",
                "Each photo can have {MOST} spots removed. Click a ring to bring one back."
            );
            return self.say("heal", Kind::Error, text, cx);
        }
        let radius = SIZES[self.heal.size];
        self.find_patch(path, Spot { centre, radius, from: centre }, params.spots, 0, cx);
    }

    fn heal_elsewhere(&mut self, cx: &mut Context<Self>) {
        let (Some(path), mut others) = (self.current.clone(), self.params().spots) else { return };
        let Some(last) = others.pop() else { return };
        self.find_patch(path, last, others, self.heal.tried + 1, cx);
    }

    /// Tìm chỗ lấp cho `spot` rồi đặt nó sau `others`.
    fn find_patch(
        &mut self,
        path: std::path::PathBuf,
        spot: Spot,
        others: Vec<Spot>,
        skip: usize,
        cx: &mut Context<Self>,
    ) {
        let before = self.params().spots;
        let service = self.service.clone();
        cx.spawn(async move |this, cx| {
            let (file, known) = (path.clone(), others.clone());
            let result = work(cx, move || service.find_patch(&file, spot.centre, spot.radius, &known, skip)).await;
            this.update(cx, |this, cx| {
                // Đã sang ảnh khác, hoặc danh sách vết vừa đổi thì thôi.
                if this.current.as_ref() != Some(&path) || this.params().spots != before {
                    return;
                }
                match result {
                    Ok(Some(from)) => {
                        this.heal.tried = skip;
                        let mut spots = others;
                        spots.push(Spot { from, ..spot });
                        this.change(mau_phim_core::edits::Params { spots, ..this.params() }, cx);
                    }
                    Ok(None) => {
                        let text = both(
                            "Quanh đây không có chỗ nào hợp để lấp. Thử cỡ nhỏ hơn.",
                            "Nothing nearby can fill this spot. Try a smaller size.",
                        );
                        this.say("heal", Kind::Error, text, cx);
                    }
                    Err(error) => this.say("heal", Kind::Error, error.message, cx),
                }
            })
            .ok();
        })
        .detach();
    }

    pub fn render_heal(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let open = self.is_unfolded(Fold::Spots);
        let count = self.params().spots.len();
        let note = (count > 0).then(|| {
            let en = if count == 1 { "spot" } else { "spots" };
            (say!("{count} vết", "{count} {en}").to_string(), QUIET)
        });
        let flip = cx.listener(|this, _, _, cx| this.flip_fold(Fold::Spots, cx));
        let mut parts: Vec<AnyElement> = Vec::new();
        if open {
            let sizes = [
                ("heal-small", tr("Nhỏ", "Small")),
                ("heal-medium", tr("Vừa", "Medium")),
                ("heal-large", tr("Lớn", "Large")),
            ];
            let sizes = sizes.into_iter().enumerate().map(|(i, (id, name))| {
                let pick = cx.listener(move |this, _, _, cx| {
                    this.heal.size = i;
                    cx.notify();
                });
                choice(id, name, i == self.heal.size, None, pick)
            });
            let help = tr(
                "Bấm vào mụn, đốm bụi hay vật nhỏ trên ảnh để xoá. Bấm lại vào vòng để lấy lại. Phím Z phóng to để bấm \
                 cho trúng.",
                "Click a blemish, dust or a small object on the photo to remove it. Click its ring to bring it back. \
                 Press Z to zoom in and aim.",
            );
            parts.push(div().id("heal-help").test_support().text_color(colour(QUIET)).child(help).into_any_element());
            parts.push(div().flex().gap_2().children(sizes).into_any_element());
        }
        if open && count > 0 {
            let clear = cx.listener(|this, _, _, cx| {
                this.change(mau_phim_core::edits::Params { spots: Vec::new(), ..this.params() }, cx)
            });
            parts.push(
                div()
                    .flex()
                    .justify_between()
                    .gap_3()
                    .child(link(
                        "heal-again",
                        tr("Lấp bằng chỗ khác", "Fill from elsewhere"),
                        cx.listener(|this, _, _, cx| this.heal_elsewhere(cx)),
                    ))
                    .child(link("heal-clear", tr("Lấy lại hết", "Bring all back"), clear))
                    .into_any_element(),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(fold("heal", tr("Xoá vết", "Remove spots"), open, note, flip))
            .children(parts)
    }
}
