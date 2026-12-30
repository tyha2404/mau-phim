//! Xem cả thư mục: tấm nào chụp gần giống nhau, tấm nào nét nhất, tấm nào có thể bị mờ.
//! Chỉ để gợi ý. Mọi ngưỡng được chọn trên ảnh thật: specs/017-best-shots/research.md.

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

use image::{GrayImage, RgbImage, imageops};

use crate::{Result, photo};

/// Cạnh của bản tí hon dùng để so hai ảnh.
const TINY: u32 = 12;
/// Giống hơn mức này thì cùng một loạt.
const ALIKE: f32 = 0.82;
/// Hai ảnh của một loạt chụp cách nhau không quá chừng này giây.
const APART: i64 = 120;
/// Nét dưới chừng này lần tấm nét nhất thì mắt thấy được là kém hơn.
const SOFTER: f32 = 0.85;
/// Dưới mức này thì mờ nặng, không cần ảnh khác để so.
const BLURRY: f32 = 0.13;
/// Đo độ nét ở cạnh dài này, để ảnh từ máy khác nhau so được và nhiễu hạt bớt lẫn vào chi tiết.
const MEASURED: u32 = 2400;
const TILE: usize = 60;
/// Khoảng cách để thấy các mảng lớn, khi ảnh đã mất hết chi tiết nhỏ.
const WIDE: usize = 16;

/// Những gì cần nhớ về một ảnh để so với ảnh khác.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    tiny: Vec<f32>,
    tall: bool,
    /// Giây, theo giờ máy ảnh; chỉ để trừ cho nhau.
    taken: Option<i64>,
    /// `None` khi ảnh có quá ít chi tiết để nói gì.
    sharp: Option<f32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Nét nhất trong loạt của nó.
    Best,
    /// Gần như tấm nét nhất.
    Similar,
    /// Kém nét hơn thấy rõ so với tấm nét nhất.
    Softer,
    /// Mờ nặng, dù đứng một mình hay trong loạt.
    Blurry,
}

pub fn look(path: &Path) -> Result<Look> {
    let (image, tall) = photo::open_shown(path)?;
    let taken = photo::info(path).taken.as_deref().and_then(seconds);
    Ok(Look { tiny: tiny(&image), tall, taken, sharp: sharpness(&image) })
}

/// Nhãn của từng ảnh, theo thứ tự tên. Ảnh đứng riêng mà không mờ thì không có nhãn.
pub fn judge(photos: &[(PathBuf, Option<Look>)]) -> HashMap<PathBuf, Verdict> {
    let mut verdicts = HashMap::new();
    for group in groups(shots(photos)) {
        let clear = |shot: &Shot| shot.sharp.filter(|sharp| *sharp >= BLURRY);
        let best = group.iter().filter_map(clear).reduce(f32::max);
        let mut chosen = false;
        for shot in &group {
            let verdict = match (shot.sharp, best) {
                (Some(sharp), _) if sharp < BLURRY => Verdict::Blurry,
                // Đứng riêng, hoặc cả loạt không có gì để đo: không có gì để nói.
                _ if group.len() == 1 => continue,
                (_, None) => continue,
                (Some(sharp), Some(best)) if sharp == best && !std::mem::replace(&mut chosen, true) => Verdict::Best,
                (Some(sharp), Some(best)) if sharp < best * SOFTER => Verdict::Softer,
                _ => Verdict::Similar,
            };
            verdicts.extend(shot.files.iter().map(|file| (file.to_path_buf(), verdict)));
        }
    }
    verdicts
}

/// Một lần bấm máy: một file, hoặc cả RAW lẫn JPEG cùng tên.
struct Shot<'a> {
    files: Vec<&'a Path>,
    look: &'a Look,
    sharp: Option<f32>,
}

fn shots(photos: &[(PathBuf, Option<Look>)]) -> Vec<Shot<'_>> {
    let mut shots: Vec<Shot> = Vec::new();
    for (path, look) in photos {
        let Some(look) = look else { continue };
        match shots.last_mut().filter(|shot| shot.files[0].file_stem() == path.file_stem()) {
            Some(shot) => {
                shot.files.push(path);
                shot.sharp = [shot.sharp, look.sharp].into_iter().flatten().reduce(f32::max);
            }
            None => shots.push(Shot { files: vec![path], look, sharp: look.sharp }),
        }
    }
    shots
}

/// Các loạt chụp liền nhau và gần giống nhau. Mỗi ảnh so với ảnh ngay trước nó.
fn groups(shots: Vec<Shot>) -> Vec<Vec<Shot>> {
    let mut groups: Vec<Vec<Shot>> = Vec::new();
    for shot in shots {
        match groups.last_mut().filter(|group| group.last().is_some_and(|last| are_alike(last.look, shot.look))) {
            Some(group) => group.push(shot),
            None => groups.push(vec![shot]),
        }
    }
    groups
}

fn are_alike(a: &Look, b: &Look) -> bool {
    // Ảnh không ghi giờ thì chỉ còn hình để so.
    let near = a.taken.zip(b.taken).is_none_or(|(a, b)| (a - b).abs() <= APART);
    let alike = a.tiny.iter().zip(&b.tiny).map(|(a, b)| a * b).sum::<f32>() / a.tiny.len() as f32;
    a.tall == b.tall && near && alike > ALIKE
}

/// "2026-12-27 18:03:05" thành số giây, đủ để trừ hai ảnh chụp gần nhau.
fn seconds(taken: &str) -> Option<i64> {
    let parts: Vec<i64> = taken.split([' ', ':', '-']).map(|part| part.parse().ok()).collect::<Option<_>>()?;
    let [year, month, day, hour, minute, second] = parts[..] else { return None };
    Some((((year * 12 + month) * 31 + day) * 24 + hour) * 3600 + minute * 60 + second)
}

fn tiny(image: &RgbImage) -> Vec<f32> {
    let small = imageops::thumbnail(image, TINY, TINY);
    let values: Vec<f32> = small.as_raw().iter().map(|v| *v as f32 / 255.0).collect();
    // Bỏ chênh sáng chung, để hai tấm chỉ khác độ phơi vẫn là giống nhau.
    let mean = values.iter().sum::<f32>() / values.len() as f32;
    let spread = (values.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / values.len() as f32).sqrt().max(0.02);
    values.iter().map(|v| (v - mean) / spread).collect()
}

/// Chi tiết mảnh so với chi tiết thô, ở những ô rõ nhất: nền mờ có chủ ý không làm ảnh bị coi là mờ.
fn sharpness(image: &RgbImage) -> Option<f32> {
    let scale = (MEASURED as f32 / image.width().max(image.height()) as f32).min(1.0);
    let side = |v: u32| ((v as f32 * scale) as u32).max(1);
    let grey: GrayImage = imageops::grayscale(&imageops::thumbnail(image, side(image.width()), side(image.height())));
    let (width, height) = (grey.width() as usize, grey.height() as usize);
    let at = |x: usize, y: usize| grey.as_raw()[y * width + x] as f32;
    let (mut tiles, mut hazy) = (Vec::new(), 0);
    for top in (0..height.saturating_sub(TILE + WIDE)).step_by(TILE) {
        for left in (0..width.saturating_sub(TILE + WIDE)).step_by(TILE) {
            let (mut fine, mut rough, mut wide) = (0.0, 0.0, 0.0);
            for y in (top..top + TILE).step_by(2) {
                for x in (left..left + TILE).step_by(2) {
                    let here = at(x, y);
                    fine += (at(x + 1, y) - here).powi(2) + (at(x, y + 1) - here).powi(2);
                    rough += (at(x + 4, y) - here).powi(2) + (at(x, y + 4) - here).powi(2);
                    wide += (at(x + WIDE, y) - here).powi(2) + (at(x, y + WIDE) - here).powi(2);
                }
            }
            // Ô phẳng như trời hay tường không nói gì về độ nét.
            let seen = |sum: f32| sum / (TILE * TILE / 4) as f32 > 60.0;
            if seen(rough) {
                tiles.push(fine / rough);
            } else if seen(wide) {
                hazy += 1;
            }
        }
    }
    if tiles.len() < 4 {
        // Không có cạnh nào rõ. Vẫn thấy các mảng lớn thì là mất nét; không thấy gì thì là trời hay tường.
        return (hazy >= 4).then_some(0.0);
    }
    tiles.sort_by(|a, b| b.total_cmp(a));
    let top = (tiles.len() / 10).max(4);
    Some(tiles[..top].iter().sum::<f32>() / top as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Một ảnh của cảnh số `scene`, chụp ở giây `at`.
    fn shot(scene: usize, at: i64, sharp: impl Into<Option<f32>>) -> Option<Look> {
        // Hai cảnh khác nhau thì không giống nhau chút nào.
        let tiny = (0..432).map(|i| if (i >> scene) & 1 == 0 { 1.0 } else { -1.0 }).collect();
        Some(Look { tiny, tall: false, taken: Some(at), sharp: sharp.into() })
    }

    fn judged(photos: &[(&str, Option<Look>)]) -> Vec<Option<Verdict>> {
        let photos: Vec<_> = photos.iter().map(|(name, look)| (PathBuf::from(name), look.clone())).collect();
        let verdicts = judge(&photos);
        photos.iter().map(|(path, _)| verdicts.get(path).copied()).collect()
    }

    #[test]
    fn groups_get_one_best() {
        use Verdict::*;

        let burst = [
            ("1.JPG", shot(0, 0, 0.30)),
            ("2.JPG", shot(1, 60, 0.28)),
            ("3.JPG", shot(1, 61, 0.30)),
            ("4.JPG", shot(1, 170, 0.20)),
            ("5.JPG", shot(1, 175, 0.09)),
            ("6.JPG", shot(2, 180, 0.09)),
            ("7.JPG", shot(3, 190, None)),
        ];
        let wanted = [None, Some(Similar), Some(Best), Some(Softer), Some(Blurry), Some(Blurry), None];
        assert_eq!(judged(&burst), wanted);
        // EC9: dọn mất tấm nét nhất thì tấm kế thành nét nhất; còn một tấm thì hết nhãn.
        assert_eq!(judged(&[burst[1].clone(), burst[3].clone()]), [Some(Best), Some(Softer)]);
        assert_eq!(judged(&burst[1..2]), [None]);

        // EC1: nét như nhau.
        let even = [("1.JPG", shot(0, 0, 0.3)), ("2.JPG", shot(0, 1, 0.3)), ("3.JPG", shot(0, 2, 0.299))];
        let verdicts = judged(&even);
        assert_eq!(verdicts.iter().filter(|v| **v == Some(Best)).count(), 1);
        assert_eq!(verdicts.iter().filter(|v| **v == Some(Similar)).count(), 2);
        // EC2: mờ cả loạt.
        let blurry = [("1.JPG", shot(0, 0, 0.10)), ("2.JPG", shot(0, 1, 0.08))];
        assert_eq!(judged(&blurry), [Some(Blurry), Some(Blurry)]);
        // Không đo được độ nét thì không nói tấm nào nét nhất.
        assert_eq!(judged(&[("1.JPG", shot(0, 0, None)), ("2.JPG", shot(0, 1, None))]), [None, None]);

        // EC3: RAW và JPEG của cùng một tấm, đứng riêng rồi nằm trong loạt.
        let pair = [("1.CR2", shot(0, 0, 0.3)), ("1.JPG", shot(0, 0, 0.31))];
        assert_eq!(judged(&pair), [None, None]);
        let more = [pair[0].clone(), pair[1].clone(), ("2.CR2", shot(0, 1, 0.2)), ("2.JPG", shot(0, 1, 0.21))];
        assert_eq!(judged(&more), [Some(Best), Some(Best), Some(Softer), Some(Softer)]);

        // EC10: cách xa nhau, hoặc khác chiều. File hỏng ở giữa thì bỏ qua.
        assert_eq!(judged(&[("1.JPG", shot(0, 0, 0.3)), ("2.JPG", shot(0, 121, 0.3))]), [None, None]);
        let tall = shot(0, 1, 0.3).map(|look| Look { tall: true, ..look });
        assert_eq!(judged(&[("1.JPG", shot(0, 0, 0.3)), ("2.JPG", tall)]), [None, None]);
        let broken = [("1.JPG", shot(0, 0, 0.3)), ("2.JPG", None), ("3.JPG", shot(0, 1, 0.2))];
        assert_eq!(judged(&broken), [Some(Best), None, Some(Softer)]);
        assert_eq!(judged(&[]), []);
    }

    #[test]
    fn alike_means_the_same_scene() {
        use Verdict::*;

        // Khác một phần hai mươi thì vẫn là một cảnh; khác một phần bảy thì không.
        let changed = |every: usize| {
            let mut look = shot(0, 1, 0.3).unwrap();
            look.tiny.iter_mut().step_by(every).for_each(|v| *v = -*v);
            Some(look)
        };
        let first = ("1.JPG", shot(0, 0, 0.31));
        assert_eq!(judged(&[first.clone(), ("2.JPG", changed(20))]), [Some(Best), Some(Similar)]);
        assert_eq!(judged(&[first.clone(), ("2.JPG", changed(7))]), [None, None]);
        // Ảnh không ghi giờ chụp thì so bằng hình.
        let timeless = shot(0, 0, 0.3).map(|look| Look { taken: None, ..look });
        assert_eq!(judged(&[first, ("2.JPG", timeless)]), [Some(Best), Some(Similar)]);
        // RAW và JPEG cùng tên: lấy file nét hơn để so với tấm khác.
        let pair = [("1.CR2", shot(0, 0, 0.2)), ("1.JPG", shot(0, 0, 0.3)), ("2.JPG", shot(0, 1, 0.22))];
        assert_eq!(judged(&pair), [Some(Best), Some(Best), Some(Softer)]);
        // Tấm duy nhất đo được lại mờ: không lấy nó làm chuẩn cho tấm không đo được.
        assert_eq!(judged(&[("1.JPG", shot(0, 0, 0.1)), ("2.JPG", shot(0, 1, None))]), [Some(Blurry), None]);

        // Cùng cảnh mà tối đi một nửa vẫn là giống nhau; hai cảnh khác nhau cùng sáng thì không.
        let scene = |seed: u32, light: f32| {
            let image = RgbImage::from_fn(1200, 800, |x, y| {
                image::Rgb([(texture(x / 60 + seed, y / 60) as f32 * light) as u8; 3])
            });
            Look { tiny: tiny(&image), ..shot(0, 0, 0.3).unwrap() }
        };
        assert!(are_alike(&scene(0, 1.0), &scene(0, 0.5)));
        assert!(!are_alike(&scene(0, 1.0), &scene(900, 1.0)));

        // Loạt chụp vắt qua nửa đêm.
        let time = |text| seconds(text).unwrap();
        assert_eq!(time("2026-12-28 00:00:10") - time("2026-12-27 23:59:30"), 40);
        // Cùng ngày giờ nhưng khác tháng thì không phải một loạt.
        assert!(time("2026-12-27 10:00:00") - time("2026-11-27 10:00:00") > APART);
        assert_eq!(seconds("không rõ"), None);
    }

    /// Hoa văn nhiều chi tiết, mỗi chấm rộng 3 điểm.
    fn texture(x: u32, y: u32) -> u8 {
        let mut h = (x / 3).wrapping_mul(0x9E37_79B1) ^ (y / 3).wrapping_mul(0x85EB_CA77);
        h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
        40 + ((h ^ (h >> 13)) % 176) as u8
    }

    /// Nhoè `size` điểm theo cả hai chiều, hoặc chỉ theo chiều ngang như khi rung tay.
    fn blurred(image: &RgbImage, size: u32, tall: u32) -> RgbImage {
        let (width, height) = image.dimensions();
        RgbImage::from_fn(width, height, |x, y| {
            let near = (0..size * tall).map(|k| ((x + k % size).min(width - 1), (y + k / size).min(height - 1)));
            let sum: u32 = near.map(|(x, y)| image.get_pixel(x, y).0[1] as u32).sum();
            image::Rgb([(sum / (size * tall)) as u8; 3])
        })
    }

    #[test]
    fn blur_lowers_sharpness() {
        let crisp = RgbImage::from_fn(1200, 800, |x, y| image::Rgb([texture(x, y); 3]));
        let sharp = sharpness(&crisp).expect("đủ chi tiết");
        let shaken = sharpness(&blurred(&crisp, 5, 1)).unwrap();
        assert!(shaken < sharp * SOFTER && sharp > BLURRY, "{sharp} {shaken}");
        // Nhoè nặng thì mờ hẳn, hoặc không còn chi tiết nào để đo.
        assert!(sharpness(&blurred(&crisp, 11, 11)).is_none_or(|v| v < BLURRY));

        // Cùng một ảnh từ máy nhiều điểm ảnh hơn thì vẫn nét như nhau.
        let at = |size: u32| {
            RgbImage::from_fn(2400 * size, 1600 * size, |x, y| image::Rgb([texture(x / size, y / size); 3]))
        };
        let (one, two) = (sharpness(&at(1)).unwrap(), sharpness(&at(2)).unwrap());
        assert!((one - two).abs() < one * 0.02, "{one} {two}");

        // EC4: nền mờ có chủ ý, chỉ một phần năm ảnh là nét.
        let soft = blurred(&crisp, 9, 9);
        let portrait =
            RgbImage::from_fn(1200, 800, |x, y| *if (480..720).contains(&x) { &crisp } else { &soft }.get_pixel(x, y));
        assert!(sharpness(&portrait).unwrap() > sharp * SOFTER);
        // Mất nét tới mức không còn cạnh nào, nhưng vẫn thấy các mảng lớn của cảnh: vẫn là mờ.
        let scene = RgbImage::from_fn(1200, 800, |x, y| image::Rgb([texture((x + 1) / 60, (y + 1) / 60); 3]));
        assert!(sharpness(&scene).unwrap() > BLURRY);
        let lost = imageops::blur(&scene, 16.0);
        assert!(sharpness(&lost).is_some_and(|v| v < BLURRY), "{:?}", sharpness(&lost));
        // Trời hay tường trống: không kết luận gì.
        let sky = RgbImage::from_fn(1200, 800, |_, y| image::Rgb([120, 160, 200 + (y / 40) as u8]));
        assert_eq!(sharpness(&sky), None);
    }
}
