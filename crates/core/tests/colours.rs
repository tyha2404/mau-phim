//! Spec 016: ảnh RAW có màu như JPEG của máy.

mod common;

use std::collections::BTreeSet;

use common::*;
use image::RgbImage;
use mau_phim_core::{develop::develop, edits::Params, photo, photo::Photo};

/// Màu trung bình của từng ô 40×40, theo OKLab.
fn blocks(image: &RgbImage) -> Vec<[f32; 3]> {
    let linear: Vec<f32> = (0..=255).map(|v| mau_phim_core::develop::decode(v as f32 / 255.0)).collect();
    let (across, down) = (image.width() / 40, image.height() / 40);
    let block = |i: u32| {
        let mut sum = [0.0; 3];
        for (x, y) in (0..1600).map(|k| (i % across * 40 + k % 40, i / across * 40 + k / 40)) {
            (0..3).for_each(|c| sum[c] += linear[image.get_pixel(x, y).0[c] as usize]);
        }
        oklab(sum.map(|v| v / 1600.0))
    };
    (0..across * down).map(block).collect()
}

fn oklab([r, g, b]: [f32; 3]) -> [f32; 3] {
    let l = (0.41222147 * r + 0.53633254 * g + 0.051445993 * b).cbrt();
    let m = (0.2119035 * r + 0.6806995 * g + 0.10739696 * b).cbrt();
    let s = (0.08830246 * r + 0.28171884 * g + 0.6299787 * b).cbrt();
    [
        0.21045426 * l + 0.7936178 * m - 0.004072047 * s,
        1.9779985 * l - 2.4285922 * m + 0.4505937 * s,
        0.025904037 * l + 0.78277177 * m - 0.80867577 * s,
    ]
}

fn off(ours: &[[f32; 3]], camera: &[[f32; 3]]) -> f32 {
    let one = |(a, b): (&[f32; 3], &[f32; 3])| (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt() * 100.0;
    ours.iter().zip(camera).map(one).sum::<f32>() / ours.len() as f32
}

/// Độ đậm của app so với máy, ở các ô mà máy cho sắc trong khoảng này (độ).
fn depth(ours: &[[f32; 3]], camera: &[[f32; 3]], hues: std::ops::Range<f32>) -> f32 {
    let (mut mine, mut theirs) = (0.0, 0.0);
    for (a, b) in ours.iter().zip(camera) {
        if b[1].hypot(b[2]) > 0.04 && hues.contains(&b[2].atan2(b[1]).to_degrees().rem_euclid(360.0)) {
            mine += a[1].hypot(a[2]);
            theirs += b[1].hypot(b[2]);
        }
    }
    assert!(theirs > 0.0);
    mine / theirs
}

/// Số mức sáng còn phân biệt được trong phần này của một dải xám, dựng như ảnh `raw`.
/// Dùng dải xám vì ở ISO 5000, đo trên ảnh thì chỉ thấy nhiễu.
fn levels(raw: &Photo, params: &Params, part: std::ops::Range<f32>) -> usize {
    let grey = |i: usize| [part.start + (part.end - part.start) * i as f32 / 4000.0; 3];
    let ramp = Photo { width: 4000, height: 1, pixels: (0..4000).map(grey).collect(), ..raw.clone() };
    develop(&ramp, params).pixels().map(|p| p.0[1]).collect::<BTreeSet<_>>().len()
}

#[test]
fn raw_looks_like_the_camera() {
    let raw = photo::open(&sample("m3.CR2")).unwrap();
    let camera = image::open(sample("m3.jpg")).unwrap().into_rgb8();
    let soft = Params { soft: true, ..Params::default() };
    let (new, old) = (develop(&raw, &Params::default()), develop(&raw, &soft));
    let (ours, before, wanted) = (blocks(&new), blocks(&old), blocks(&camera));
    assert!(off(&before, &wanted) > 5.0);
    assert!(off(&ours, &wanted) < 1.5, "{}", off(&ours, &wanted));
    for (name, hues) in [("đỏ", 5.0..50.0), ("cam", 50.0..95.0), ("vàng", 95.0..140.0)] {
        let depth = depth(&ours, &wanted, hues);
        assert!((0.93..=1.07).contains(&depth), "{name} {depth}");
    }

    // Vùng rất tối dốc dần lên, không gồ vì nhiễu.
    let colours = raw.colours.unwrap();
    let steps: Vec<_> = (1..=4).map(|i| colours.tone(i as f32 / 16.0) - colours.tone((i - 1) as f32 / 16.0)).collect();
    assert!(steps.is_sorted_by(|a, b| *a <= b + 1e-4), "{steps:?}");

    // Kéo tối cứu vùng sáng, kéo sáng cứu vùng tối: vẫn lấy lại được chi tiết như nền dịu.
    for (exposure, highlights, shadows, part) in [
        (0.0, -100.0, 0.0, 0.5..1.0),
        (-1.0, 0.0, 0.0, 0.5..1.0),
        (-1.0, -100.0, 0.0, 0.5..1.0),
        (0.0, 0.0, 100.0, 0.0..0.02),
        (1.0, 0.0, 100.0, 0.0..0.02),
    ] {
        let rescue = |soft| Params { exposure, highlights, shadows, soft, ..Params::default() };
        let (kept, could) = (levels(&raw, &rescue(false), part.clone()), levels(&raw, &rescue(true), part));
        assert!(kept as f32 >= could as f32 * 0.9, "{exposure} {highlights} {shadows}: {kept} {could}");
    }

    // EC1: JPEG không đổi.
    let jpeg = photo::open(&sample("m3.jpg")).unwrap();
    assert!(jpeg.colours.is_none());
    assert!(off(&blocks(&develop(&jpeg, &Params::default())), &wanted) < 0.1);
}
