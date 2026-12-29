//! Các hàm mà app gọi để liệt kê, mở và dựng ảnh.

use std::{
    fs,
    path::{Path, PathBuf},
};

use image::RgbImage;
use mau_phim_core::export::Output;
use mau_phim_core::{
    areas::{Area, Near, Shape},
    crop::{Crop, Map},
    curves::Curves,
    develop,
    edits::{Edit, Mixer, Params},
    heal::Spot,
};
use mau_phim_service::{Detail, Glance, Item, Service};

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

/// Xuất một ảnh và đọc lại điểm ảnh của file.
fn exported(service: &Service, path: &Path, params: &Params, out: &Path) -> RgbImage {
    let _ = fs::create_dir(out);
    let job =
        service.export(vec![Item { path: path.into(), params: Some(params.clone()) }], Output::default(), out.into());
    let status = loop {
        let status = service.export_status(job).unwrap();
        if status.finished {
            break status;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    };
    image::open(&status.files[0]).unwrap().into_rgb8()
}

fn through_jpeg(image: &RgbImage) -> RgbImage {
    let jpeg = develop::to_jpeg(image, mau_phim_core::export::QUALITY).unwrap();
    image::load_from_memory(&jpeg).unwrap().into_rgb8()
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
    let file = exported(&service, &path, &params, &dir.path().join("out"));
    assert!(file == through_jpeg(&full), "vùng đang soi phải là đúng ảnh sẽ xuất");
}

/// Chênh lệch trung bình giữa hai ảnh cùng cỡ, theo mức 0..255.
fn apart(a: &RgbImage, b: &RgbImage) -> f32 {
    assert_eq!(a.dimensions(), b.dimensions());
    let sum: u64 = a.as_raw().iter().zip(b.as_raw()).map(|(a, b)| a.abs_diff(*b) as u64).sum();
    sum as f32 / a.as_raw().len() as f32
}

#[test]
fn cropped_preview_matches() {
    let dir = tempfile::tempdir().unwrap();
    let path = copy(&dir, "m3.jpg", "IMG_1.JPG");
    let service = Service::default();
    service.open_photo(&path).unwrap();
    let crop = Crop { x: 0.4, y: 0.2, width: 0.3, height: 0.5, angle: 4.0, ..Crop::default() };
    let params = Params { crop, film: "provia".into(), ..Params::default() };
    let file = exported(&service, &path, &params, &dir.path().join("out"));
    assert_eq!(file.dimensions(), (1800, 2000));
    let small = develop::shrink(&file, 1600);
    let (draft, exact) = (
        service.pixels(&path, &params, Detail::Draft).unwrap(),
        service.pixels(&path, &params, Detail::Preview).unwrap(),
    );
    // Cắt sâu thì bản nháp vẫn đủ nét, không phải một góc của bản nháp cũ được kéo to.
    assert!(draft.height() >= 800, "{:?}", draft.dimensions());
    assert!(apart(&exact, &small) < 1.5 && apart(&draft, &develop::shrink(&file, draft.height())) < 3.0);

    // Đổi khung thì không dùng lại phần đã cắt lần trước.
    let other = Params { crop: Crop { x: 0.0, ..crop }, ..params.clone() };
    assert!(service.pixels(&path, &other, Detail::Preview).unwrap() != exact);
    assert!(service.pixels(&path, &other, Detail::Draft).unwrap() != draft);
    assert!(service.pixels(&path, &params, Detail::Preview).unwrap() == exact);
    let whole = service.pixels(&path, &Params::default(), Detail::Draft).unwrap();
    assert_eq!(whole.dimensions(), (1500, 1000));
}

#[test]
fn everything_on_matches_the_export() {
    let dir = tempfile::tempdir().unwrap();
    let path = copy(&dir, "m3.jpg", "IMG_1.JPG");
    let service = Service::default();
    let mut mixer = Mixer::default();
    mixer[1] = [20.0, 30.0, -10.0];
    let params = Params {
        film: "classic-chrome".into(),
        grain: 20.0,
        noise: 60.0,
        sharpness: 50.0,
        clarity: 40.0,
        vignette: 50.0,
        mixer,
        curves: Curves { all: vec![[0.0, 0.05], [0.5, 0.55], [1.0, 1.0]], ..Curves::default() },
        crop: Crop { x: 0.2, y: 0.1, width: 0.5, height: 0.5, angle: -3.0, turns: 1, flip: true },
        ..Params::default()
    };
    // Dựng vài bản khác trước, để thấy kết quả giữ lại không lẫn sang nhau.
    for noise in [0.0, 20.0] {
        service.pixels(&path, &Params { noise, ..params.clone() }, Detail::Full).unwrap();
        service.pixels(&path, &Params { noise, ..params.clone() }, Detail::Draft).unwrap();
    }
    let full = service.pixels(&path, &params, Detail::Full).unwrap();
    let file = exported(&service, &path, &params, &dir.path().join("out"));
    assert_eq!(full.dimensions(), (2000, 3000));
    assert!(file == through_jpeg(&full));
    let preview = service.pixels(&path, &params, Detail::Preview).unwrap();
    assert!(preview == develop::shrink(&full, 1600));
    let draft = service.pixels(&path, &params, Detail::Draft).unwrap();
    assert!(apart(&draft, &develop::shrink(&full, draft.height())) < 5.0);
}

#[test]
fn glance_shows_the_edit() {
    let dir = tempfile::tempdir().unwrap();
    let service = Service::default();
    for name in ["m3.jpg", "m3.CR2"] {
        let path = copy(&dir, name, name);
        let crop = Crop { x: 0.5, width: 0.5, turns: 1, ..Crop::default() };
        let params = Params { film: "acros".into(), exposure: 0.5, crop, ..Params::default() };
        let Glance { image, shot, .. } = service.glance(&path, Some(params.clone())).unwrap();
        let (width, height) = image.dimensions();
        assert!((width as f32 / height as f32 - 4.0 / 12.0).abs() < 0.02, "{width}×{height}");
        assert!(image.pixels().step_by(97).all(|p| p.0[0].abs_diff(p.0[2]) < 3), "đen trắng như đã chỉnh");
        if name == "m3.CR2" {
            assert!(shot.iso.is_some() && shot.shutter.is_some(), "{shot:?}");
        } else {
            let exact = develop::shrink(&service.pixels(&path, &params, Detail::Preview).unwrap(), 400);
            let small = develop::shrink(&image, 400);
            // Hai đường thu nhỏ có thể lệch nhau một điểm ảnh.
            let (width, height) = (small.width().min(exact.width()), small.height().min(exact.height()));
            let same = |image: &RgbImage| image::imageops::crop_imm(image, 0, 0, width, height).to_image();
            assert!(apart(&same(&small), &same(&exact)) < 8.0);
        }
        // Không đưa thông số thì dùng bản chỉnh đã lưu cạnh ảnh.
        let edit = Edit { version: 1, params, ai: None };
        service.save_edit(&path, &edit).unwrap();
        assert!(service.glance(&path, None).unwrap().image == image);
    }
    let broken = dir.path().join("hỏng.jpg");
    fs::write(&broken, "không phải ảnh").unwrap();
    assert!(service.glance(&broken, None).is_err());
}

#[test]
fn a_glance_knows_the_real_size() {
    let dir = tempfile::tempdir().unwrap();
    let service = Service::default();
    let path = copy(&dir, "m3.CR2", "m3.CR2");
    let real = service.open_photo(&path).unwrap();
    let cut = Crop { x: 0.1, width: 0.5, height: 0.7, turns: 1, ..Crop::default() };
    for crop in [Crop::default(), cut] {
        let glance = service.glance(&path, Some(Params { crop, ..Params::default() })).unwrap();
        assert_eq!((glance.width, glance.height), crop.size(real.width, real.height));
        assert!(glance.image.width().max(glance.image.height()) <= 1600);
    }
}

#[test]
fn areas_match_the_export() {
    let dir = tempfile::tempdir().unwrap();
    let path = copy(&dir, "m3.jpg", "IMG_1.JPG");
    let service = Service::default();
    let round = Shape::Round { centre: [0.35, 0.45], radius: 0.1, outside: false };
    let fade = Shape::Fade { from: [0.0, 0.0], to: [0.1, 0.3] };
    let area = |shape, exposure| Area { shape, exposure, temperature: 40.0, saturation: 30.0, only: None };
    let crop = Crop { x: 0.2, y: 0.1, width: 0.6, height: 0.7, angle: 5.0, turns: 1, flip: true };
    let plain = Params { crop, film: "velvia".into(), clarity: 30.0, ..Params::default() };
    let params = Params { areas: vec![area(round, 1.0), area(fade, -1.0)], ..plain.clone() };
    let file = exported(&service, &path, &params, &dir.path().join("out"));
    let exact = service.pixels(&path, &params, Detail::Preview).unwrap();
    let draft = service.pixels(&path, &params, Detail::Draft).unwrap();
    assert!(apart(&exact, &develop::shrink(&file, 1600)) < 1.5);
    assert!(apart(&draft, &develop::shrink(&file, draft.width().max(draft.height()))) < 3.0);

    // Vùng nằm trên cảnh: tâm vòng ở đúng điểm đó của ảnh gốc, dù ảnh đã xoay và lật.
    let before = service.pixels(&path, &plain, Detail::Preview).unwrap();
    let at = Map::new(&crop, 6000, 4000).shown([0.35, 0.45]);
    assert!(at.iter().all(|v| (0.1..0.9).contains(v)) && (at[0] - 0.5).hypot(at[1] - 0.5) > 0.2, "{at:?}");
    let spot = |image: &RgbImage| {
        let (x, y) = ((at[0] * image.width() as f32) as u32, (at[1] * image.height() as f32) as u32);
        let part = image::imageops::crop_imm(image, x - 20, y - 20, 40, 40).to_image();
        part.pixels().map(|p| p.0[1] as f32).sum::<f32>() / 1600.0
    };
    assert!(spot(&exact) > spot(&before) + 15.0, "{} {}", spot(&exact), spot(&before));
}

#[test]
fn healed_spots_match_the_export() {
    let dir = tempfile::tempdir().unwrap();
    let path = copy(&dir, "m3.jpg", "IMG_1.JPG");
    let service = Service::default();
    // Chỗ hai điểm của ảnh gốc sẽ hiện ra trên ảnh đã cắt, xoay và lật.
    let (centre, radius) = ([0.35, 0.45], 0.03);
    let from = service.find_patch(&path, centre, radius, &[], 0).unwrap().unwrap();
    let crop = Crop { x: 0.2, y: 0.1, width: 0.6, height: 0.7, angle: 5.0, turns: 1, flip: true };
    for (crop, noise) in [(Crop::default(), 0.0), (crop, 0.0), (crop, 30.0)] {
        let plain = Params { crop, noise, ..Params::default() };
        let params = Params { spots: vec![Spot { centre, radius, from }], ..plain.clone() };
        let before = service.pixels(&path, &plain, Detail::Full).unwrap();
        let full = service.pixels(&path, &params, Detail::Full).unwrap();
        let file = exported(&service, &path, &params, &dir.path().join("out"));
        assert!(apart(&full, &file) < 1.5, "bản phóng 100%");
        let draft = service.pixels(&path, &params, Detail::Draft).unwrap();
        assert!(apart(&draft, &develop::shrink(&file, draft.width().max(draft.height()))) < 3.0, "bản nháp");

        // Đổi đúng chỗ đó và chỉ chỗ đó.
        let [x, y] = Map::new(&crop, 6000, 4000).shown(centre);
        let at = (x * full.width() as f32, y * full.height() as f32);
        let (mut inside, mut outside) = (0u64, 0u64);
        for ((px, py, a), b) in full.enumerate_pixels().zip(before.pixels()) {
            let gap = (0..3).map(|c| a.0[c].abs_diff(b.0[c]) as u64).sum::<u64>();
            let near = (px as f32 - at.0).hypot(py as f32 - at.1) < radius * 6000.0 + 40.0;
            *(if near { &mut inside } else { &mut outside }) += gap;
        }
        assert!(inside > 100_000 && outside * 1000 < inside, "{inside} {outside}");
    }
}

#[test]
fn areas_by_colour_match_the_export() {
    let dir = tempfile::tempdir().unwrap();
    let path = copy(&dir, "m3.jpg", "IMG_1.JPG");
    let service = Service::default();
    // Lấy riêng màu bình đỏ, trong một vùng phủ cả ảnh.
    let colour = service.colour_at(&path, [0.73, 0.22], &Params::default()).unwrap();
    assert!(colour[0] > 2.0 * colour[1], "{colour:?}");
    let only = Some(Near { colour, spread: 40.0 });
    let shape = Shape::Round { centre: [0.5, 0.33], radius: 2.0, outside: false };
    let area = Area { shape, exposure: 1.0, temperature: 0.0, saturation: 0.0, only };
    let params = Params { areas: vec![area], ..Params::default() };
    let file = exported(&service, &path, &params, &dir.path().join("out"));
    let exact = service.pixels(&path, &params, Detail::Preview).unwrap();
    let draft = service.pixels(&path, &params, Detail::Draft).unwrap();
    assert!(apart(&exact, &develop::shrink(&file, 1600)) < 1.5);
    assert!(apart(&draft, &develop::shrink(&file, draft.width().max(draft.height()))) < 3.0);
    let before = service.pixels(&path, &Params::default(), Detail::Preview).unwrap();
    let changed = |x: f32, y: f32| {
        let (x, y) = ((x * 1600.0) as u32, (y * 1600.0) as u32);
        (0..3).map(|c| exact.get_pixel(x, y).0[c].abs_diff(before.get_pixel(x, y).0[c]) as u32).sum::<u32>()
    };
    assert!(changed(0.73, 0.22) > 30, "bình đỏ sáng lên");
    assert!(changed(0.97, 0.48) == 0 && changed(0.05, 0.4) == 0, "vải xanh và tường giữ nguyên");
}

#[test]
fn new_maker_films_match_export_and_keep_v1_format() {
    let dir = tempfile::tempdir().unwrap();
    let path = copy(&dir, "m3.jpg", "IMG_1.JPG");
    let service = Service::default();
    let plain = service.pixels(&path, &Params::default(), Detail::Preview).unwrap();

    // Mã màu lạ không làm hỏng ảnh và cho ra đúng như không phim (EC3).
    let unknown = Params { film: "hang-la-2099".into(), strength: 100.0, ..Params::default() };
    assert!(service.pixels(&path, &unknown, Detail::Preview).unwrap() == plain);

    for id in ["ricoh-bleach", "leica-monochrome", "nikon-melancholic", "sony-sh", "canon-autumn"] {
        let zero = Params { film: id.into(), strength: 0.0, ..Params::default() };
        assert!(service.pixels(&path, &zero, Detail::Preview).unwrap() == plain, "{id} ở 0%");

        let half_p = Params { film: id.into(), strength: 50.0, ..Params::default() };
        let full_p = Params { film: id.into(), strength: 100.0, ..Params::default() };
        let half = service.pixels(&path, &half_p, Detail::Preview).unwrap();
        let preview = service.pixels(&path, &full_p, Detail::Preview).unwrap();
        assert!(apart(&preview, &plain) > 2.5, "{id} phải làm đổi màu ảnh so với gốc");
        assert!(apart(&half, &plain) > 1.0 && apart(&half, &preview) > 1.0, "{id} ở 50% nằm giữa");

        let out = dir.path().join(format!("out-{id}"));
        let file = exported(&service, &path, &full_p, &out);
        let full = service.pixels(&path, &full_p, Detail::Full).unwrap();
        assert!(file == through_jpeg(&full), "{id}: Full phải khớp hệt ảnh xuất");
        assert!(apart(&preview, &develop::shrink(&file, 1600)) < 1.5, "{id}: Preview khớp ảnh xuất");
    }

    // Lưu bản chỉnh chỉ chọn màu hãng mới vẫn giữ định dạng version 1 (EC2).
    let edit_params = Params { film: "leica-classic".into(), strength: 85.0, ..Params::default() };
    service.save_edit(&path, &Edit { version: 1, params: edit_params.clone(), ai: None }).unwrap();
    let raw_json: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(mau_phim_core::edits::file_for(&path)).unwrap()).unwrap();
    assert_eq!(raw_json["version"], 1);
    assert_eq!(service.open_photo(&path).unwrap().edit.unwrap().params, edit_params);
}
