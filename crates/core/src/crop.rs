//! Khung cắt, góc làm thẳng, xoay và lật.
//!
//! Thứ tự: lật ngang, xoay từng 90°, nghiêng quanh tâm, rồi cắt. Khung tính theo 0..1 của ảnh đã xoay 90°.

use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{lens::Fix, photo::Photo};

/// Cạnh ngắn nhất của ảnh sau khi cắt, theo điểm ảnh.
pub const SMALLEST: f32 = 64.0;
pub const STEEPEST: f32 = 45.0;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Crop {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// Độ, dương là nghiêng theo chiều kim đồng hồ.
    pub angle: f32,
    /// Số lần xoay 90° theo chiều kim đồng hồ.
    pub turns: u8,
    pub flip: bool,
}

impl Default for Crop {
    fn default() -> Self {
        Self { x: 0.0, y: 0.0, width: 1.0, height: 1.0, angle: 0.0, turns: 0, flip: false }
    }
}

impl Crop {
    pub fn is_none(&self) -> bool {
        *self == Self::default()
    }

    /// Cỡ ảnh sau khi xoay 90°, trước khi cắt.
    pub fn frame(&self, width: usize, height: usize) -> (usize, usize) {
        if self.turns % 2 == 1 { (height, width) } else { (width, height) }
    }

    /// Cỡ ảnh sau khi cắt.
    pub fn size(&self, width: usize, height: usize) -> (usize, usize) {
        let (w, h) = self.frame(width, height);
        let side = |part: f32, whole: usize| ((part * whole as f32).round() as usize).clamp(1, whole);
        (side(self.width, w), side(self.height, h))
    }

    /// File chép từ nơi khác có thể mang bất kỳ số nào.
    pub fn in_range(self) -> Self {
        let fine = [self.x, self.y, self.width, self.height, self.angle].iter().all(|v| v.is_finite());
        if !fine {
            return Self { turns: self.turns % 4, flip: self.flip, ..Self::default() };
        }
        let (width, height) = (self.width.clamp(0.01, 1.0), self.height.clamp(0.01, 1.0));
        Self {
            x: self.x.clamp(0.0, 1.0 - width),
            y: self.y.clamp(0.0, 1.0 - height),
            width,
            height,
            angle: self.angle.clamp(-STEEPEST, STEEPEST),
            turns: self.turns % 4,
            flip: self.flip,
        }
    }

    /// Thu khung quanh tâm của nó, vừa đủ để không góc nào ra ngoài ảnh đã nghiêng.
    /// `width` và `height` là cỡ của ảnh chưa xoay.
    pub fn fitted(self, width: usize, height: usize) -> Self {
        let (w, h) = self.frame(width, height);
        let (w, h) = (w as f32, h as f32);
        let (sin, cos) = self.angle.to_radians().sin_cos();
        // Từ khung đã nghiêng về ảnh, tính từ tâm.
        let back = |x: f32, y: f32| [x * cos + y * sin, y * cos - x * sin];
        let half = [w / 2.0, h / 2.0];
        let middle = back((self.x + self.width / 2.0) * w - half[0], (self.y + self.height / 2.0) * h - half[1]);
        let room = [0, 1].map(|axis| (half[axis] - SMALLEST / 2.0).max(half[axis] * 0.5));
        let kept = [0, 1].map(|axis| middle[axis].clamp(-room[axis], room[axis]));
        let mut scale = 1.0f32;
        for (dx, dy) in [(1.0, 1.0), (1.0, -1.0)] {
            let reach = back(dx * self.width * w / 2.0, dy * self.height * h / 2.0);
            for axis in [0, 1] {
                scale = scale.min((half[axis] - kept[axis].abs()) / reach[axis].abs().max(1e-6));
            }
        }
        // Sai số làm tròn không được làm khung đang vừa bị thu lại.
        if scale > 0.9999 && kept == middle {
            return self;
        }
        let scale = scale.min(1.0);
        let centre = [kept[0] * cos - kept[1] * sin + half[0], kept[0] * sin + kept[1] * cos + half[1]];
        let (width, height) = (self.width * scale, self.height * scale);
        Self { x: centre[0] / w - width / 2.0, y: centre[1] / h - height / 2.0, width, height, ..self }
    }

    /// Cả bốn góc khung nằm trong ảnh đã nghiêng. `width` và `height` là cỡ của ảnh chưa xoay.
    pub fn is_inside(&self, width: usize, height: usize) -> bool {
        let slack = 1e-4;
        let whole = |from: f32, side: f32| from >= -slack && from + side <= 1.0 + slack;
        if !whole(self.x, self.width) || !whole(self.y, self.height) {
            return false;
        }
        let (w, h) = self.frame(width, height);
        let (w, h) = (w as f32, h as f32);
        let (sin, cos) = self.angle.to_radians().sin_cos();
        [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)].iter().all(|(across, down)| {
            let (x, y) = ((self.x + self.width * across - 0.5) * w, (self.y + self.height * down - 0.5) * h);
            (x * cos + y * sin).abs() <= w / 2.0 + 0.5 && (y * cos - x * sin).abs() <= h / 2.0 + 0.5
        })
    }

    /// Xoay thêm 90°; phần đang được cắt vẫn là phần đó.
    pub fn turned(self, clockwise: bool) -> Self {
        let (x, y) = if clockwise { (1.0 - self.y - self.height, self.x) } else { (self.y, 1.0 - self.x - self.width) };
        let turns = (self.turns + if clockwise { 1 } else { 3 }) % 4;
        Self { x, y, width: self.height, height: self.width, turns, ..self }
    }

    /// Lật trái phải theo mắt nhìn, dù ảnh đã xoay.
    pub fn flipped(self) -> Self {
        let turns = (4 - self.turns) % 4;
        Self { x: 1.0 - self.x - self.width, angle: -self.angle, flip: !self.flip, turns, ..self }
    }
}

/// Đổi qua lại giữa phần 0..1 của ảnh đã cắt và điểm trên ảnh gốc, đơn vị là cạnh dài của ảnh gốc.
#[derive(Clone, Copy, Debug)]
pub struct Map {
    origin: [f32; 2],
    across: [f32; 2],
    down: [f32; 2],
    /// Tâm ảnh và nửa cạnh ngắn.
    middle: [f32; 2],
    half: f32,
    lens: Option<Fix>,
}

impl Map {
    /// `width` và `height` là cỡ của ảnh gốc, ở bất kỳ độ thu nhỏ nào.
    pub fn new(crop: &Crop, width: usize, height: usize) -> Self {
        let (w, h) = crop.frame(width, height);
        let (w, h, width, height) = (w as f32, h as f32, width as f32, height as f32);
        let (sin, cos) = crop.angle.to_radians().sin_cos();
        // Cùng thứ tự với `cut`: nghiêng, xoay 90°, rồi lật.
        let source = |across: f32, down: f32| {
            let (dx, dy) = ((crop.x + crop.width * across - 0.5) * w, (crop.y + crop.height * down - 0.5) * h);
            let (x, y) = (dx * cos + dy * sin + w / 2.0, dy * cos - dx * sin + h / 2.0);
            let (x, y) = match crop.turns {
                0 => (x, y),
                1 => (y, height - x),
                2 => (width - x, height - y),
                _ => (width - y, x),
            };
            let long = width.max(height);
            [if crop.flip { width - x } else { x } / long, y / long]
        };
        let origin = source(0.0, 0.0);
        let from = |at: [f32; 2]| [at[0] - origin[0], at[1] - origin[1]];
        let long = width.max(height);
        Self {
            origin,
            across: from(source(1.0, 0.0)),
            down: from(source(0.0, 1.0)),
            middle: [width / long / 2.0, height / long / 2.0],
            half: width.min(height) / long / 2.0,
            lens: None,
        }
    }

    /// Ảnh đang xem đã sửa ống kính: vết và vùng vẫn tính theo ảnh gốc, nên không lệch khi bật hay tắt.
    pub fn through(self, lens: Option<Fix>) -> Self {
        Self { lens, ..self }
    }

    /// Chỗ trên ảnh gốc, tính từ tâm theo nửa cạnh ngắn như `lens`.
    pub fn centred(&self, at: [f32; 2]) -> [f32; 2] {
        [0, 1].map(|i| (at[i] - self.middle[i]) / self.half)
    }

    fn bent(&self, at: [f32; 2], bend: impl Fn(&Fix, [f32; 2]) -> [f32; 2]) -> [f32; 2] {
        let Some(fix) = &self.lens else { return at };
        let bent = bend(fix, self.centred(at));
        [0, 1].map(|i| bent[i] * self.half + self.middle[i])
    }

    pub fn source(&self, across: f32, down: f32) -> [f32; 2] {
        self.bent([0, 1].map(|i| self.origin[i] + self.across[i] * across + self.down[i] * down), Fix::source)
    }

    /// Ngược của `source`.
    pub fn shown(&self, at: [f32; 2]) -> [f32; 2] {
        let at = self.bent(at, Fix::shown);
        let (x, y) = (at[0] - self.origin[0], at[1] - self.origin[1]);
        let (a, d) = (self.across, self.down);
        let size = a[0] * d[1] - a[1] * d[0];
        [(x * d[1] - y * d[0]) / size, (y * a[0] - x * a[1]) / size]
    }

    /// Bề rộng của ảnh đã cắt, theo cạnh dài của ảnh gốc.
    pub fn width(&self) -> f32 {
        self.across[0].hypot(self.across[1])
    }

    pub fn height(&self) -> f32 {
        self.down[0].hypot(self.down[1])
    }
}

/// Phần ảnh trong khung. Chỗ nằm ngoài ảnh gốc thì đen.
pub fn cut(photo: &Photo, crop: &Crop) -> Photo {
    cut_through(photo, crop, None)
}

/// Như `cut`, và sửa ống kính trong cùng một lần lấy mẫu, để ảnh không mềm đi hai lần.
pub fn cut_through(photo: &Photo, crop: &Crop, lens: Option<&Fix>) -> Photo {
    let (frame_w, frame_h) = crop.frame(photo.width, photo.height);
    let (width, height) = crop.size(photo.width, photo.height);
    let start = |part: f32, whole: usize, side: usize| ((part * whole as f32).round() as usize).min(whole - side);
    let (left, top) = (start(crop.x, frame_w, width), start(crop.y, frame_h, height));
    let (last_x, last_y) = (photo.width - 1, photo.height - 1);

    let mut pixels = vec![[0.0; 3]; width * height];
    let rows = pixels.par_chunks_exact_mut(width).enumerate();
    if crop.angle == 0.0 && lens.is_none() {
        rows.for_each(|(y, row)| {
            for (x, out) in row.iter_mut().enumerate() {
                let (x, y) = (x + left, y + top);
                let (x, y) = match crop.turns {
                    0 => (x, y),
                    1 => (y, last_y - x),
                    2 => (last_x - x, last_y - y),
                    _ => (last_x - y, x),
                };
                let x = if crop.flip { last_x - x } else { x };
                *out = photo.pixels[y * photo.width + x];
            }
        });
    } else {
        let (sin, cos) = crop.angle.to_radians().sin_cos();
        let middle = ((frame_w as f32 - 1.0) / 2.0, (frame_h as f32 - 1.0) / 2.0);
        let (last_x, last_y) = (last_x as f32, last_y as f32);
        let (centre, half) = ([last_x / 2.0, last_y / 2.0], photo.width.min(photo.height) as f32 / 2.0);
        rows.for_each(|(y, row)| {
            let dy = (y + top) as f32 - middle.1;
            for (x, out) in row.iter_mut().enumerate() {
                let dx = (x + left) as f32 - middle.0;
                let (x, y) = (dx * cos + dy * sin + middle.0, dy * cos - dx * sin + middle.1);
                let (x, y) = match crop.turns {
                    0 => (x, y),
                    1 => (y, last_y - x),
                    2 => (last_x - x, last_y - y),
                    _ => (last_x - y, x),
                };
                let x = if crop.flip { last_x - x } else { x };
                let seen = lens.map(|fix| (fix, fix.source([(x - centre[0]) / half, (y - centre[1]) / half])));
                let place = |[x, y]: [f32; 2]| [x * half + centre[0], y * half + centre[1]];
                let [x, y] = seen.map_or([x, y], |(_, at)| place(at));
                // Khung được làm tròn theo điểm ảnh, nên cho phép lố ra một chút.
                if (-1.5..=last_x + 1.5).contains(&x) && (-1.5..=last_y + 1.5).contains(&y) {
                    *out = sample(photo, x, y);
                    if let Some((fix, at)) = seen {
                        if let Some(fringes) = fix.fringes(at) {
                            let [red, blue] = fringes.map(place);
                            out[0] = sample(photo, red[0], red[1])[0];
                            out[2] = sample(photo, blue[0], blue[1])[2];
                        }
                        // Chỗ cháy sáng vẫn là trắng, không sáng hơn trắng.
                        let light = fix.light(at);
                        *out = out.map(|v| (v * light).min(1.0));
                    }
                }
            }
        });
    }
    Photo { width, height, pixels, gain: photo.gain, lens: None, colours: photo.colours }
}

/// Nội suy Catmull-Rom qua 4×4 điểm: giữ nét hơn nội suy tuyến tính.
fn sample(photo: &Photo, x: f32, y: f32) -> [f32; 3] {
    let weights = |t: f32| {
        let (t2, t3) = (t * t, t * t * t);
        [
            (-t3 + 2.0 * t2 - t) / 2.0,
            (3.0 * t3 - 5.0 * t2 + 2.0) / 2.0,
            (-3.0 * t3 + 4.0 * t2 + t) / 2.0,
            (t3 - t2) / 2.0,
        ]
    };
    let (left, top) = (x.floor(), y.floor());
    let (across, down) = (weights(x - left), weights(y - top));
    let near = |at: f32, step: usize, last: usize| (at as isize + step as isize - 1).clamp(0, last as isize) as usize;
    let mut sum = [0.0; 3];
    for (j, down) in down.iter().enumerate() {
        let row = near(top, j, photo.height - 1) * photo.width;
        for (i, across) in across.iter().enumerate() {
            let pixel = photo.pixels[row + near(left, i, photo.width - 1)];
            let weight = across * down;
            (0..3).for_each(|c| sum[c] += pixel[c] * weight);
        }
    }
    sum.map(|v| v.max(0.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Mỗi điểm ảnh mang toạ độ của chính nó.
    fn map(width: usize, height: usize) -> Photo {
        let at = |i: usize| [(i % width) as f32 / 1000.0, (i / width) as f32 / 1000.0, 0.5];
        Photo { width, height, pixels: (0..width * height).map(at).collect(), gain: 1.0, lens: None, colours: None }
    }

    fn spot(photo: &Photo, x: usize, y: usize) -> (usize, usize) {
        let p = photo.pixels[y * photo.width + x];
        ((p[0] * 1000.0).round() as usize, (p[1] * 1000.0).round() as usize)
    }

    #[test]
    fn takes_the_right_pixels() {
        let photo = map(300, 200);
        let crop = Crop { x: 0.1, y: 0.25, width: 0.5, height: 0.5, ..Crop::default() };
        let cut_out = cut(&photo, &crop);
        assert_eq!((cut_out.width, cut_out.height), (150, 100));
        assert_eq!((spot(&cut_out, 0, 0), spot(&cut_out, 149, 99)), ((30, 50), (179, 149)));

        // Xoay phải: góc trên trái là góc dưới trái cũ.
        let right = cut(&photo, &Crop { turns: 1, ..Crop::default() });
        assert_eq!((right.width, right.height), (200, 300));
        assert_eq!((spot(&right, 0, 0), spot(&right, 199, 0)), ((0, 199), (0, 0)));
        let back = cut(&photo, &Crop { turns: 3, ..Crop::default() });
        assert_eq!(spot(&back, 0, 0), (299, 0));
        let mirror = cut(&photo, &Crop { flip: true, ..Crop::default() });
        assert_eq!(spot(&mirror, 0, 7), (299, 7));

        // Xoay hay lật khi đã cắt thì vẫn đúng phần ảnh đó.
        let turned = cut(&photo, &crop.turned(true));
        assert_eq!((turned.width, turned.height), (100, 150));
        assert_eq!((spot(&turned, 0, 0), spot(&turned, 99, 149)), ((30, 149), (179, 50)));
        assert_eq!(cut(&photo, &crop.turned(true).turned(false)).pixels, cut_out.pixels);
        let flipped = cut(&photo, &crop.flipped());
        assert_eq!((spot(&flipped, 0, 0), spot(&flipped, 149, 0)), ((179, 50), (30, 50)));
        // Lật sau khi xoay vẫn là lật trái phải theo mắt nhìn.
        let both = cut(&photo, &crop.turned(true).flipped());
        assert_eq!(spot(&both, 0, 0), spot(&turned, 99, 0));
    }

    #[test]
    fn straightening_leaves_no_gaps() {
        // Ảnh toàn trắng, ngoài ảnh là đen: có góc trống là thấy ngay.
        for (width, height) in [(600, 400), (400, 600), (500, 500)] {
            let white =
                Photo { width, height, pixels: vec![[1.0; 3]; width * height], gain: 1.0, lens: None, colours: None };
            for turns in [0, 1] {
                for angle in [-45.0, -20.0, -1.0, 0.5, 10.0, 45.0] {
                    for (x, y, w, h) in [(0.0, 0.0, 1.0, 1.0), (0.4, 0.1, 0.5, 0.5), (0.1, 0.6, 0.6, 0.4)] {
                        let crop = Crop { x, y, width: w, height: h, angle, turns, flip: false };
                        let fitted = crop.fitted(width, height);
                        let made = cut(&white, &fitted);
                        assert!(fitted.is_inside(width, height), "{fitted:?}");
                        assert!(made.pixels.iter().all(|p| p[0] > 0.98), "{crop:?} {fitted:?}");
                        // Giữ tâm và tỉ lệ.
                        let ratio = |c: &Crop| c.width / c.height;
                        assert!((ratio(&fitted) - ratio(&crop)).abs() < 0.01);
                        let middle = |c: &Crop| c.x + c.width / 2.0;
                        assert!((middle(&fitted) - middle(&crop)).abs() < 0.001);
                    }
                }
            }
        }
        // Đủ rộng: chạm mép ảnh chứ không thu quá tay.
        let square = Crop { angle: 45.0, ..Crop::default() }.fitted(500, 500);
        assert!((square.width - std::f32::consts::FRAC_1_SQRT_2).abs() < 0.01);
        assert_eq!(Crop::default().fitted(600, 400), Crop::default());

        let odd = Crop { x: 9.0, y: f32::NAN, width: -1.0, height: 3.0, angle: 900.0, turns: 7, flip: true };
        assert_eq!(odd.in_range(), Crop { turns: 3, flip: true, ..Crop::default() });
        let far = Crop { x: 0.9, width: 0.5, angle: 90.0, ..Crop::default() }.in_range();
        assert_eq!((far.x, far.angle), (0.5, 45.0));
    }

    #[test]
    fn tilts_clockwise() {
        // Đường ngang ở giữa: nghiêng theo kim đồng hồ thì đầu phải hạ xuống.
        let line = |i: usize| if (i / 200) == 50 { [1.0; 3] } else { [0.0; 3] };
        let photo = Photo {
            width: 200,
            height: 101,
            pixels: (0..200 * 101).map(line).collect(),
            gain: 1.0,
            lens: None,
            colours: None,
        };
        let made = cut(&photo, &Crop { angle: 10.0, ..Crop::default() });
        let row = |x: usize| {
            (0..made.height).max_by(|a, b| made.pixels[a * 200 + x][0].total_cmp(&made.pixels[b * 200 + x][0])).unwrap()
        };
        assert!(row(150) > row(50) + 10, "{} {}", row(150), row(50));
    }

    #[test]
    fn map_agrees_with_the_cut() {
        // Mỗi điểm ảnh mang chỗ của chính nó.
        let (width, height) = (300, 200);
        let pixels = (0..width * height)
            .map(|i| [((i % width) as f32 + 0.5) / 300.0, ((i / width) as f32 + 0.5) / 300.0, 0.0])
            .collect();
        let photo = Photo { width, height, pixels, gain: 1.0, lens: None, colours: None };
        for (turns, flip, angle) in
            (0..4).flat_map(|t| [(t, false, 0.0), (t, true, 0.0), (t, false, 8.0), (t, true, -8.0)])
        {
            let crop = Crop { x: 0.3, y: 0.25, width: 0.4, height: 0.5, turns, flip, angle };
            let (map, part) = (Map::new(&crop, width, height), cut(&photo, &crop));
            for (x, y) in [(5, 5), (part.width - 6, 9), (7, part.height - 8), (part.width / 2, part.height / 2)] {
                let at = [(x as f32 + 0.5) / part.width as f32, (y as f32 + 0.5) / part.height as f32];
                let (found, wanted) = (map.source(at[0], at[1]), part.pixels[y * part.width + x]);
                let near = |a: f32, b: f32| (a - b).abs() < 0.006;
                assert!(near(found[0], wanted[0]) && near(found[1], wanted[1]), "{crop:?}: {found:?} {wanted:?}");
                let back = map.shown(found);
                assert!(near(back[0], at[0]) && near(back[1], at[1]), "{back:?} {at:?}");
            }
        }
    }
}
