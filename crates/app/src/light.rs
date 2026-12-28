//! Nhóm "Biểu đồ": phân bố sáng tối, và dấu ở chỗ đã mất chi tiết.

use std::sync::Arc;

use gpui_kit::{
    AnyElement, Bounds, Context, ImageId, PathBuilder, Pixels, RenderImage, Role, Window, base::TestSupportExt as _,
    canvas, div, fill, point, prelude::*, px,
};
use image::{Frame, RgbaImage};
use mau_phim_core::{lang::tr, say};

use crate::{
    commands::{ToggleMarks, tip},
    controls::{Look, button},
    sliders::Fold,
    theme::*,
    tools::Tool,
    workspace::{Workspace, drop_later},
};

const BARS: usize = 64;
/// Đủ để thấy, không cần đọc mọi điểm của ảnh cỡ đầy đủ.
const LONG: usize = 1600;
/// Cả ba màu từ mức này là trắng tinh, và tới mức kia là đen kịt.
const WHITE: u8 = 253;
const BLACK: u8 = 2;
/// Phần ảnh từ chừng này thì đáng nhắc.
const WORTH: f32 = 0.01;

#[derive(Clone)]
pub struct Light {
    source: ImageId,
    /// Chiều cao 0..1 của từng cột, cho đỏ, lục, lam.
    bars: [[f32; BARS]; 3],
    /// Phần của ảnh, 0..1.
    pub white: f32,
    pub black: f32,
    #[cfg(test)]
    middle: f32,
    marks: Option<Arc<RenderImage>>,
}

impl Light {
    fn read(picture: &RenderImage, marked: bool) -> Option<Self> {
        let bytes = picture.as_bytes(0)?;
        let size = picture.size(0);
        let (width, height) = (size.width.0 as usize, size.height.0 as usize);
        let step = (width.max(height) / LONG).max(1);
        let (columns, rows) = (width / step, height / step);
        if columns * rows == 0 {
            return None;
        }
        let mut counts = [[0u32; BARS]; 3];
        let (mut white, mut black) = (0u32, 0u32);
        let mut marks = if marked { vec![0u8; columns * rows * 4] } else { Vec::new() };
        for y in 0..rows {
            let line = &bytes[y * step * width * 4..];
            for x in 0..columns {
                let pixel = &line[x * step * 4..][..3];
                // Ảnh của GPUI xếp lam, lục, đỏ.
                for (counts, value) in counts.iter_mut().zip([pixel[2], pixel[1], pixel[0]]) {
                    counts[value as usize * BARS / 256] += 1;
                }
                let mark = if pixel.iter().all(|v| *v >= WHITE) {
                    white += 1;
                    [0x30, 0x3b, 0xff, 0xff]
                } else if pixel.iter().all(|v| *v <= BLACK) {
                    black += 1;
                    [0xff, 0x7a, 0x2b, 0xff]
                } else {
                    continue;
                };
                if marked {
                    marks[(y * columns + x) * 4..][..4].copy_from_slice(&mark);
                }
            }
        }
        let total = (columns * rows) as f32;
        // Hai đầu thường rất cao, nên không lấy làm mốc để các cột giữa không bị lùn đi.
        let inner = counts.iter().flat_map(|counts| &counts[1..BARS - 1]).copied().max().unwrap_or(0).max(1);
        let bars = counts.map(|counts| counts.map(|count| (count as f32 / inner as f32).min(1.).sqrt()));
        #[cfg(test)]
        let middle = {
            let sum: f32 =
                counts.iter().flat_map(|each| each.iter().enumerate()).map(|(i, n)| i as f32 * *n as f32).sum();
            sum / (3. * total * BARS as f32)
        };
        let marks = marked.then(|| {
            let image = RgbaImage::from_raw(columns as u32, rows as u32, marks).expect("đủ điểm ảnh");
            Arc::new(RenderImage::new(vec![Frame::new(image)]))
        });
        Some(Self {
            source: picture.id,
            bars,
            white: white as f32 / total,
            black: black as f32 / total,
            #[cfg(test)]
            middle,
            marks,
        })
    }

    fn advice(&self) -> String {
        let share = |part: f32| ((part * 100.).round() as u32).max(1);
        if self.white >= WORTH && self.white >= self.black {
            let part = share(self.white);
            say!(
                "{part}% ảnh cháy trắng, mất chi tiết. Thử kéo Vùng sáng về trái. Nếu vẫn trắng thì ảnh đã cháy từ lúc chụp.",
                "{part}% of the photo is pure white, with no detail. Try dragging Highlights left. If it stays white, it was lost when you took the photo."
            )
            .to_string()
        } else if self.black >= WORTH {
            let part = share(self.black);
            say!(
                "{part}% ảnh đen kịt, mất chi tiết. Thử kéo Vùng tối về phải. Nếu vẫn đen thì ảnh đã quá tối từ lúc chụp.",
                "{part}% of the photo is pure black, with no detail. Try dragging Shadows right. If it stays black, it was too dark when you took the photo."
            )
            .to_string()
        } else {
            tr("Vùng sáng và vùng tối đều còn chi tiết.", "Highlights and shadows both still have detail.").into()
        }
    }
}

#[cfg(test)]
impl Light {
    pub fn has_marks(&self) -> bool {
        self.marks.is_some()
    }
    /// Độ sáng trung bình, 0..1.
    pub fn middle(&self) -> f32 {
        self.middle
    }
}

fn paint(bounds: Bounds<Pixels>, bars: &[[f32; BARS]; 3], window: &mut Window) {
    window.paint_quad(fill(bounds, colour(WELL)).corner_radii(px(4.)));
    for (bars, hue) in bars.iter().zip([0xff5b52b0, 0x5bc870a0, 0x5a93ffb0]) {
        let place = |i: usize, high: f32| {
            let x = bounds.left() + bounds.size.width * (i as f32 / (BARS - 1) as f32);
            point(x, bounds.bottom() - (bounds.size.height - px(4.)) * high)
        };
        let mut path = PathBuilder::fill();
        path.move_to(place(0, 0.));
        bars.iter().enumerate().for_each(|(i, high)| path.line_to(place(i, *high)));
        path.line_to(place(BARS - 1, 0.));
        path.close();
        if let Ok(path) = path.build() {
            window.paint_path(path, gpui_kit::rgba(hue));
        }
    }
}

impl Workspace {
    /// Đọc lại sáng tối khi ảnh đang hiện đã đổi. Rẻ khi không có gì mới.
    pub fn refresh_light(&mut self, cx: &mut Context<Self>) {
        let wanted = self.marking || (self.tool() == Tool::Detail && self.is_unfolded(Fold::Light));
        let picture = self.lit_picture().filter(|_| wanted && self.cropping.is_none());
        let marked = self.marking;
        if let (Some(light), Some(picture)) = (&self.light, &picture)
            && light.source == picture.id
            && light.marks.is_some() == marked
        {
            return;
        }
        let next = picture.and_then(|picture| Light::read(&picture, marked));
        let old = std::mem::replace(&mut self.light, next);
        old.and_then(|light| light.marks).into_iter().for_each(|image| drop_later(image, cx));
    }

    /// Dấu tô lên ảnh; không có khi đang xem ảnh gốc hay đang cắt.
    pub fn marks_over(&self) -> Option<Arc<RenderImage>> {
        self.light.as_ref().filter(|_| !self.is_comparing() && self.cropping.is_none())?.marks.clone()
    }

    pub fn toggle_marks(&mut self, cx: &mut Context<Self>) {
        self.marking = !self.marking;
        cx.notify();
    }

    pub fn render_light(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let bars = self.light.as_ref().map(|light| light.bars);
        let graph =
            canvas(|_, _, _| (), move |bounds, _, window, _| paint(bounds, &bars.unwrap_or([[0.; BARS]; 3]), window))
                .size_full();
        let ends = div()
            .flex()
            .justify_between()
            .caption()
            .text_color(colour(QUIET))
            .child(tr("Tối", "Dark"))
            .child(tr("Sáng", "Light"));
        let histogram = div()
            .id("histogram")
            .test_support()
            .role(Role::Image)
            .aria_label(tr("Biểu đồ sáng tối", "Histogram"))
            .h(px(96.))
            .child(graph);
        let advice = self.light.as_ref().map(Light::advice).unwrap_or_default();
        let label = if self.marking {
            tr("Bỏ dấu trên ảnh", "Hide marks on the photo")
        } else {
            tr("Tô dấu trên ảnh", "Mark it on the photo")
        };
        let toggle = button(
            "mark-light",
            label,
            Look::Plain,
            !self.is_open(),
            Some(tip(&ToggleMarks)),
            cx.listener(|this, _, _, cx| this.toggle_marks(cx)),
        );
        let legend = tr("Đỏ là cháy trắng, xanh là đen kịt.", "Red is pure white, blue is pure black.");
        vec![
            div().flex().flex_col().gap_1().child(histogram).child(ends).into_any_element(),
            div()
                .id("light-advice")
                .test_support()
                .role(Role::Label)
                .aria_label(advice.clone())
                .child(advice)
                .into_any_element(),
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(toggle)
                .child(div().caption().text_color(colour(QUIET)).child(legend))
                .into_any_element(),
        ]
    }
}

#[cfg(test)]
impl Workspace {
    pub fn light(&self) -> Option<&Light> {
        self.light.as_ref()
    }
}
