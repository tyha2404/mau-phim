//! Sửa ống kính: nắn đường cong, làm sáng bốn góc, bớt viền màu, theo số đo của từng lens.
//!
//! Toạ độ tính từ tâm ảnh, đơn vị là nửa cạnh ngắn, như Lensfun.

use std::sync::OnceLock;

use serde::Deserialize;

use crate::photo::Info;

pub type At = [f32; 2];

/// Phần máy ảnh đã sửa trong ảnh.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Done {
    pub corners: bool,
    pub fringe: bool,
    pub bend: bool,
}

/// Số đo của một lens, chép từ Lensfun. Nguồn và giấy phép nằm trong chính file đó.
#[derive(Deserialize)]
struct Measured {
    camera: String,
    distortion: Vec<Bend>,
    fringe: Vec<Fringe>,
    corners: Vec<Corners>,
}

/// Bán kính trên ảnh gốc: `a·r⁴ + b·r³ + c·r² + (1−a−b−c)·r`.
#[derive(Deserialize)]
struct Bend {
    focal: f32,
    k: [f32; 3],
}

/// Kênh đỏ và lam to nhỏ khác kênh lục: `b·r² + v` lần.
#[derive(Deserialize)]
struct Fringe {
    focal: f32,
    red: [f32; 2],
    blue: [f32; 2],
}

/// Ánh sáng còn lại: `1 + k₁·r² + k₂·r⁴ + k₃·r⁶`, với `r` = 1 ở góc ảnh. Xếp theo tiêu cự, rồi khẩu độ.
#[derive(Deserialize)]
struct Corners {
    focal: f32,
    aperture: f32,
    k: [f32; 3],
}

fn measured() -> &'static Measured {
    static KEPT: OnceLock<Measured> = OnceLock::new();
    KEPT.get_or_init(|| serde_json::from_str(include_str!("../data/ef-m-15-45.json")).expect("số đo đi kèm app"))
}

/// Tên lens không có dấu cách: máy, thân máy và phần mềm viết tên này mỗi nơi một khác.
const LENS: &str = "ef-m15-45mm";
/// Các cỡ 3:2 mà EOS M3 ghi ra. Cỡ khác là ảnh đã bị cắt hay thu nhỏ, và tâm ảnh có thể không còn là tâm lens.
const SIZES: [(usize, usize); 5] = [(6000, 4000), (4320, 2880), (2880, 1920), (2304, 1536), (720, 480)];
/// Từ tâm tới góc của ảnh 3:2, theo nửa cạnh ngắn.
const CORNER: f32 = 1.802_775_6;

/// Cách sửa một ảnh.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fix {
    bend: Option<[f32; 3]>,
    /// Đỏ rồi lam.
    fringe: Option<[[f32; 2]; 2]>,
    corners: Option<[f32; 3]>,
    /// Phóng vừa đủ để mọi điểm lấy mẫu đều nằm trong ảnh gốc.
    scale: f32,
}

/// Ảnh này sửa ống kính được không, và sửa những gì.
#[derive(Clone, Debug, PartialEq)]
pub enum Help {
    Ready {
        name: String,
        bend: bool,
        corners: bool,
        fringe: bool,
    },
    /// Máy đã sửa đủ.
    Done,
    /// Chưa có số đo cho máy hay lens này.
    Unknown,
    /// Đúng lens, nhưng ảnh đã bị cắt hoặc đổi cỡ.
    Resized,
}

/// `size` là cỡ ảnh, dọc hay ngang đều được. `raw` là điểm ảnh thẳng từ cảm biến, chưa ai sửa gì.
pub fn find(info: &Info, size: (usize, usize), raw: bool) -> (Option<Fix>, Help) {
    let measured = measured();
    let name = info.lens.as_deref().filter(|name| name.replace(' ', "").to_lowercase().contains(LENS));
    let (Some(name), Some(focal)) = (name, info.shot.focal) else { return (None, Help::Unknown) };
    if info.camera.as_deref() != Some(&measured.camera) {
        return (None, Help::Unknown);
    }
    if !SIZES.contains(&(size.0.max(size.1), size.0.min(size.1))) {
        return (None, Help::Resized);
    }
    // Ảnh không ghi thì chỉ nắn: M3 thường tự sửa góc và viền màu mà để nguyên độ méo.
    let unknown = Done { corners: true, fringe: true, bend: false };
    let done = if raw { Done::default() } else { info.done.unwrap_or(unknown) };
    let fix = Fix::new(focal, info.shot.aperture, done);
    let help = Help::Ready {
        name: name.into(),
        bend: fix.bend.is_some(),
        corners: fix.corners.is_some(),
        fringe: fix.fringe.is_some(),
    };
    if fix.is_none() { (None, Help::Done) } else { (Some(fix), help) }
}

/// Giá trị ở `at` giữa các mức đã đo, xếp tăng dần. Ngoài khoảng thì lấy mức gần nhất.
fn between<const N: usize>(rows: impl Iterator<Item = (f32, [f32; N])>, at: f32) -> [f32; N] {
    let mut below: Option<(f32, [f32; N])> = None;
    for (place, row) in rows {
        if place >= at {
            let Some((from, start)) = below else { return row };
            let part = (at - from) / (place - from);
            return std::array::from_fn(|i| start[i] + (row[i] - start[i]) * part);
        }
        below = Some((place, row));
    }
    below.map_or([0.0; N], |(_, row)| row)
}

impl Fix {
    fn new(focal: f32, aperture: Option<f32>, done: Done) -> Self {
        let measured = measured();
        let fringe = (!done.fringe).then(|| {
            let rows =
                measured.fringe.iter().map(|row| (row.focal, [row.red[0], row.red[1], row.blue[0], row.blue[1]]));
            let [b, v, bb, vb] = between(rows, focal);
            [[b, v], [bb, vb]]
        });
        // Khẩu độ đi theo cấp số nhân, nên chia khoảng theo log. Ảnh không ghi khẩu độ thì để nguyên góc.
        let corners = aperture.filter(|_| !done.corners).map(|aperture| {
            let groups = measured.corners.chunk_by(|a, b| a.focal == b.focal);
            let at = |group: &[Corners]| between(group.iter().map(|row| (row.aperture.ln(), row.k)), aperture.ln());
            between(groups.map(|group| (group[0].focal, at(group))), focal)
        });
        let bend = (!done.bend).then(|| between(measured.distortion.iter().map(|row| (row.focal, row.k)), focal));
        let mut fix = Self { bend, fringe, corners, scale: 1.0 };
        // Mép ảnh nằm từ 1 (giữa cạnh dài) tới góc. Điểm nào ở đó cũng phải lấy mẫu từ trong ảnh.
        let fits = |fix: &Fix| (0..=100).all(|i| fix.ratio(1.0 + (CORNER - 1.0) * i as f32 / 100.0) <= 1.0 + 1e-6);
        let (mut low, mut high) = (0.8, 1.2);
        for _ in 0..24 {
            fix.scale = (low + high) / 2.0;
            *(if fits(&fix) { &mut low } else { &mut high }) = fix.scale;
        }
        fix.scale = low;
        fix
    }

    fn is_none(&self) -> bool {
        self.bend.is_none() && self.fringe.is_none() && self.corners.is_none()
    }

    /// Bán kính trên ảnh gốc gấp mấy lần bán kính `r` trên ảnh đã sửa.
    fn ratio(&self, r: f32) -> f32 {
        // Công thức chỉ đúng trong ảnh; ra ngoài thì giữ tỉ lệ ở góc để vẫn đi ngược được.
        let r = r.min(CORNER) * self.scale;
        let Some([a, b, c]) = self.bend else { return self.scale };
        self.scale * (((a * r + b) * r + c) * r + 1.0 - a - b - c)
    }

    /// Chỗ trên ảnh gốc của một điểm trên ảnh đã sửa.
    pub fn source(&self, [x, y]: At) -> At {
        let ratio = self.ratio(x.hypot(y));
        [x * ratio, y * ratio]
    }

    /// Chỗ của kênh đỏ và kênh lam trên ảnh gốc, khi kênh lục ở `at`.
    pub fn fringes(&self, [x, y]: At) -> Option<[At; 2]> {
        let r2 = x * x + y * y;
        self.fringe.map(|both| {
            both.map(|[b, v]| {
                let ratio = b * r2 + v;
                [x * ratio, y * ratio]
            })
        })
    }

    /// Ánh sáng ở `at` của ảnh gốc cần tăng mấy lần để bằng giữa ảnh.
    pub fn light(&self, [x, y]: At) -> f32 {
        let Some([k1, k2, k3]) = self.corners else { return 1.0 };
        let r2 = ((x * x + y * y) / (CORNER * CORNER)).min(1.0);
        1.0 / (1.0 + ((k3 * r2 + k2) * r2 + k1) * r2)
    }

    /// Ngược của `source`.
    pub fn shown(&self, [x, y]: At) -> At {
        let wanted = x.hypot(y);
        if wanted == 0.0 {
            return [x, y];
        }
        // Bán kính tăng đều, nên chia đôi khoảng là ra.
        let (mut low, mut high) = (0.0, wanted * 2.0);
        for _ in 0..30 {
            let middle = (low + high) / 2.0;
            *(if middle * self.ratio(middle) < wanted { &mut low } else { &mut high }) = middle;
        }
        [x * low / wanted, y * low / wanted]
    }
}

/// Đọc phần máy đã sửa từ MakerNote của Canon. `tiff` là cả khối EXIF, `at` là chỗ của MakerNote:
/// mọi vị trí bên trong tính từ đầu khối. File lạ có thể mang bất kỳ số nào.
pub fn read_done(tiff: &[u8], at: usize) -> Option<Done> {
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
        (0..u16_at(at)? as usize).map(|i| first.saturating_add(12 * i)).find(|entry| u16_at(*entry) == Some(0x4016))?;
    // Tám số 32 bit; số đầu là độ dài tính bằng byte.
    let (kind, count) = (u16_at(entry + 2)?, u32_at(entry + 4)?);
    let list = u32_at(entry + 8)? as usize;
    if !matches!(kind, 4 | 9) || count < 8 || u32_at(list)? < 32 {
        return None;
    }
    let is_on = |i: usize| Some(u32_at(list.checked_add(4 * i)?)? != 0);
    Some(Done { corners: is_on(5)?, fringe: is_on(6)?, bend: is_on(7)? })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::photo::Shot;

    fn info(lens: &str, focal: f32) -> Info {
        Info {
            camera: Some("Canon EOS M3".into()),
            lens: Some(lens.into()),
            shot: Shot { focal: Some(focal), aperture: Some(5.6), ..Shot::default() },
            ..Info::default()
        }
    }

    const LENS: &str = "Canon EF-M15-45mm f/3.5-6.3 IS STM";
    const LARGE: (usize, usize) = (6000, 4000);

    #[test]
    fn bends_follow_the_measurements() {
        let fix = |focal: f32| find(&info(LENS, focal), LARGE, true).0.expect("lens có số đo");
        // Tính riêng từ công thức của Lensfun: r = 1,5 ở giữa cạnh phải.
        for (focal, wanted) in [(15.0, 1.46815), (18.0, 1.48724), (45.0, 1.49133)] {
            let [x, y] = fix(focal).source([1.5, 0.0]);
            assert!((x - wanted).abs() < 1e-3 && y == 0.0, "{focal}mm: {x}");
        }
        let edge: Vec<At> = (0..=60)
            .flat_map(|i| {
                let part = i as f32 / 30.0 - 1.0;
                [[1.5 * part, 1.0], [1.5, part]]
            })
            .collect();
        let mut before: Option<At> = None;
        for tenth in 150..=450 {
            let fix = fix(tenth as f32 / 10.0);
            for at in &edge {
                let [x, y] = fix.source(*at);
                assert!(x.abs() <= 1.5 + 1e-4 && y.abs() <= 1.0 + 1e-4, "{tenth}: {at:?} ra ngoài ảnh: {x} {y}");
            }
            // Mỗi phần mười milimét chỉ đổi rất ít.
            let corner = fix.source([1.5, 1.0]);
            if let Some(before) = before {
                assert!((corner[0] - before[0]).abs() < 0.004, "{tenth}: {before:?} {corner:?}");
            }
            before = Some(corner);
            for at in [[0.0, 0.0], [0.3, -0.2], [1.2, 0.9], [-1.5, 1.0], [2.5, -1.5]] {
                let back = fix.shown(fix.source(at));
                assert!((back[0] - at[0]).hypot(back[1] - at[1]) < 1e-3, "{tenth}: {at:?} {back:?}");
            }
        }
        // Ngoài khoảng đã đo thì dùng mức gần nhất.
        assert_eq!(fix(14.0), fix(15.0));
    }

    #[test]
    fn knows_what_is_left_to_fix() {
        let camera = |corners, fringe, bend| Some(Done { corners, fringe, bend });
        let help = |done, size, raw| find(&Info { done, ..info(LENS, 45.0) }, size, raw).1;
        let ready = |bend, corners, fringe| Help::Ready { name: LENS.into(), bend, corners, fringe };
        assert_eq!(help(camera(true, true, false), LARGE, false), ready(true, false, false));
        assert_eq!(help(camera(true, true, false), (480, 720), false), ready(true, false, false), "ảnh dọc");
        assert_eq!(help(None, LARGE, false), ready(true, false, false), "không biết thì không đụng tới góc");
        assert_eq!(help(camera(true, true, true), LARGE, false), Help::Done);
        for size in [(5999, 4000), (3000, 2000), (5328, 4000)] {
            assert_eq!(help(None, size, false), Help::Resized, "{size:?}");
        }

        let other = |info: Info| assert_eq!(find(&info, LARGE, false), (None, Help::Unknown));
        other(info("EF-M22mm f/2 STM", 22.0));
        other(Info::default());
        other(Info { camera: Some("Canon EOS M50".into()), ..info(LENS, 15.0) });
        other(Info { shot: Shot::default(), ..info(LENS, 15.0) });

        // MakerNote: một mục 0x4016 với tám số, mà số thứ sáu tới thứ tám là ba phần đã sửa.
        let mut note = vec![0; 4];
        note.extend(1u16.to_le_bytes());
        note.extend([0x16, 0x40, 9, 0, 8, 0, 0, 0, 22, 0, 0, 0, 0, 0, 0, 0]);
        note.extend([32i32, 0, 1, 0, 1, 1, 0, 1].iter().flat_map(|v| v.to_le_bytes()));
        let done = Done { corners: true, fringe: false, bend: true };
        assert_eq!(read_done(&note, 4), None, "chưa có đầu TIFF thì không biết thứ tự byte");
        note[..2].copy_from_slice(b"II");
        assert_eq!(read_done(&note, 4), Some(done));
        // Đứt ở đâu cũng không dừng app.
        for end in 0..note.len() {
            assert_eq!(read_done(&note[..end], 4), None, "{end}");
        }
        assert_eq!(read_done(&note, usize::MAX), None);
        note[14..18].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(read_done(&note, 4), None);
    }
}
