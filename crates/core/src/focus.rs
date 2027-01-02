//! Vùng máy ảnh đã lấy nét, đọc từ MakerNote của Canon (thẻ AFInfo3).

use serde::{Deserialize, Serialize};

/// Một vùng của ảnh chưa xoay, mỗi số là phần của cạnh (0–1), gốc ở góc trên trái.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Focus {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
}

impl Focus {
    /// Hai vùng có chỗ chung.
    pub fn meets(&self, other: &Self) -> bool {
        let overlaps = |a: f32, b: f32, c: f32, d: f32| a < c + d && c < a + b;
        overlaps(self.left, self.width, other.left, other.width)
            && overlaps(self.top, self.height, other.top, other.height)
    }
}

/// Chỉ những máy đã kiểm tra chiều trục dọc; máy khác có thể ghi ngược.
const CAMERAS: [&str; 1] = ["Canon EOS M3"];

/// `tiff` là cả khối EXIF, `at` là chỗ của MakerNote. File lạ có thể mang bất kỳ số nào.
/// Trả về khung chứa mọi điểm đã khoá nét.
pub fn read(tiff: &[u8], at: usize, camera: Option<&str>) -> Option<Focus> {
    if !CAMERAS.contains(&camera?) {
        return None;
    }
    let little = match tiff.get(..2)? {
        b"II" => true,
        b"MM" => false,
        _ => return None,
    };
    let u16_at = |at: usize| {
        let bytes = tiff.get(at..at.checked_add(2)?)?.try_into().ok()?;
        Some(if little { u16::from_le_bytes(bytes) } else { u16::from_be_bytes(bytes) })
    };
    let u32_at = |at: usize| {
        let bytes = tiff.get(at..at.checked_add(4)?)?.try_into().ok()?;
        Some(if little { u32::from_le_bytes(bytes) } else { u32::from_be_bytes(bytes) })
    };
    let first = at.checked_add(2)?;
    let entry =
        (0..u16_at(at)? as usize).map(|i| first.saturating_add(12 * i)).find(|entry| u16_at(*entry) == Some(0x3c))?;
    let count = u32_at(entry + 4)? as usize;
    let start = u32_at(entry + 8)? as usize;
    let bytes = tiff.get(start..start.checked_add(count.checked_mul(2)?)?)?;
    let values: Vec<i32> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&pair| i32::from(if little { i16::from_le_bytes(pair) } else { i16::from_be_bytes(pair) }))
        .collect();

    // AFInfo2: cỡ, chế độ, số điểm, số điểm dùng được, cỡ ảnh, cỡ ảnh lấy nét; rồi rộng, cao, x, y của
    // từng điểm và các bit "đã khoá nét". Tọa độ tính từ tâm, y dương hướng xuống.
    let &[_, _, points, _, width, height, across, down, ref rest @ ..] = values.as_slice() else { return None };
    let points = usize::try_from(points).ok().filter(|points| *points > 0)?;
    if width <= 0 || height <= 0 || across <= 0 || down <= 0 || rest.len() < 4 * points + points.div_ceil(16) {
        return None;
    }
    let (across, down) = (across as f32, down as f32);
    let locked = |i: &usize| rest[4 * points + i / 16] >> (i % 16) & 1 == 1;
    let edges = (0..points).filter(locked).map(|i| {
        let [w, h, x, y] = [0, 1, 2, 3].map(|list| rest[list * points + i] as f32);
        [(x - w / 2.0) / across, (y - h / 2.0) / down, (x + w / 2.0) / across, (y + h / 2.0) / down]
    });
    let [left, top, right, bottom] =
        edges.reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])])?;
    let place = |v: f32| (v + 0.5).clamp(0.0, 1.0);
    let (left, top, right, bottom) = (place(left), place(top), place(right), place(bottom));
    (right > left && bottom > top).then_some(Focus { left, top, width: right - left, height: bottom - top })
}

#[cfg(test)]
mod tests {
    use super::*;

    const M3: Option<&str> = Some("Canon EOS M3");

    /// Khối EXIF chỉ có MakerNote ở vị trí 8, với một thẻ AFInfo3 mang `values`.
    fn note(values: &[i16]) -> Vec<u8> {
        let mut tiff = b"II*\0\x08\0\0\0\x01\0".to_vec();
        tiff.extend(0x3cu16.to_le_bytes());
        tiff.extend(3u16.to_le_bytes());
        tiff.extend((values.len() as u32).to_le_bytes());
        tiff.extend(26u32.to_le_bytes());
        tiff.extend([0; 4]);
        tiff.extend(values.iter().flat_map(|v| v.to_le_bytes()));
        tiff
    }

    #[test]
    fn reads_where_the_camera_focused() {
        // Hai điểm, chỉ điểm đầu khoá nét. Y dương là xuống phía dưới.
        let two = [36, 2, 2, 2, 6000, 4000, 6000, 4000, 600, 600, 800, 800, 900, -900, 1000, -1000, 1, 0];
        let found = read(&note(&two), 8, M3).unwrap();
        let near = |a: f32, b: f32| (a - b).abs() < 1e-4;
        assert!(near(found.left, 0.6) && near(found.top, 0.65), "{found:?}");
        assert!(near(found.width, 0.1) && near(found.height, 0.2), "{found:?}");
        // Cả hai khoá: lấy khung chứa cả hai.
        let mut both = two;
        both[16] = 3;
        let found = read(&note(&both), 8, M3).unwrap();
        assert!(near(found.left, 0.3) && near(found.top, 0.15) && near(found.width, 0.4), "{found:?}");
        assert!(near(found.height, 0.7), "{found:?}");

        // Máy chưa kiểm tra chiều trục, hoặc không biết máy nào.
        assert_eq!(read(&note(&two), 8, Some("Canon EOS R5")), None);
        assert_eq!(read(&note(&two), 8, None), None);
        // Không điểm nào khoá, số lạ, dữ liệu cụt: không có vùng, và không dừng đột ngột.
        let mut none = two;
        none[16] = 0;
        assert_eq!(read(&note(&none), 8, M3), None);
        for (at, value) in [(2, 0), (2, -1), (2, 30000), (4, 0), (5, -4000)] {
            let mut odd = two;
            odd[at] = value;
            assert_eq!(read(&note(&odd), 8, M3), None, "{at}={value}");
        }
        // Chỉ một chiều của cỡ ảnh lấy nét hỏng cũng đủ để bỏ.
        for at in [6, 7] {
            let mut odd = both;
            odd[at] = 0;
            assert_eq!(read(&note(&odd), 8, M3), None, "{at}=0");
        }
        // File ghi số theo chiều ngược lại (MM) vẫn đọc ra cùng một vùng.
        let mut big = b"MM\0*\0\0\0\x08\0\x01".to_vec();
        big.extend(0x3cu16.to_be_bytes());
        big.extend(3u16.to_be_bytes());
        big.extend((two.len() as u32).to_be_bytes());
        big.extend(26u32.to_be_bytes());
        big.extend([0; 4]);
        big.extend(two.iter().flat_map(|v: &i16| v.to_be_bytes()));
        assert_eq!(read(&big, 8, M3), read(&note(&two), 8, M3));
        // Thẻ khai ít số hơn số điểm cần: bỏ, không đọc quá.
        for length in 8..two.len() - 1 {
            assert_eq!(read(&note(&two[..length]), 8, M3), None, "{length} số");
        }
        let whole = note(&two);
        for length in 0..whole.len() - 3 {
            assert_eq!(read(&whole[..length], 8, M3), None, "cụt ở {length}");
        }
        assert_eq!(read(&whole, usize::MAX, M3), None);
        assert_eq!(read(b"xx", 0, M3), None);
    }
}
