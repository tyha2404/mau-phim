//! Đường cong tone qua các điểm người dùng đặt.

use serde::{Deserialize, Serialize};

/// Nhiều hơn thì không còn chỗ để bấm.
pub const MOST: usize = 12;
/// Hai điểm không gần nhau hơn chừng này theo chiều ngang.
pub const APART: f32 = 0.02;

/// Các điểm (vào, ra) trong 0..1, xếp từ trái sang phải. Trống là đường thẳng.
pub type Points = Vec<[f32; 2]>;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Curves {
    pub all: Points,
    pub red: Points,
    pub green: Points,
    pub blue: Points,
}

impl Curves {
    pub fn is_none(&self) -> bool {
        *self == Self::default()
    }

    pub fn in_range(self) -> Self {
        let Self { all, red, green, blue } = self;
        Self { all: tidy(all), red: tidy(red), green: tidy(green), blue: tidy(blue) }
    }
}

pub fn straight() -> Points {
    vec![[0.0, 0.0], [1.0, 1.0]]
}

/// Xếp lại, bỏ điểm hỏng hay quá sát; đường thẳng thì thành trống.
pub fn tidy(points: Points) -> Points {
    let mut points: Points = points
        .into_iter()
        .filter(|point| point.iter().all(|v| v.is_finite()))
        .map(|point| point.map(|v| v.clamp(0.0, 1.0)))
        .collect();
    points.sort_by(|a, b| a[0].total_cmp(&b[0]));
    points.dedup_by(|next, kept| next[0] - kept[0] < APART * 0.99);
    points.truncate(MOST);
    if points.len() < 2 || points == straight() { Points::new() } else { points }
}

/// Giá trị của đường cong tại `x`. Không vọt quá hai điểm hai bên (Fritsch–Carlson).
pub fn at(points: &[[f32; 2]], x: f32) -> f32 {
    let (Some(first), Some(last)) = (points.first(), points.last()) else { return x };
    if x <= first[0] {
        return first[1];
    }
    if x >= last[0] {
        return last[1];
    }
    let i = points.iter().rposition(|point| point[0] <= x).unwrap_or(0).min(points.len() - 2);
    let width = |i: usize| (points[i + 1][0] - points[i][0]).max(1e-6);
    let slope = |i: usize| (points[i + 1][1] - points[i][1]) / width(i);
    let tangent = |i: usize| {
        if i == 0 {
            return slope(0);
        }
        if i == points.len() - 1 {
            return slope(i - 1);
        }
        let (before, after) = (slope(i - 1), slope(i));
        // Đỉnh hay đáy thì nằm ngang tại điểm đó.
        if before * after <= 0.0 { 0.0 } else { 2.0 * before * after / (before + after) }
    };
    let (start, end, wide) = (points[i], points[i + 1], width(i));
    let t = (x - start[0]) / wide;
    let (t2, t3) = (t * t, t * t * t);
    start[1] * (2.0 * t3 - 3.0 * t2 + 1.0)
        + tangent(i) * wide * (t3 - 2.0 * t2 + t)
        + end[1] * (3.0 * t2 - 2.0 * t3)
        + tangent(i + 1) * wide * (t3 - t2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curve_goes_through_its_points() {
        let s_shape = vec![[0.0, 0.0], [0.25, 0.15], [0.75, 0.88], [1.0, 1.0]];
        for [x, y] in &s_shape {
            assert!((at(&s_shape, *x) - y).abs() < 1e-5);
        }
        for i in 0..=100 {
            let x = i as f32 / 100.0;
            assert!((at(&straight(), x) - x).abs() < 1e-5);
            assert!((at(&[], x) - x).abs() < 1e-6);
        }
        // Đi lên đều thì không được gợn, kể cả khi các điểm rất lệch nhau.
        let steep = vec![[0.0, 0.0], [0.1, 0.02], [0.12, 0.9], [0.9, 0.91], [1.0, 1.0]];
        let values: Vec<_> = (0..=1000).map(|i| at(&steep, i as f32 / 1000.0)).collect();
        assert!(values.windows(2).all(|w| w[1] >= w[0] - 1e-6));
        // Ngoài hai điểm cuối thì đi ngang.
        assert_eq!((at(&[[0.2, 0.3], [0.8, 0.6]], 0.0), at(&[[0.2, 0.3], [0.8, 0.6]], 1.0)), (0.3, 0.6));

        assert_eq!(tidy(straight()), Points::new());
        let odd = vec![[0.9, 2.0], [f32::NAN, 0.5], [0.1, 0.2], [0.105, 0.9], [-3.0, 0.1]];
        assert_eq!(tidy(odd), vec![[0.0, 0.1], [0.1, 0.2], [0.9, 1.0]]);
        assert!(tidy((0..50).map(|i| [i as f32 / 50.0, 0.5]).collect()).len() <= MOST);
        // Một điểm thì chưa thành đường.
        assert_eq!(tidy(vec![[0.5, 0.5]]), Points::new());
    }
}
