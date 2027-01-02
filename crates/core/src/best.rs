//! Xem cả thư mục: tấm nào chụp gần giống nhau, tấm nào nét nhất, tấm nào có thể bị mờ.
//! Chỉ để gợi ý. Mọi ngưỡng được chọn trên ảnh thật: specs/017-best-shots/research.md.

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

use image::{GrayImage, RgbImage, codecs::jpeg::JpegEncoder, imageops};

use crate::{Error, Result, focus::Focus, photo};

/// Cạnh của bản tí hon dùng để so hai ảnh.
const TINY: usize = 24;
/// Thử xê hai bản tí hon tới chừng này ô mỗi chiều: cầm tay thì khung hình không đứng yên.
const SHIFT: isize = 3;
/// Giống hơn mức này thì cùng một loạt.
const ALIKE: f32 = 0.80;
/// Một loạt còn nhận thêm ảnh khi tấm cuối của nó cách không quá chừng này tấm, nên tấm chen giữa không cắt loạt.
const REACH: usize = 3;
/// Hai ảnh của một loạt chụp cách nhau không quá chừng này giây.
const APART: i64 = 120;
/// Nét dưới chừng này lần tấm nét nhất thì mắt thấy được là kém hơn.
const SOFTER: f32 = 0.85;
/// Dưới mức này thì mờ nặng, không cần ảnh khác để so.
const BLURRY: f32 = 0.13;
/// Đo độ nét ở cạnh dài này, để ảnh từ máy khác nhau so được và nhiễu hạt bớt lẫn vào chi tiết.
const MEASURED: u32 = 3000;
const TILE: usize = 60;
/// Vùng đem so không hẹp hơn chừng này phần mỗi cạnh ảnh: ít ô quá thì số đo nhảy lung tung.
const NARROWEST: f32 = 0.2;
/// Khoảng cách để thấy các mảng lớn, khi ảnh đã mất hết chi tiết nhỏ.
const WIDE: usize = 16;

/// Những gì cần nhớ về một ảnh để so với ảnh khác.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Look {
    /// Bản xám 24×24, để so cảnh.
    tiny: Vec<u8>,
    tall: bool,
    /// Giây, theo giờ máy ảnh; chỉ để trừ cho nhau.
    taken: Option<i64>,
    tiles: Tiles,
    /// Vùng máy đã lấy nét, khi ảnh ghi lại.
    focus: Option<Focus>,
}

/// Lưới ô của ảnh đo, mỗi ô một byte: `EMPTY`, `HAZY`, hoặc tỉ số nét.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
struct Tiles {
    /// Cỡ ảnh đo, để biết mỗi ô nằm ở đâu.
    width: usize,
    height: usize,
    cells: Vec<u8>,
}

/// Ô phẳng như trời hay tường không nói gì về độ nét.
const EMPTY: u8 = 0;
/// Không còn cạnh nhỏ nào nhưng vẫn thấy mảng lớn: dấu hiệu mất nét.
const HAZY: u8 = 1;
/// Tỉ số lớn nhất ghi được, và số bậc của thang. Nhiễu hạt cho tỉ số khoảng 1.
const MOST: f32 = 1.5;
const STEPS: f32 = 253.0;

fn code(ratio: f32) -> u8 {
    2 + ((ratio / MOST).clamp(0.0, 1.0) * STEPS).round() as u8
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

/// AI thấy một tấm nét tới đâu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Grade {
    Sharp,
    /// Rung hoặc lệch nét nhẹ.
    Soft,
    Blurry,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Opinion {
    pub grade: Grade,
    pub why: String,
}

pub type Opinions = HashMap<PathBuf, Opinion>;

/// Nhiều tấm nhất trong một lần hỏi AI.
pub const ASKED: usize = 8;

/// Nhãn của app đã tính cả ý kiến của AI. AI thấy nét thì tấm bị ghi kém thành "Tương tự"; thấy mờ hẳn thì
/// tấm app coi là nét thành "Kém nét"; thấy hơi mờ thì không đổi, vì AI bắt rung nhẹ thất thường.
pub fn judge_with(photos: &[(PathBuf, Option<Look>)], opinions: &Opinions) -> HashMap<PathBuf, Verdict> {
    let mut verdicts = HashMap::new();
    for group in groups(shots(photos)) {
        let mut judged = first_opinion(&group);
        if group.len() > 1 {
            let grades: Vec<_> = group.iter().map(|shot| grade(&shot.files, opinions)).collect();
            second_opinion(&group, &grades, &mut judged);
        }
        for (shot, verdict) in group.iter().zip(judged) {
            if let Some(verdict) = verdict {
                verdicts.extend(shot.files.iter().map(|file| (file.to_path_buf(), verdict)));
            }
        }
    }
    verdicts
}

fn grade(files: &[&Path], opinions: &Opinions) -> Option<Grade> {
    files.iter().find_map(|file| opinions.get(*file)).map(|opinion| opinion.grade)
}

fn second_opinion(group: &[Shot], grades: &[Option<Grade>], judged: &mut [Option<Verdict>]) {
    for (verdict, grade) in judged.iter_mut().zip(grades) {
        *verdict = match (*verdict, *grade) {
            (Some(Verdict::Softer | Verdict::Blurry), Some(Grade::Sharp)) => Some(Verdict::Similar),
            (Some(Verdict::Best | Verdict::Similar), Some(Grade::Blurry)) => Some(Verdict::Softer),
            (verdict, _) => verdict,
        };
    }
    // Loạt mất tấm nét nhất thì tấm "Tương tự" rõ nhất lên thay.
    if judged.contains(&Some(Verdict::Best)) {
        return;
    }
    let scores = compared(group);
    let next = (0..group.len())
        .filter(|at| judged[*at] == Some(Verdict::Similar) && grades[*at] != Some(Grade::Blurry))
        .max_by(|a, b| scores[*a].unwrap_or(0.0).total_cmp(&scores[*b].unwrap_or(0.0)));
    if let Some(next) = next {
        judged[next] = Some(Verdict::Best);
    }
}

/// Các lần hỏi còn lại: mỗi lần là các tấm của một loạt, mỗi tấm là các file của nó.
pub fn asks(photos: &[(PathBuf, Option<Look>)], opinions: &Opinions) -> Vec<Vec<Vec<PathBuf>>> {
    let mut asks = Vec::new();
    for group in groups(shots(photos)).into_iter().filter(|group| group.len() > 1) {
        for part in group.chunks(ASKED) {
            if part.iter().any(|shot| grade(&shot.files, opinions).is_none()) {
                asks.push(part.iter().map(|shot| shot.files.iter().map(|file| file.to_path_buf()).collect()).collect());
            }
        }
    }
    asks
}

/// Cạnh của phần vuông gửi cho AI: đủ nhỏ để AI thấy từng điểm ảnh.
const CROP: u32 = 1000;

/// Phần quanh chỗ lấy nét ở độ phân giải thật, mã hoá lại nên không mang thông tin chụp.
pub fn crop(path: &Path) -> Result<Vec<u8>> {
    let (image, _) = photo::open_shown(path)?;
    let (x, y) = photo::info(path)
        .focus
        .map_or((0.5, 0.5), |focus| (focus.left + focus.width / 2.0, focus.top + focus.height / 2.0));
    let side = CROP.min(image.width()).min(image.height());
    let from = |centre: f32, whole: u32| ((centre * whole as f32) as u32).saturating_sub(side / 2).min(whole - side);
    let part = imageops::crop_imm(&image, from(x, image.width()), from(y, image.height()), side, side).to_image();
    let mut bytes = Vec::new();
    JpegEncoder::new_with_quality(&mut bytes, 90).encode_image(&part).map_err(|e| Error::Other(e.to_string()))?;
    Ok(bytes)
}

pub fn look(path: &Path) -> Result<Look> {
    let (image, tall) = photo::open_shown(path)?;
    let info = photo::info(path);
    let taken = info.taken.as_deref().and_then(seconds);
    Ok(Look { tiny: tiny(&image), tall, taken, tiles: tiles(&image), focus: info.focus })
}

/// Nhãn của từng ảnh, theo thứ tự tên. Ảnh đứng riêng mà không mờ thì không có nhãn.
pub fn judge(photos: &[(PathBuf, Option<Look>)]) -> HashMap<PathBuf, Verdict> {
    judge_with(photos, &Opinions::new())
}

/// Nhãn của từng tấm trong một loạt theo phép đo trên máy.
fn first_opinion(group: &[Shot]) -> Vec<Option<Verdict>> {
    let blurry = |shot: &Shot| shot.whole.is_some_and(|sharp| sharp < BLURRY) && !shot.sharp_where_focused();
    let scores = compared(group);
    let best = group.iter().zip(&scores).filter(|(shot, _)| !blurry(shot)).filter_map(|(_, score)| *score);
    let best = best.reduce(f32::max);
    let mut chosen = false;
    let verdict = |(shot, score): (&Shot, &Option<f32>)| match (*score, best) {
        _ if blurry(shot) => Some(Verdict::Blurry),
        // Đứng riêng, hoặc cả loạt không có gì để đo: không có gì để nói.
        _ if group.len() == 1 => None,
        (_, None) => None,
        (Some(sharp), Some(best)) if sharp == best && !std::mem::replace(&mut chosen, true) => Some(Verdict::Best),
        (Some(sharp), Some(best)) if sharp < best * SOFTER => Some(Verdict::Softer),
        _ => Some(Verdict::Similar),
    };
    group.iter().zip(&scores).map(verdict).collect()
}

/// Độ nét đem so của từng tấm trong loạt, đo trên cả ảnh. Riêng tấm mà máy ghi là đã lấy nét vào chỗ khác
/// thì đo ở vùng chung: nét vào nền phải thua nét vào chủ thể. Các tấm lấy nét cùng chỗ không so theo vùng,
/// vì người hay máy xê dịch một chút đã làm số đo ở một khung nhỏ nhảy nhiều.
fn compared(group: &[Shot]) -> Vec<Option<f32>> {
    let mut scores: Vec<_> = group.iter().map(|shot| shot.whole).collect();
    let Some(region) = (group.len() > 1).then(|| subject(group)).flatten() else { return scores };
    let missed: Vec<bool> = group.iter().map(|shot| shot.focus().is_some_and(|focus| !focus.meets(&region))).collect();
    let on_target = || group.iter().zip(&missed).filter(|(_, missed)| !**missed).map(|(shot, _)| shot);
    let there = on_target().filter_map(|shot| sharpest(&shot.looks, Some(region))).reduce(f32::max);
    let whole = on_target().filter_map(|shot| shot.whole).reduce(f32::max);
    let Some((there, whole)) = there.zip(whole) else { return scores };
    for ((score, shot), missed) in scores.iter_mut().zip(group).zip(&missed) {
        if let Some(sharp) = sharpest(&shot.looks, Some(region)).filter(|_| *missed) {
            // Quy về thang của cả ảnh; không bao giờ ngang tấm nét nhất.
            *score = Some(whole * (sharp / there).min(0.99));
        }
    }
    scores
}

/// Vùng máy lấy nét được nhiều tấm đồng ý nhất, hoà thì vùng gần giữa ảnh hơn; nới thêm một phần mười mỗi
/// cạnh, và không hẹp hơn `NARROWEST`.
fn subject(group: &[Shot]) -> Option<Focus> {
    let all: Vec<Focus> = group.iter().filter_map(Shot::focus).collect();
    let agreed = |one: &Focus| all.iter().filter(|other| one.meets(other)).count();
    let off = |one: &Focus| (one.left + one.width / 2.0 - 0.5).hypot(one.top + one.height / 2.0 - 0.5);
    let chosen = all.iter().max_by(|a, b| agreed(a).cmp(&agreed(b)).then(off(b).total_cmp(&off(a))))?;
    let grown = |start: f32, side: f32| {
        let wide = (side * 1.2).max(NARROWEST);
        (start + (side - wide) / 2.0, wide)
    };
    let ((left, width), (top, height)) = (grown(chosen.left, chosen.width), grown(chosen.top, chosen.height));
    Some(Focus { left, top, width, height })
}

/// Các file của từng loạt có từ hai lần bấm máy.
pub fn series(photos: &[(PathBuf, Option<Look>)]) -> Vec<Vec<PathBuf>> {
    let groups = groups(shots(photos)).into_iter().filter(|group| group.len() > 1);
    groups
        .map(|group| group.iter().flat_map(|shot| shot.files.iter().map(|file| file.to_path_buf())).collect())
        .collect()
}

/// Một lần bấm máy: một file, hoặc cả RAW lẫn JPEG cùng tên.
struct Shot<'a> {
    files: Vec<&'a Path>,
    /// Bản xem của từng file.
    looks: Vec<&'a Look>,
    /// Độ nét đo trên cả ảnh, của file nét nhất.
    whole: Option<f32>,
}

impl Shot<'_> {
    fn focus(&self) -> Option<Focus> {
        self.looks.iter().find_map(|look| look.focus)
    }

    /// Chỗ máy lấy nét vẫn rõ: hậu cảnh mờ chiếm gần hết khung thì ảnh cũng không phải ảnh mờ.
    fn sharp_where_focused(&self) -> bool {
        let region = subject(std::slice::from_ref(self));
        region.and_then(|region| sharpest(&self.looks, Some(region))).is_some_and(|sharp| sharp >= BLURRY)
    }
}

fn sharpest(looks: &[&Look], region: Option<Focus>) -> Option<f32> {
    looks.iter().filter_map(|look| look.tiles.score(region)).reduce(f32::max)
}

fn shots(photos: &[(PathBuf, Option<Look>)]) -> Vec<Shot<'_>> {
    let mut shots: Vec<Shot> = Vec::new();
    for (path, look) in photos {
        let Some(look) = look else { continue };
        match shots.last_mut().filter(|shot| shot.files[0].file_stem() == path.file_stem()) {
            Some(shot) => {
                shot.files.push(path);
                shot.looks.push(look);
                shot.whole = sharpest(&shot.looks, None);
            }
            None => shots.push(Shot { files: vec![path], looks: vec![look], whole: look.tiles.score(None) }),
        }
    }
    shots
}

/// Các loạt chụp gần nhau và gần giống nhau.
fn groups(shots: Vec<Shot>) -> Vec<Vec<Shot>> {
    // Mỗi loạt, và vị trí tấm cuối của nó.
    let mut groups: Vec<(usize, Vec<Shot>)> = Vec::new();
    for (at, shot) in shots.into_iter().enumerate() {
        let takes = |(last, group): &&mut (usize, Vec<Shot>)| {
            at - *last <= REACH && group.iter().rev().take(REACH).any(|each| are_alike(each.looks[0], shot.looks[0]))
        };
        match groups.iter_mut().rev().find(takes) {
            Some((last, group)) => {
                *last = at;
                group.push(shot);
            }
            None => groups.push((at, vec![shot])),
        }
    }
    groups.into_iter().map(|(_, group)| group).collect()
}

fn are_alike(a: &Look, b: &Look) -> bool {
    // Ảnh không ghi giờ thì chỉ còn hình để so.
    let near = a.taken.zip(b.taken).is_none_or(|(a, b)| (a - b).abs() <= APART);
    a.tall == b.tall && near && likeness(&a.tiny, &b.tiny) > ALIKE
}

/// Độ giống nhau cao nhất khi xê hai bản tí hon. Chỉ so phần chồng lên nhau, bỏ chênh sáng và tương phản.
fn likeness(a: &[u8], b: &[u8]) -> f32 {
    let side = TINY as isize;
    let shifted = |right: isize, down: isize| {
        let (mut count, mut sum_a, mut sum_b, mut both, mut aa, mut bb) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        for y in down.max(0)..side + down.min(0) {
            for x in right.max(0)..side + right.min(0) {
                let (one, two) = (a[(y * side + x) as usize], b[((y - down) * side + x - right) as usize]);
                let (one, two) = (f32::from(one), f32::from(two));
                count += 1.0;
                sum_a += one;
                sum_b += two;
                both += one * two;
                aa += one * one;
                bb += two * two;
            }
        }
        // Ảnh phẳng lì không có hình để so: không giống gì cả.
        let spread = |squares: f32, sum: f32| (squares / count - (sum / count).powi(2)).max(25.0);
        (both / count - sum_a * sum_b / (count * count)) / (spread(aa, sum_a) * spread(bb, sum_b)).sqrt()
    };
    let shifts = (-SHIFT..=SHIFT).flat_map(|down| (-SHIFT..=SHIFT).map(move |right| (right, down)));
    shifts.map(|(right, down)| shifted(right, down)).fold(f32::MIN, f32::max)
}

/// "2026-12-27 18:03:05" thành số giây, đủ để trừ hai ảnh chụp gần nhau.
fn seconds(taken: &str) -> Option<i64> {
    let parts: Vec<i64> = taken.split([' ', ':', '-']).map(|part| part.parse().ok()).collect::<Option<_>>()?;
    let [year, month, day, hour, minute, second] = parts[..] else { return None };
    Some((((year * 12 + month) * 31 + day) * 24 + hour) * 3600 + minute * 60 + second)
}

fn tiny(image: &RgbImage) -> Vec<u8> {
    grey_of(&imageops::thumbnail(image, TINY as u32, TINY as u32)).into_raw()
}

/// Độ sáng, cùng công thức với `imageops::grayscale` nhưng một vòng phẳng nên nhanh hơn nhiều.
fn grey_of(image: &RgbImage) -> GrayImage {
    let luma = |p: &[u8]| ((2126 * u32::from(p[0]) + 7152 * u32::from(p[1]) + 722 * u32::from(p[2])) / 10000) as u8;
    let grey = image.as_raw().as_chunks::<3>().0.iter().map(|p| luma(p)).collect();
    GrayImage::from_raw(image.width(), image.height(), grey).expect("đủ một điểm cho mỗi ảnh")
}

fn tiles_along(side: usize) -> usize {
    side.saturating_sub(TILE + WIDE).div_ceil(TILE)
}

/// Thu nhỏ bằng trung bình. Về đúng một nửa (ảnh 24 MP) thì cộng từng ô 2×2, nhanh hơn hàm chung nhiều.
fn shrunk(grey: GrayImage, width: u32, height: u32) -> GrayImage {
    if grey.dimensions() != (width * 2, height * 2) {
        return imageops::thumbnail(&grey, width, height);
    }
    let across = grey.width() as usize;
    let mut half = Vec::with_capacity((width * height) as usize);
    for rows in grey.as_raw().chunks_exact(across * 2) {
        let (top, bottom) = rows.split_at(across);
        half.extend(
            top.as_chunks::<2>()
                .0
                .iter()
                .zip(bottom.as_chunks::<2>().0)
                .map(|(a, b)| ((u16::from(a[0]) + u16::from(a[1]) + u16::from(b[0]) + u16::from(b[1]) + 2) / 4) as u8),
        );
    }
    GrayImage::from_raw(width, height, half).expect("đủ một điểm cho mỗi ô 2×2")
}

/// Chi tiết mảnh so với chi tiết thô ở từng ô.
fn tiles(image: &RgbImage) -> Tiles {
    let scale = (MEASURED as f32 / image.width().max(image.height()) as f32).min(1.0);
    let side = |v: u32| ((v as f32 * scale) as u32).max(1);
    // Đổi sang xám trước: thu nhỏ một kênh nhanh hơn ba kênh nhiều lần.
    let grey = shrunk(grey_of(image), side(image.width()), side(image.height()));
    let (width, height) = (grey.width() as usize, grey.height() as usize);
    let at = |x: usize, y: usize| grey.as_raw()[y * width + x] as f32;
    let starts = |side: usize| (0..tiles_along(side)).map(|i| i * TILE);
    let mut cells = Vec::new();
    for top in starts(height) {
        for left in starts(width) {
            let (mut fine, mut rough, mut wide) = (0.0, 0.0, 0.0);
            for y in (top..top + TILE).step_by(2) {
                for x in (left..left + TILE).step_by(2) {
                    let here = at(x, y);
                    fine += (at(x + 1, y) - here).powi(2) + (at(x, y + 1) - here).powi(2);
                    rough += (at(x + 4, y) - here).powi(2) + (at(x, y + 4) - here).powi(2);
                    wide += (at(x + WIDE, y) - here).powi(2) + (at(x, y + WIDE) - here).powi(2);
                }
            }
            let seen = |sum: f32| sum / (TILE * TILE / 4) as f32 > 60.0;
            cells.push(if seen(rough) {
                code(fine / rough)
            } else if seen(wide) {
                HAZY
            } else {
                EMPTY
            });
        }
    }
    Tiles { width, height, cells }
}

impl Tiles {
    /// Độ nét theo những ô rõ nhất: nền mờ có chủ ý không làm ảnh bị coi là mờ.
    /// `None` khi có quá ít chi tiết để nói gì.
    /// Chỉ tính các ô chạm vùng `region`, khi có.
    fn score(&self, region: Option<Focus>) -> Option<f32> {
        let across = tiles_along(self.width).max(1);
        let inside = |at: usize| {
            region.is_none_or(|region| {
                let size = |side: usize| TILE as f32 / side as f32;
                let (width, height) = (size(self.width), size(self.height));
                let tile =
                    Focus { left: (at % across) as f32 * width, top: (at / across) as f32 * height, width, height };
                region.meets(&tile)
            })
        };
        let cells = || self.cells.iter().enumerate().filter(|(at, _)| inside(*at)).map(|(_, cell)| *cell);
        let ratio = |cell: u8| (cell > HAZY).then(|| f32::from(cell - 2) / STEPS * MOST);
        let mut ratios: Vec<f32> = cells().filter_map(ratio).collect();
        if ratios.len() < 4 {
            // Không có cạnh nào rõ. Vẫn thấy các mảng lớn thì là mất nét; không thấy gì thì là trời hay tường.
            let hazy = cells().filter(|cell| *cell == HAZY).count();
            return (hazy >= 4).then_some(0.0);
        }
        ratios.sort_by(|a, b| b.total_cmp(a));
        let top = (ratios.len() / 10).max(4);
        Some(ratios[..top].iter().sum::<f32>() / top as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Một ảnh của cảnh số `scene`, chụp ở giây `at`.
    fn shot(scene: usize, at: i64, sharp: impl Into<Option<f32>>) -> Option<Look> {
        // Hai cảnh khác nhau thì không giống nhau chút nào.
        let tiny = (0..576).map(|i| if (i >> scene) & 1 == 0 { 200 } else { 50 }).collect();
        let cells = vec![sharp.into().map_or(EMPTY, code); 16];
        Some(Look { tiny, tall: false, taken: Some(at), tiles: Tiles { width: 300, height: 300, cells }, focus: None })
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
            look.tiny.iter_mut().step_by(every).for_each(|v| *v = 250 - *v);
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

    /// Cảnh số `seed` gồm các mảng lớn, máy xê đi (`right`, `down`) điểm.
    fn framed(seed: u32, right: u32, down: u32) -> Option<Look> {
        let image =
            RgbImage::from_fn(1200, 800, |x, y| image::Rgb([texture((x + right) / 40 + seed, (y + down) / 40); 3]));
        Some(Look { tiny: tiny(&image), ..shot(0, 0, 0.3).unwrap() })
    }

    #[test]
    fn groups_survive_a_nudge_and_an_odd_shot() {
        use Verdict::*;

        // Xê máy một đoạn cỡ một phần mười khung hình vẫn là cảnh đó.
        let moved = [("1.JPG", framed(0, 0, 0)), ("2.JPG", framed(0, 110, 60))];
        assert_eq!(judged(&moved), [Some(Best), Some(Similar)]);
        // Một tấm khác chen giữa không cắt loạt, và đứng riêng.
        let odd = [("1.JPG", framed(0, 0, 0)), ("2.JPG", framed(900, 0, 0)), ("3.JPG", framed(0, 20, 0))];
        assert_eq!(judged(&odd), [Some(Best), None, Some(Similar)]);
        // Hai cảnh khác nhau chụp liền nhau thì không chung loạt, dù thử xê dịch.
        for other in [300, 900, 1700, 2900] {
            assert_eq!(judged(&[("1.JPG", framed(0, 0, 0)), ("2.JPG", framed(other, 0, 0))]), [None, None], "{other}");
        }
        // Chen quá nhiều tấm thì thôi: đó là lúc đã đi chụp thứ khác.
        let mut far = vec![("1.JPG", framed(0, 0, 0))];
        far.extend([("2.JPG", 900), ("3.JPG", 1700), ("4.JPG", 2900)].map(|(name, seed)| (name, framed(seed, 0, 0))));
        far.push(("5.JPG", framed(0, 0, 0)));
        assert_eq!(judged(&far), [None; 5]);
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

    /// Một ảnh của cảnh chung, nét `left`, `middle`, `right` ở ba phần ngang; máy lấy nét ở `focus`.
    fn parts(left: impl Into<Option<f32>>, middle: impl Into<Option<f32>>, right: f32, focus: &str) -> Option<Look> {
        let row = [left.into(), middle.into(), Some(right)].map(|sharp| [sharp.map_or(EMPTY, code); 3]).concat();
        let tiles = Tiles { width: 600, height: 420, cells: row.repeat(6) };
        let at = |left| Focus { left, top: 0.35, width: 0.16, height: 0.3 };
        let focus = match focus {
            "dot" => Some(Focus { left: 0.49, top: 0.49, width: 0.02, height: 0.02 }),
            "left" => Some(at(0.07)),
            "middle" => Some(at(0.42)),
            _ => None,
        };
        Some(Look { tiles, focus, ..shot(0, 0, 0.3).unwrap() })
    }

    #[test]
    fn a_series_is_judged_where_it_focused() {
        use Verdict::*;

        // US5/AC1: tấm nét vào nền thua tấm nét vào chủ thể, dù nền của nó rõ hơn chủ thể của tấm kia.
        let series = [
            ("1.JPG", parts(0.6, 0.2, 0.6, "left")),
            ("2.JPG", parts(0.2, 0.45, 0.2, "middle")),
            ("3.JPG", parts(0.2, 0.43, 0.2, "middle")),
        ];
        assert_eq!(judged(&series), [Some(Softer), Some(Best), Some(Similar)]);
        // Chỉ hai tấm, mỗi tấm một vùng: lấy vùng gần giữa ảnh.
        assert_eq!(judged(&series[..2]), [Some(Softer), Some(Best)]);
        // US5/AC2: rung nhẹ ở đúng chủ thể.
        let shaken = [("1.JPG", parts(0.2, 0.3, 0.2, "middle")), ("2.JPG", parts(0.2, 0.45, 0.2, "middle"))];
        assert_eq!(judged(&shaken), [Some(Softer), Some(Best)]);
        // US5/AC3: nền mờ có chủ ý, hay chủ thể ít chi tiết, không làm ảnh thành "Có thể mờ".
        assert_eq!(judged(&[("1.JPG", parts(0.05, 0.4, 0.05, "middle"))]), [None]);
        assert_eq!(judged(&[("1.JPG", parts(0.4, 0.05, 0.4, "middle"))]), [None]);
        // Không đo được gì ở vùng chung thì so cả ảnh như trước.
        let flat = [("1.JPG", parts(0.5, None, 0.5, "middle")), ("2.JPG", parts(0.3, None, 0.3, "middle"))];
        assert_eq!(judged(&flat), [Some(Best), Some(Softer)]);
        // EC4: RAW không ghi vùng vẫn theo cùng nhãn với JPEG của nó.
        let pair = [
            ("1.CR2", parts(0.6, 0.2, 0.6, "none")),
            ("1.JPG", parts(0.6, 0.2, 0.6, "left")),
            ("2.JPG", parts(0.2, 0.45, 0.2, "middle")),
            ("3.JPG", parts(0.2, 0.45, 0.2, "middle")),
        ];
        assert_eq!(judged(&pair), [Some(Softer), Some(Softer), Some(Best), Some(Similar)]);
        // EC9: cả loạt mờ thì không tấm nào "Nét nhất".
        let lost = [("1.JPG", parts(0.08, 0.09, 0.08, "middle")), ("2.JPG", parts(0.08, 0.08, 0.08, "middle"))];
        assert_eq!(judged(&lost), [Some(Blurry), Some(Blurry)]);
    }

    #[test]
    fn shots_focused_on_the_same_spot_are_compared_whole() {
        use Verdict::*;

        // Máy lấy nét cùng một chỗ, người trong khung xê dịch một chút: cả hai đều nét, không tấm nào "Kém nét".
        let series = [("1.JPG", parts(0.45, 0.3, 0.45, "middle")), ("2.JPG", parts(0.45, 0.45, 0.45, "middle"))];
        assert_eq!(judged(&series), [Some(Best), Some(Similar)]);
    }

    #[test]
    fn a_tiny_focus_area_is_widened() {
        use Verdict::*;

        // Máy lấy nét bằng một điểm nhỏ xíu: vẫn đủ ô để đo quanh đó, không quay về so cả ảnh.
        let series = [("1.JPG", parts(0.6, 0.2, 0.6, "left")), ("2.JPG", parts(0.2, 0.45, 0.2, "dot"))];
        assert_eq!(judged(&series), [Some(Softer), Some(Best)]);
    }

    #[test]
    fn a_sharp_focus_area_is_not_called_blurry() {
        use Verdict::*;

        // Lá ở gần thì nét, cả phần còn lại của khung là hậu cảnh mờ.
        let mostly_background = |subject: f32| {
            let mut cells = vec![code(0.1); 400];
            for at in [189, 190, 209, 210] {
                cells[at] = code(subject);
            }
            let tiles = Tiles { width: 1276, height: 1276, cells };
            let focus = Some(Focus { left: 0.45, top: 0.45, width: 0.1, height: 0.1 });
            Some(Look { tiles, focus, ..shot(0, 0, 0.3).unwrap() })
        };
        assert_eq!(judged(&[("1.JPG", mostly_background(0.2))]), [None]);
        // Không biết máy lấy nét ở đâu thì chỉ còn số đo cả ảnh.
        let unknown = mostly_background(0.2).map(|look| Look { focus: None, ..look });
        assert_eq!(judged(&[("1.JPG", unknown)]), [Some(Blurry)]);
        // Chỗ lấy nét cũng mờ thì vẫn là mờ.
        assert_eq!(judged(&[("1.JPG", mostly_background(0.1))]), [Some(Blurry)]);
    }

    #[test]
    fn four_tiles_are_enough_to_judge() {
        let cells = |sharp: usize| [vec![code(0.3); sharp], vec![EMPTY; 16 - sharp]].concat();
        let score = |sharp| Tiles { width: 300, height: 300, cells: cells(sharp) }.score(None);
        assert!(score(4).is_some_and(|score| (score - 0.3).abs() < 0.01), "{:?}", score(4));
        assert_eq!(score(3), None);
    }

    #[test]
    fn halving_averages_each_square() {
        let grey = GrayImage::from_raw(4, 2, vec![10, 30, 200, 201, 50, 70, 202, 203]).unwrap();
        assert_eq!(shrunk(grey, 2, 1).into_raw(), [40, 202]);
    }

    fn said(opinions: &[(&str, Grade)]) -> Opinions {
        let opinion = |grade| Opinion { grade, why: String::new() };
        opinions.iter().map(|(name, grade)| (PathBuf::from(name), opinion(*grade))).collect()
    }

    fn photos_of(shots: &[(&str, f32)]) -> Vec<(PathBuf, Option<Look>)> {
        shots.iter().map(|(name, sharp)| (PathBuf::from(name), shot(0, 0, *sharp))).collect()
    }

    #[test]
    fn the_ai_gives_a_second_opinion() {
        use Grade::{Blurry as Lost, Sharp, Soft};
        use Verdict::*;

        let series = photos_of(&[("1.JPG", 0.4), ("2.JPG", 0.38), ("3.JPG", 0.2), ("4.JPG", 0.1)]);
        let judged = |said: &Opinions| {
            let verdicts = judge_with(&series, said);
            ["1.JPG", "2.JPG", "3.JPG", "4.JPG"].map(|name| verdicts.get(Path::new(name)).copied())
        };
        assert_eq!(judged(&said(&[])), [Some(Best), Some(Similar), Some(Softer), Some(Blurry)]);
        // AI thấy nét thì tấm bị ghi kém hoặc mờ thành "Tương tự".
        let sharp = said(&[("3.JPG", Sharp), ("4.JPG", Sharp)]);
        assert_eq!(judged(&sharp), [Some(Best), Some(Similar), Some(Similar), Some(Similar)]);
        // Mờ hẳn: tấm app coi là nét thành "Kém nét", và tấm nét nhất còn lại lên thay.
        assert_eq!(judged(&said(&[("1.JPG", Lost)])), [Some(Softer), Some(Best), Some(Softer), Some(Blurry)]);
        // Hơi mờ không đổi nhãn nào; AI cũng thấy kém thì nhãn app giữ nguyên.
        let soft = said(&[("1.JPG", Soft), ("2.JPG", Soft), ("3.JPG", Soft), ("4.JPG", Lost)]);
        assert_eq!(judged(&soft), judged(&said(&[])));
        // Mọi tấm đều mờ hẳn: không còn "Nét nhất".
        let lost = said(&[("1.JPG", Lost), ("2.JPG", Lost), ("3.JPG", Lost), ("4.JPG", Lost)]);
        assert_eq!(judged(&lost), [Some(Softer), Some(Softer), Some(Softer), Some(Blurry)]);
        // Đứng riêng thì không hỏi, và ý kiến lạc vào cũng không đổi gì.
        assert_eq!(judge_with(&series[..1], &said(&[("1.JPG", Lost)])), HashMap::new());
    }

    #[test]
    fn asks_series_by_series() {
        // Hai loạt (cảnh 0 mười tấm, cảnh 1 hai tấm, mỗi tấm có RAW và JPEG) và một tấm đứng riêng.
        let mut photos = Vec::new();
        for at in 0..10 {
            photos.push((PathBuf::from(format!("a{at}.JPG")), shot(0, at, 0.3)));
        }
        photos.push((PathBuf::from("b.JPG"), shot(1, 500, 0.3)));
        for name in ["c1", "c2"] {
            for kind in ["CR2", "JPG"] {
                photos.push((PathBuf::from(format!("{name}.{kind}")), shot(2, 900, 0.3)));
            }
        }
        let sizes = |asked: &[Vec<Vec<PathBuf>>]| asked.iter().map(Vec::len).collect::<Vec<_>>();
        let all = asks(&photos, &said(&[]));
        assert_eq!(sizes(&all), [ASKED, 2, 2]);
        let pair: Vec<PathBuf> = vec!["c1.CR2".into(), "c1.JPG".into()];
        assert_eq!(all[2][0], pair);
        // Đã hỏi đủ thì thôi; thiếu một tấm thì hỏi lại đúng lần chứa nó.
        let mut known = Opinions::new();
        for (path, _) in &photos {
            known.insert(path.clone(), Opinion { grade: Grade::Sharp, why: String::new() });
        }
        assert!(asks(&photos, &known).is_empty());
        known.remove(Path::new("a9.JPG"));
        assert_eq!(sizes(&asks(&photos, &known)), [2]);
    }

    fn sharpness(image: &RgbImage) -> Option<f32> {
        tiles(image).score(None)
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
            RgbImage::from_fn(MEASURED * size, MEASURED * 2 / 3 * size, |x, y| {
                image::Rgb([texture(x / size, y / size); 3])
            })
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
