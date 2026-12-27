//! Các hàm mà app gọi để liệt kê, mở và dựng ảnh.

use std::{fs, path::PathBuf};

use mau_phim_core::{develop, edits::Params};
use mau_phim_service::{Detail, Item, Service};

fn copy(dir: &tempfile::TempDir, sample: &str, name: &str) -> PathBuf {
    let path = dir.path().join(name);
    let sample = format!("{}/../../samples/{sample}", env!("CARGO_MANIFEST_DIR"));
    fs::copy(sample, &path).expect("chạy scripts/fetch-sample.sh");
    path
}

#[test]
fn typed_calls_match() {
    let dir = tempfile::tempdir().unwrap();
    let path = copy(&dir, "m3.jpg", "IMG_1.JPG");
    let service = Service::default();

    let listed = service.list_folder(dir.path()).unwrap();
    assert_eq!((listed.len(), listed[0].name.as_str(), listed[0].edited), (1, "IMG_1.JPG", false));
    let opened = service.open_photo(&path).unwrap();
    assert_eq!((opened.width, opened.height), (6000, 4000));

    let params = Params { film: "velvia".into(), exposure: 0.5, ..Params::default() };
    for (detail, height) in [(Detail::Preview, None), (Detail::Draft, None), (Detail::Sample(240), Some(240))] {
        let pixels = service.pixels(&path, &params, detail).unwrap();
        let plain = service.pixels(&path, &Params::default(), detail).unwrap();
        assert!(pixels != plain && pixels.dimensions() == plain.dimensions(), "{detail:?}");
        assert!(height.is_none_or(|side| pixels.width().max(pixels.height()) == side), "{detail:?}");
        assert_eq!(develop::to_jpeg(&pixels, 90).unwrap()[..2], [0xff, 0xd8]);
    }

    let applied = service.apply_edit(std::slice::from_ref(&path), &params);
    assert_eq!((applied[0].before.as_ref(), applied[0].error.is_none()), (Some(&Params::default()), true));
    assert_eq!(service.open_photo(&path).unwrap().edit.unwrap().params, params);
    assert!(service.list_folder(dir.path()).unwrap()[0].edited);
    let missing = service.list_folder(&dir.path().join("none")).unwrap_err();
    assert_eq!(missing.kind, "not_found");
}

#[test]
fn raw_photos_open() {
    let dir = tempfile::tempdir().unwrap();
    let path = copy(&dir, "m3.CR2", "IMG_1.CR2");
    let service = Service::default();
    assert_eq!(service.list_folder(dir.path()).unwrap()[0].path, path);
    let opened = service.open_photo(&path).unwrap();
    assert_eq!((opened.width, opened.height), (6000, 4000));
    assert_eq!(
        (opened.camera.as_deref(), opened.taken.as_deref()),
        (Some("Canon EOS M3"), Some("2017-01-20 17:34:55"))
    );
    assert_eq!(service.open_photo(&dir.path().join("none.jpg")).unwrap_err().kind, "not_found");
}

#[test]
fn full_size_matches_export() {
    let dir = tempfile::tempdir().unwrap();
    let path = copy(&dir, "m3.CR2", "IMG_1.CR2");
    let service = Service::default();
    let params = Params { film: "velvia".into(), exposure: 0.3, grain: 60.0, ..Params::default() };
    let full = service.pixels(&path, &params, Detail::Full).unwrap();
    assert_eq!(full.dimensions(), (6000, 4000));

    // Cùng điểm ảnh trước khi nén, nên nén ra phải giống hệt phần ảnh trong file xuất.
    let out = dir.path().join("out");
    fs::create_dir(&out).unwrap();
    let job = service.export(vec![Item { path, params: Some(params) }], out);
    let status = loop {
        let status = service.export_status(job).unwrap();
        if status.finished {
            break status;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    };
    let exported = image::open(&status.files[0]).unwrap().into_rgb8();
    let jpeg = develop::to_jpeg(&full, mau_phim_core::export::QUALITY).unwrap();
    let again = image::load_from_memory(&jpeg).unwrap().into_rgb8();
    assert!(exported == again, "vùng đang soi phải là đúng ảnh sẽ xuất");
}
