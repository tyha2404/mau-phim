//! Spec 015: nắn ảnh thử có độ méo đã biết.

mod common;
#[path = "common/m3.rs"]
mod m3;

use mau_phim_core::{
    crop::Crop,
    develop,
    edits::Params,
    lens,
    photo::{self, Info, Photo, Shot},
};

#[test]
fn lines_come_out_straight() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("IMG_1.JPG");
    let on = Params { lens: true, ..Params::default() };
    for (focal, least) in [(15, 0.003), (45, 0.001)] {
        m3::write(&path, &m3::seen(m3::SMALL, focal, m3::grid), &m3::Shot { focal, ..m3::Shot::default() });
        let photo = photo::open(&path).unwrap();
        let plain = develop::develop(&photo, &Params::default());
        assert!(m3::wobble(&plain) > least, "{focal}mm: ảnh thử phải cong: {}", m3::wobble(&plain));
        let fixed = develop::develop(&photo, &on);
        assert_eq!(fixed.dimensions(), plain.dimensions());
        assert!(m3::wobble(&fixed) < 0.001, "{focal}mm: {}", m3::wobble(&fixed));
        // Không có mép đen: nền sáng hơn lưới rất nhiều, nên mép đen là thấy ngay.
        let edge = |x: u32, y: u32| x == 0 || y == 0 || x == 719 || y == 479;
        assert!(fixed.enumerate_pixels().filter(|(x, y, _)| edge(*x, *y)).all(|(_, _, p)| p.0[0] > 25));
    }

    // Máy cầm dọc, hay xoay và lật trong app: vẫn đúng tâm.
    let shot = m3::Shot { orientation: 6, ..m3::Shot::default() };
    m3::write(&path, &m3::seen(m3::SMALL, 15, m3::grid), &shot);
    let photo = photo::open(&path).unwrap();
    assert_eq!((photo.width, photo.height), (480, 720));
    for (turns, flip) in [(3, false), (1, false), (3, true)] {
        let crop = Crop { turns, flip, ..Crop::default() };
        let fixed = develop::develop(&photo, &Params { crop, ..on.clone() });
        assert_eq!(fixed.dimensions(), m3::SMALL);
        assert!(m3::wobble(&fixed) < 0.001, "{turns} {flip}: {}", m3::wobble(&fixed));
    }
}

#[test]
fn corners_and_fringes_go_away() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("IMG_1.JPG");
    let on = Params { lens: true, ..Params::default() };
    // Góc tối hơn giữa bao nhiêu EV.
    let fall = |image: &image::RgbImage| {
        let (corner, middle) = m3::corner_and_middle(image);
        (corner / middle).log2()
    };
    let draw = |done, params: &Params| {
        m3::write(&path, &m3::wall(m3::SMALL), &m3::Shot { done, ..m3::Shot::default() });
        develop::develop(&photo::open(&path).unwrap(), params)
    };
    let untouched = Some([0, 0, 0]);
    let dark = fall(&draw(untouched, &Params::default()));
    assert!(dark < -0.45, "{dark}");
    let even = draw(untouched, &on);
    assert!(fall(&even).abs() < 0.1, "{}", fall(&even));
    // Ảnh máy đã sửa góc, hay không ghi gì: góc giữ nguyên, nếu không thì sẽ sáng quá.
    for done in [m3::USUAL, None] {
        let kept = fall(&draw(done, &on));
        assert!((kept - dark).abs() < 0.05, "{done:?}: {kept} {dark}");
    }
    // Thanh tối góc vẫn chạy, trên ảnh đã sửa.
    let styled = fall(&draw(untouched, &Params { vignette: 60.0, ..on.clone() }));
    let usual = fall(&draw(untouched, &Params { vignette: 60.0, ..Params::default() }));
    assert!(styled < -0.3 && usual < styled - 0.3, "{styled} {usual}");

    // Viền màu: kênh đỏ và lam to nhỏ khác kênh lục, nên sọc xám có viền ở rìa.
    let (width, height) = (2304usize, 1536usize);
    let seen = |i: usize, [b, v]: [f64; 2]| {
        let place = |at: usize, side: usize| (at as f64 - (side as f64 - 1.0) / 2.0) / 768.0;
        let [x, y] = [place(i % width, width), place(i / width, height)];
        let r = x.hypot(y);
        // Lệch rất ít, nên thay vài lần là ra bán kính của kênh lục.
        let green = (0..4).fold(r, |green, _| r / (b * green * green + v));
        let [x, _] = m3::unbent([x * green / r, y * green / r], m3::bend(15));
        (0.25 + 0.15 * (x * 768.0 * std::f64::consts::TAU / 14.0).sin()) as f32
    };
    let at = |i| [seen(i, [-0.0000738, 1.0004883]), seen(i, [0.0, 1.0]), seen(i, [0.0001164, 0.9997778])];
    // f/22 và tối góc cũng được sửa, nhưng cả ba kênh như nhau.
    let shot = Shot { focal: Some(15.0), aperture: Some(22.0), ..Shot::default() };
    let info = Info { camera: Some("Canon EOS M3".into()), lens: Some(m3::LENS.into()), shot, ..Info::default() };
    let (lens, _) = lens::find(&info, (width, height), true);
    let photo = Photo { width, height, pixels: (0..width * height).map(at).collect(), gain: 1.0, lens, colours: None };
    let fringe = |params: &Params| {
        let image = develop::develop(&photo, params);
        let rows = image.enumerate_pixels().filter(|(x, y, _)| (100..400).contains(x) && (300..1200).contains(y));
        let (sum, count) = rows.fold((0.0, 0.0), |(sum, count), (_, _, p)| {
            (sum + p.0[0].abs_diff(p.0[1]) as f64 + p.0[2].abs_diff(p.0[1]) as f64, count + 1.0)
        });
        sum / count
    };
    let (before, after) = (fringe(&Params::default()), fringe(&on));
    assert!(before > 4.0 && after < before / 4.0, "{before} {after}");
}
