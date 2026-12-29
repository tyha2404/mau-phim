//! Spec 008: tự chỉnh và tự làm thẳng trên file thật.

use std::{fs, path::Path};

use mau_phim_core::{crop::Crop, edits::Params};
use mau_phim_service::{Detail, Service};

const PHOTO: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../samples/m3.jpg");

#[test]
fn fixes_the_open_photo() {
    let dir = tempfile::tempdir().unwrap();
    let service = Service::default();
    let light = |path: &Path, params: &Params| {
        let image = service.pixels(path, params, Detail::Preview).unwrap();
        image.pixels().map(|p| p.0[1] as f32).sum::<f32>() / (image.width() * image.height()) as f32
    };

    // Bản tối của ảnh thật sáng lên, và số trả về đúng là số đã áp.
    let dark = dir.path().join("dark.jpg");
    let tweak = Params { exposure: -2.5, ..Params::default() };
    service.pixels(PHOTO.as_ref(), &tweak, Detail::Preview).unwrap().save(&dark).unwrap();
    let tone = service.auto_tone(&dark, &Params::default()).unwrap();
    assert!(tone.exposure > 0.3, "{tone:?}");
    assert!(light(&dark, &tone.apply(&Params::default())) > light(&dark, &Params::default()) + 15.0);
    assert_eq!(service.auto_tone(&dark, &Params::default()).unwrap(), tone);

    // Bàn cờ nghiêng 4 độ.
    let tilted = dir.path().join("tilted.png.jpg");
    let (sin, cos) = 4.0f32.to_radians().sin_cos();
    let board = image::RgbImage::from_fn(1200, 800, |x, y| {
        let (x, y) = (x as f32 + 500.0, y as f32 + 500.0);
        let odd = ((x * cos + y * sin) as i32 / 160 + (y * cos - x * sin) as i32 / 160) % 2 == 0;
        image::Rgb([if odd { 200 } else { 60 }; 3])
    });
    board.save(&tilted).unwrap();
    let angle = service.auto_level(&tilted, &Params::default()).unwrap().unwrap();
    assert!((angle.abs() - 4.0).abs() < 0.5, "{angle}");
    let flipped = service
        .auto_level(&tilted, &Params { crop: Crop { flip: true, ..Crop::default() }, ..Params::default() })
        .unwrap()
        .unwrap();
    assert!((flipped + angle).abs() < 0.5, "{flipped} {angle}");

    // File hỏng hoặc mất thì báo lỗi.
    let broken = dir.path().join("a.jpg");
    fs::write(&broken, "không phải ảnh").unwrap();
    for path in [broken, dir.path().join("mất.jpg")] {
        assert!(service.auto_tone(&path, &Params::default()).is_err());
        assert!(service.auto_level(&path, &Params::default()).is_err());
    }
}
