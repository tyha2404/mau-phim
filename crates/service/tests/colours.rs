//! Spec 016: màu RAW như máy ảnh ở mọi nơi ảnh hiện ra, và nền dịu của bản chỉnh cũ.

use std::{
    fs,
    path::{Path, PathBuf},
    thread,
    time::Duration,
};

use image::RgbImage;
use mau_phim_core::{
    edits::{self, Edit, Params},
    export::Output,
};
use mau_phim_service::{Detail, Item, Service};

/// Bản sao của ảnh RAW mẫu, để bản chỉnh không nằm trong samples/.
fn raw(dir: &Path) -> PathBuf {
    let path = dir.join("IMG_1.CR2");
    fs::copy(concat!(env!("CARGO_MANIFEST_DIR"), "/../../samples/m3.CR2"), &path).unwrap();
    path
}

fn exported(service: &Service, path: &Path, params: Option<Params>) -> RgbImage {
    let out = tempfile::tempdir().unwrap();
    let job = service.export(vec![Item { path: path.into(), params }], Output::default(), out.path().into());
    loop {
        let status = service.export_status(job).unwrap();
        if status.finished {
            assert!(status.errors.is_empty(), "{:?}", status.errors);
            return image::open(&status.files[0]).unwrap().into_rgb8();
        }
        thread::sleep(Duration::from_millis(5));
    }
}

fn apart(a: &RgbImage, b: &RgbImage) -> f32 {
    assert_eq!(a.dimensions(), b.dimensions());
    a.iter().zip(b.iter()).map(|(a, b)| a.abs_diff(*b) as f32).sum::<f32>() / a.len() as f32
}

/// Mã băm FNV-1a của mọi điểm ảnh.
fn hash(image: &RgbImage) -> String {
    let mix = |h: u64, b: &u8| (h ^ *b as u64).wrapping_mul(0x0100_0000_01b3);
    format!("{:016x}", image.as_raw().iter().fold(0xcbf2_9ce4_8422_2325, mix))
}

#[test]
fn every_view_has_the_camera_colours() {
    let dir = tempfile::tempdir().unwrap();
    let path = raw(dir.path());
    let service = Service::default();
    let opened = service.open_photo(&path).unwrap();
    assert!(opened.colours && opened.edit.is_none());

    // Bản xem nhanh là JPEG của máy: bản chính xác thay vào mà màu gần như không đổi.
    for film in ["none", "velvia"] {
        let look = |soft| Params { film: film.into(), soft, ..Params::default() };
        let glance = service.glance(&path, Some(look(false))).unwrap().image;
        let shown = |soft| service.pixels(&path, &look(soft), Detail::Preview).unwrap();
        let (new, old) = (apart(&glance, &shown(false)), apart(&glance, &shown(true)));
        assert!(new < old / 2.0, "{film}: {new} {old}");
    }

    let film = Params { film: "classic-chrome".into(), exposure: 0.4, ..Params::default() };
    let preview = service.pixels(&path, &film, Detail::Preview).unwrap();
    let full = service.pixels(&path, &film, Detail::Full).unwrap();
    let gap = apart(&full, &exported(&service, &path, Some(film.clone())));
    assert!(gap < 4.0, "{gap}");
    assert!(apart(&preview, &mau_phim_core::develop::shrink(&full, preview.width().max(preview.height()))) < 0.01);
    // Bản nháp khi kéo thanh cũng cùng nền: gần bản chính xác hơn hẳn so với nền kia.
    let draft = |soft| service.pixels(&path, &Params { soft, ..film.clone() }, Detail::Draft).unwrap();
    let to = |image: &RgbImage| {
        let size = (image.width().min(preview.width()), image.height().min(preview.height()));
        let fit = |image: &RgbImage| image::imageops::thumbnail(image, size.0 / 4, size.1 / 4);
        apart(&fit(image), &fit(&preview))
    };
    assert!(to(&draft(false)) < to(&draft(true)) / 2.0, "{} {}", to(&draft(false)), to(&draft(true)));
}

#[test]
fn old_raw_edits_look_the_same() {
    // Do bản trước tính năng này (commit f42abc5) dựng ra từ samples/m3.CR2.
    const BEFORE: [(&str, &str); 2] = [
        (r#"{"version": 1, "params": {}}"#, "4431b707a6efdeef"),
        (r#"{"version": 1, "params": {"film": "classic-chrome", "exposure": 0.3, "shadows": 20}}"#, "1a96fbd31710d426"),
    ];
    let dir = tempfile::tempdir().unwrap();
    let path = raw(dir.path());
    fs::create_dir(dir.path().join(".mauphim")).unwrap();
    let service = Service::default();
    for (saved, wanted) in BEFORE {
        fs::write(edits::file_for(&path), saved).unwrap();
        let params = service.open_photo(&path).unwrap().edit.unwrap().params;
        assert!(params.soft);
        let shown = service.pixels(&path, &params, Detail::Full).unwrap();
        assert_eq!(hash(&shown), wanted);
        let gap = apart(&shown, &exported(&service, &path, None));
        assert!(gap < 4.0, "{gap}");
    }

    // Tự chỉnh tính trên nền đang thấy, nên hai nền cho hai kết quả.
    let tone = |soft| service.auto_tone(&path, &Params { soft, ..Params::default() }).unwrap();
    assert_ne!(tone(true), tone(false));

    // Tắt rồi mở lại vẫn còn; dán kiểu từ ảnh khác không đổi nền.
    let edit = |soft| Edit { version: 1, params: Params { soft, ..Params::default() }, ai: None };
    for soft in [false, true] {
        service.save_edit(&path, &edit(soft)).unwrap();
        assert_eq!(Service::default().open_photo(&path).unwrap().edit.unwrap().params.soft, soft);
        let look = Params { film: "velvia".into(), soft: !soft, ..Params::default() };
        assert!(service.apply_edit(std::slice::from_ref(&path), &look)[0].error.is_none());
        let kept = edits::load(&path).unwrap().unwrap().params;
        assert_eq!((kept.film.as_str(), kept.soft), ("velvia", soft));
    }
}
