//! Spec 015: sửa ống kính ở mọi nơi ảnh hiện ra.

#[path = "../../core/tests/common/m3.rs"]
mod m3;

use std::path::{Path, PathBuf};

use image::RgbImage;
use mau_phim_core::{
    areas::{Area, Shape},
    crop::{Crop, Map},
    edits::{self, Params},
    export::Output,
    heal::Spot,
    lens::Help,
};
use mau_phim_service::{Detail, Item, Service};

/// Xuất với bản chỉnh đã lưu, hoặc với `params`, rồi đọc lại file.
fn exported(service: &Service, path: &Path, params: Option<Params>) -> RgbImage {
    let out = tempfile::tempdir().unwrap();
    let job = service.export(vec![Item { path: path.into(), params }], Output::default(), out.path().into());
    loop {
        let status = service.export_status(job).unwrap();
        if status.finished {
            assert!(status.errors.is_empty(), "{:?}", status.errors);
            return image::open(&status.files[0]).unwrap().into_rgb8();
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

fn apart(a: &RgbImage, b: &RgbImage) -> f32 {
    assert_eq!(a.dimensions(), b.dimensions());
    a.iter().zip(b.iter()).map(|(a, b)| a.abs_diff(*b) as f32).sum::<f32>() / a.len() as f32
}

fn on() -> Params {
    Params { lens: true, ..Params::default() }
}

/// Tâm của phần có `weight`, tính theo điểm ảnh.
fn middle(image: &RgbImage, weight: impl Fn(u32, u32) -> f64) -> [f64; 2] {
    let (mut sum, mut all) = ([0.0; 2], 0.0);
    for (x, y, _) in image.enumerate_pixels() {
        let weight = weight(x, y);
        sum = [sum[0] + (x as f64 + 0.5) * weight, sum[1] + (y as f64 + 0.5) * weight];
        all += weight;
    }
    sum.map(|v| v / all)
}

#[test]
fn every_view_shows_the_same_fix() {
    let dir = tempfile::tempdir().unwrap();
    let service = Service::default();
    let put = |name: &str, focal: u32, lens: &'static str| -> PathBuf {
        let path = dir.path().join(name);
        m3::write(&path, &m3::seen(m3::SMALL, focal, m3::grid), &m3::Shot { focal, lens, ..m3::Shot::default() });
        path
    };
    let wide = put("IMG_1.JPG", 15, m3::LENS);
    let long = put("IMG_2.JPG", 45, m3::LENS);
    let other = put("IMG_3.JPG", 15, "EF-M22mm f/2 STM");

    // Mọi cỡ xem đều thẳng, và khớp với file xuất.
    let file = exported(&service, &wide, Some(on()));
    assert!(m3::wobble(&file) < 0.001);
    for detail in [Detail::Draft, Detail::Frame, Detail::Preview, Detail::Full] {
        let shown = service.pixels(&wide, &on(), detail).unwrap();
        assert!(m3::wobble(&shown) < 0.001, "{detail:?}: {}", m3::wobble(&shown));
        assert!(apart(&shown, &file) < 1.5, "{detail:?}");
    }
    let glance = service.glance(&wide, Some(on())).unwrap();
    assert!(m3::wobble(&glance.image) < 0.001);
    assert!(apart(&glance.image, &file) < 1.5, "xem nhanh JPEG: góc máy đã sửa thì không sáng thêm");

    // Bật rồi tắt, khi đã cắt và khử nhiễu: bản lưu tạm của lần trước không được dùng nhầm.
    let crop = Crop { x: 0.1, y: 0.05, width: 0.8, height: 0.8, ..Crop::default() };
    for (crop, noise) in [(Crop::default(), 20.0), (crop, 0.0), (crop, 20.0)] {
        let off = Params { crop, noise, ..Params::default() };
        let on = Params { lens: true, ..off.clone() };
        for detail in [Detail::Draft, Detail::Full] {
            let first = service.pixels(&wide, &off, detail).unwrap();
            let fixed = service.pixels(&wide, &on, detail).unwrap();
            assert!(apart(&fixed, &exported(&service, &wide, Some(on.clone()))) < 1.5, "{crop:?} {noise} {detail:?}");
            assert!(apart(&first, &fixed) > 3.0);
            assert_eq!(service.pixels(&wide, &off, detail).unwrap(), first);
        }
    }

    // Chép kiểu sang nhiều ảnh: mỗi ảnh theo tiêu cự của nó, và lens lạ vẫn nhận phần còn lại.
    let look = Params { exposure: 0.3, ..on() };
    let done = service.apply_edit(&[wide.clone(), long.clone(), other.clone()], &look);
    assert!(done.iter().all(|one| one.error.is_none()));
    for path in [&wide, &long] {
        let bend = m3::wobble(&exported(&service, path, None));
        assert!(bend < 0.001, "{path:?}: {bend}");
    }
    assert_eq!(edits::load(&other).unwrap().unwrap().params, look);
    let plain = Params { lens: false, ..look };
    assert_eq!(exported(&service, &other, None), exported(&service, &other, Some(plain)));

    // Vết và vùng đặt trên ảnh gốc: bật hay tắt thì vẫn nằm đúng trên chấm đen.
    let dotted = dir.path().join("IMG_4.JPG");
    let dot = |[x, y]: [f64; 2]| if (x - 1.3).hypot(y - 0.6) < 0.03 { [10; 3] } else { [140; 3] };
    m3::write(&dotted, &m3::seen(m3::SMALL, 15, dot), &m3::Shot::default());
    let plain = service.pixels(&dotted, &Params::default(), Detail::Full).unwrap();
    let ink = |image: &RgbImage| middle(image, |x, y| 140u8.saturating_sub(image.get_pixel(x, y).0[1] + 20) as f64);
    let at = ink(&plain).map(|v| (v / 720.0) as f32);
    let fix = service.open_photo(&dotted).unwrap().lens_fix;
    let mut places = Vec::new();
    for params in [Params::default(), on()] {
        let before = service.pixels(&dotted, &params, Detail::Full).unwrap();
        let place = ink(&before);
        let map = Map::new(&params.crop, 720, 480).through(fix.filter(|_| params.lens));
        let shown = map.shown(at);
        assert!((shown[0] as f64 * 720.0 - place[0]).abs() < 0.7 && (shown[1] as f64 * 480.0 - place[1]).abs() < 0.7);

        let shape = Shape::Round { centre: at, radius: 0.05, outside: false };
        let area = Area { shape, exposure: 1.0, temperature: 0.0, saturation: 0.0, only: None };
        let lit = service.pixels(&dotted, &Params { areas: vec![area], ..params.clone() }, Detail::Full).unwrap();
        let lit = middle(&lit, |x, y| lit.get_pixel(x, y).0[1].abs_diff(before.get_pixel(x, y).0[1]) as f64);
        assert!((lit[0] - place[0]).hypot(lit[1] - place[1]) < 1.0, "{lit:?} {place:?}");

        let spot = Spot { centre: at, radius: 0.02, from: [at[0] - 0.1, at[1]] };
        for detail in [Detail::Draft, Detail::Full] {
            let healed = service.pixels(&dotted, &Params { spots: vec![spot], ..params.clone() }, detail).unwrap();
            assert!(healed.pixels().all(|p| p.0[1] > 125), "{detail:?}, lens {}", params.lens);
        }
        places.push(place);
    }
    assert!((places[0][0] - places[1][0]).abs() > 3.0, "ảnh thử phải xê dịch thì mới chứng minh được: {places:?}");
}

#[test]
fn raw_gets_all_three() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("IMG_1.CR2");
    let sample = concat!(env!("CARGO_MANIFEST_DIR"), "/../../samples/m3.CR2");
    m3::write_raw(Path::new(sample), &path, &m3::Shot::default());
    let service = Service::default();
    let opened = service.open_photo(&path).unwrap();
    let all = Help::Ready { name: m3::LENS.into(), bend: true, corners: true, fringe: true };
    assert_eq!((opened.lens_help, opened.width, opened.height), (all, 6000, 4000));

    // Đo trên nền dịu: đường cong của máy ép vùng sáng, nên góc tối ít thấy hơn.
    let look = |lens| Params { lens, soft: true, ..Params::default() };
    let full = service.pixels(&path, &look(true), Detail::Preview).unwrap();
    for detail in [Detail::Draft, Detail::Preview] {
        let (off, on) =
            (service.pixels(&path, &look(false), detail).unwrap(), service.pixels(&path, &look(true), detail));
        let ((corner, middle), (lit, same)) =
            (m3::corner_and_middle(&off), m3::corner_and_middle(on.as_ref().unwrap()));
        assert!(lit > corner * 1.2, "{detail:?}: góc {corner} {lit}");
        assert!((same / middle - 1.0).abs() < 0.02, "{detail:?}: giữa {middle} {same}");
        assert!(on.unwrap().width().abs_diff(full.width()) < 120);
    }
    // Bản xem nhanh lấy từ JPEG trong file: máy chưa sửa gì ở file này nên cũng được sửa đủ.
    let glance = |lens| m3::corner_and_middle(&service.glance(&path, Some(look(lens))).unwrap().image);
    assert!(glance(true).0 > glance(false).0 * 1.2);

    // Màu mẫu của một vùng là màu đang thấy, không phải màu lúc góc còn tối.
    let pick = |lens| service.colour_at(&path, [0.01, 0.01], &look(lens)).unwrap()[1];
    assert!((pick(true) / pick(false) - (1.0f32 / 0.66).sqrt()).abs() < 0.06, "{} {}", pick(true), pick(false));
}
