//! Xoá vết nhỏ: lấp bằng một chỗ khác của chính ảnh đó, chỉnh sáng và màu cho khớp viền.

use std::borrow::Cow;

use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{film::smooth, photo::Photo};

pub const MOST: usize = 60;

/// Chỗ và cỡ theo ảnh gốc chưa cắt, đơn vị là cạnh dài.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Spot {
    pub centre: [f32; 2],
    pub radius: f32,
    /// Tâm của chỗ lấy mẫu. Ghi lại để lần nào cũng lấp giống nhau.
    pub from: [f32; 2],
}

pub fn in_range(spots: Vec<Spot>) -> Vec<Spot> {
    let fine = |spot: &Spot| {
        let all = [spot.centre[0], spot.centre[1], spot.radius, spot.from[0], spot.from[1]];
        all.iter().all(|v| v.is_finite()) && spot.radius > 0.0
    };
    let place = |at: [f32; 2]| at.map(|v| v.clamp(0.0, 1.0));
    spots
        .into_iter()
        .filter(fine)
        .take(MOST)
        .map(|spot| Spot { centre: place(spot.centre), radius: spot.radius.clamp(0.001, 0.05), from: place(spot.from) })
        .collect()
}

/// Số điểm trên viền dùng để so và để khớp màu.
const AROUND: usize = 32;

type Plane = [f32; 2];

fn ring() -> impl Iterator<Item = Plane> {
    (0..AROUND).map(|i| {
        let (sin, cos) = (i as f32 / AROUND as f32 * std::f32::consts::TAU).sin_cos();
        [cos, sin]
    })
}

/// Ánh sáng dưới căn bậc hai: chênh lệch ở chỗ tối và chỗ sáng đều đáng kể như nhau.
fn root(photo: &Photo, x: f32, y: f32) -> [f32; 3] {
    let at = |v: f32, long: usize| (v.round().max(0.0) as usize).min(long - 1);
    photo.pixels[at(y, photo.height) * photo.width + at(x, photo.width)].map(|v| v.max(0.0).sqrt())
}

/// Trung bình 3×3, để nhiễu của một điểm ảnh không quyết định.
fn soft(photo: &Photo, x: f32, y: f32, step: f32) -> [f32; 3] {
    let mut sum = [0.0; 3];
    for dy in [-step, 0.0, step] {
        for dx in [-step, 0.0, step] {
            let v = root(photo, x + dx, y + dy);
            (0..3).for_each(|c| sum[c] += v[c] / 9.0);
        }
    }
    sum
}

fn apart(a: [f32; 3], b: [f32; 3]) -> f32 {
    (0..3).map(|c| (a[c] - b[c]).powi(2)).sum()
}

/// Chỗ hợp nhất để lấp vết ở `centre`, đứng sau `skip` chỗ hợp hơn. `others` là các vết đã có.
/// `None` khi quanh đó không còn chỗ nào nằm trọn trong ảnh.
pub fn find(photo: &Photo, centre: [f32; 2], radius: f32, others: &[Spot], skip: usize) -> Option<[f32; 2]> {
    let long = photo.width.max(photo.height) as f32;
    let (width, height) = (photo.width as f32, photo.height as f32);
    let (cx, cy, r) = (centre[0] * long, centre[1] * long, (radius * long).max(1.5));
    let inside = |x: f32, y: f32, r: f32| x - r >= 0.0 && y - r >= 0.0 && x + r < width && y + r < height;
    let step = (r / 4.0).max(1.0);
    // Phần viền nằm ngoài ảnh thì không so.
    let rims: Vec<_> = [1.15, 1.5]
        .into_iter()
        .flat_map(|far| ring().map(move |[x, y]| [x * r * far, y * r * far]))
        .filter(|[x, y]| inside(cx + x, cy + y, 0.0))
        .map(|[x, y]| ([x, y], soft(photo, cx + x, cy + y, step)))
        .collect();
    let mut found = Vec::new();
    for far in [2.4f32, 3.0, 3.8, 4.8, 6.0, 8.0] {
        for i in 0..32 {
            let (sin, cos) = ((i as f32 + far) / 32.0 * std::f32::consts::TAU).sin_cos();
            let (x, y) = (cx + cos * r * far, cy + sin * r * far);
            let taken = others.iter().any(|spot| {
                let away = (spot.centre[0] * long - x).hypot(spot.centre[1] * long - y);
                away < (spot.radius * long + r) * 1.05
            });
            if !inside(x, y, r * 1.1) || taken {
                continue;
            }
            // Chênh đều thì chỉnh được, nên cái đáng tránh là vành có hình khác: cạnh, tóc, hoa văn.
            let pairs: Vec<_> = rims.iter().map(|([dx, dy], rim)| (*rim, soft(photo, x + dx, y + dy, step))).collect();
            let count = pairs.len().max(1) as f32;
            let mean = [0, 1, 2].map(|c| pairs.iter().map(|(a, b)| a[c] - b[c]).sum::<f32>() / count);
            let shape: f32 =
                pairs.iter().map(|(a, b)| apart([0, 1, 2].map(|c| b[c] + mean[c]), *a)).sum::<f32>() / count;
            // Giữa chỗ lấy mẫu mà có vết khác thì cũng không dùng được.
            let rim = [0, 1, 2].map(|c| pairs.iter().map(|(_, b)| b[c]).sum::<f32>() / count);
            let middle = [0.0, 0.35, 0.7]
                .into_iter()
                .flat_map(|part| ring().step_by(4).map(move |[a, b]| [a * r * part, b * r * part]))
                .map(|[dx, dy]| apart(soft(photo, x + dx, y + dy, step), rim))
                .fold(0.0, f32::max);
            let cost = shape * 2.0 + middle + apart(mean, [0.0; 3]) * 0.5 + 0.0002 * far;
            found.push((cost, [x / long, y / long]));
        }
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    // Các chỗ gần như trùng nhau thì tính là một, để "chỗ khác" thật sự khác.
    let mut picked: Vec<[f32; 2]> = Vec::new();
    for (_, at) in found {
        if picked.iter().all(|other| (other[0] - at[0]).hypot(other[1] - at[1]) * long > r * 1.2) {
            picked.push(at);
        }
    }
    let count = picked.len();
    (count > 0).then(|| picked[skip % count])
}

/// Ảnh đã lấp mọi vết, theo thứ tự người dùng bấm.
pub fn healed<'a>(photo: &'a Photo, spots: &[Spot]) -> Cow<'a, Photo> {
    if spots.is_empty() {
        return Cow::Borrowed(photo);
    }
    let mut photo = photo.clone();
    spots.iter().for_each(|spot| fill(&mut photo, spot));
    Cow::Owned(photo)
}

fn fill(photo: &mut Photo, spot: &Spot) {
    let (width, height) = (photo.width as f32, photo.height as f32);
    let long = width.max(height);
    let (cx, cy, r) = (spot.centre[0] * long, spot.centre[1] * long, (spot.radius * long).max(1.5));
    // Dời theo số điểm ảnh tròn: không nội suy nên chỗ lấp không bị mềm hơn xung quanh.
    let (dx, dy) = (((spot.from[0] - spot.centre[0]) * long).round(), ((spot.from[1] - spot.centre[1]) * long).round());
    let step = (r / 8.0).max(1.0);
    let rims: Vec<_> = ring()
        .map(|[x, y]| [cx + x * r, cy + y * r])
        .filter(|[x, y]| (0.0..width).contains(x) && (0.0..height).contains(y))
        .map(|[x, y]| {
            let (here, there) = (soft(photo, x, y, step), soft(photo, x + dx, y + dy, step));
            ([x, y], [0, 1, 2].map(|c| here[c] - there[c]))
        })
        .collect();
    if rims.is_empty() {
        return;
    }
    let (left, right) = ((cx - r).max(0.0) as usize, ((cx + r).ceil() as usize).min(photo.width - 1));
    let (top, bottom) = ((cy - r).max(0.0) as usize, ((cy + r).ceil() as usize).min(photo.height - 1));
    let rows: Vec<Vec<[f32; 3]>> = (top..=bottom)
        .into_par_iter()
        .map(|y| {
            (left..=right)
                .map(|x| {
                    let old = photo.pixels[y * photo.width + x];
                    let (x, y) = (x as f32, y as f32);
                    let away = (x - cx).hypot(y - cy) / r;
                    if away >= 1.0 {
                        return old;
                    }
                    // Chênh ở viền, gần điểm nào thì theo điểm đó nhiều hơn.
                    let (mut shift, mut total) = ([0.0; 3], 0.0);
                    for ([rx, ry], gap) in &rims {
                        let weight = 1.0 / ((x - rx).powi(2) + (y - ry).powi(2) + 1.0);
                        (0..3).for_each(|c| shift[c] += gap[c] * weight);
                        total += weight;
                    }
                    let new = root(photo, x + dx, y + dy);
                    let part = 1.0 - smooth((away - 0.8) / 0.2);
                    [0, 1, 2].map(|c| {
                        let new = (new[c] + shift[c] / total).max(0.0).powi(2);
                        old[c] + (new - old[c]) * part
                    })
                })
                .collect()
        })
        .collect();
    for (y, row) in (top..).zip(rows) {
        photo.pixels[y * photo.width + left..=y * photo.width + right].copy_from_slice(&row);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::develop::decode;

    /// Trời chuyển sắc có hạt nhiễu nhẹ, và các đốm tối ở `dots`.
    fn sky(dots: &[(f32, f32)]) -> Photo {
        let (width, height) = (400, 300);
        let pixels = (0..width * height)
            .map(|i| {
                let (x, y) = ((i % width) as f32, (i / width) as f32);
                let noise = ((i * 7919) % 97) as f32 / 97.0 * 0.02;
                let dot = dots.iter().any(|(a, b)| (x - a).hypot(y - b) < 6.0);
                let light = if dot { 0.1 } else { 1.0 };
                [0.3 + y / 600.0, 0.5 + y / 800.0, 0.8 - x / 2000.0].map(|v| decode((v + noise) * light))
            })
            .collect();
        Photo { width, height, pixels, gain: 1.0, lens: None, colours: None }
    }

    /// Chênh lớn nhất trên thang 0..1 hiển thị gần đúng.
    fn worst(a: &Photo, b: &Photo) -> f32 {
        let gap =
            |(a, b): (&[f32; 3], &[f32; 3])| (0..3).map(|c| (a[c].sqrt() - b[c].sqrt()).abs()).fold(0.0, f32::max);
        a.pixels.iter().zip(&b.pixels).map(gap).fold(0.0, f32::max)
    }

    #[test]
    fn spots_disappear() {
        let clean = sky(&[]);
        // Giữa ảnh, và sát góc.
        for (x, y) in [(200.0, 150.0), (4.0, 5.0), (396.0, 200.0)] {
            // Một đốm khác ở gần không được bị chép sang.
            let near = (if x < 300.0 { x + 26.0 } else { x - 26.0 }, y);
            let dirty = sky(&[(x, y), near]);
            let (centre, radius) = ([x / 400.0, y / 400.0], 9.0 / 400.0);
            let from = find(&dirty, centre, radius, &[], 0).unwrap();
            let fixed = healed(&dirty, &[Spot { centre, radius, from }]);
            let left = worst(&fixed, &sky(&[near]));
            assert!(left < 0.05, "({x}, {y}) lấy từ {from:?}: còn lệch {left}");
            // Ngoài vòng không đổi điểm nào.
            for (i, (a, b)) in fixed.pixels.iter().zip(&dirty.pixels).enumerate() {
                let away = ((i % 400) as f32 - x).hypot((i / 400) as f32 - y);
                assert!(away < 9.0 || a == b);
            }
            let other = find(&dirty, centre, radius, &[], 1).unwrap();
            assert!((other[0] - from[0]).hypot(other[1] - from[1]) > radius, "chỗ khác phải khác hẳn");
        }
        assert!(matches!(healed(&clean, &[]), Cow::Borrowed(_)));

        // Chỗ lấy mẫu sáng hơn hẳn thì vẫn khớp với xung quanh.
        let spot = Spot { centre: [0.5, 0.2], radius: 9.0 / 400.0, from: [0.5, 0.65] };
        let left = worst(&healed(&sky(&[(200.0, 80.0)]), &[spot]), &clean);
        assert!(left < 0.05, "còn lệch {left}");

        // Vết to hơn cả ảnh thì không có chỗ để lấy.
        let tiny = Photo { width: 8, height: 8, pixels: vec![[0.5; 3]; 64], gain: 1.0, lens: None, colours: None };
        assert_eq!(find(&tiny, [0.5, 0.5], 0.4, &[], 0), None);

        // Số lạ từ file hỏng.
        let spot = |x, radius| Spot { centre: [x, 0.5], radius, from: [9.0, -3.0] };
        let kept = in_range([vec![spot(f32::NAN, 0.01), spot(0.5, -1.0)], vec![spot(0.5, 7.0); 100]].concat());
        assert_eq!(kept.len(), MOST);
        assert_eq!(kept[0], Spot { centre: [0.5, 0.5], radius: 0.05, from: [1.0, 0.0] });
        healed(&clean, &kept);
        healed(&tiny, &kept);
    }
}
