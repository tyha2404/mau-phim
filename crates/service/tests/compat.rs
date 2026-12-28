//! App mới phải mở được bản chỉnh và cho ra ảnh giống hệt app cũ (spec 002, US1/AC6 và US1/AC7).
//! `golden/` do app cũ (commit 79c0e30) ghi ra; chỉ tạo lại khi cố ý đổi màu.

use std::{fs, path::Path, thread, time::Duration};

use mau_phim_core::export::Output;
use mau_phim_core::{
    areas::{Area, Near, Shape},
    crop::Crop,
    curves::Curves,
    edits::{self, Params},
    heal::Spot,
};
use mau_phim_service::{Item, Service};

const GOLDEN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden");
const PHOTO: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../samples/m3.jpg");

/// Mã băm FNV-1a của mọi điểm ảnh.
fn hash(file: &Path) -> String {
    let pixels = image::open(file).unwrap().to_rgb8();
    let hash =
        pixels.as_raw().iter().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ *b as u64).wrapping_mul(0x0100_0000_01b3));
    format!("{hash:016x}")
}

#[test]
fn old_edits_open() {
    let dir = tempfile::tempdir().unwrap();
    let photo = dir.path().join("IMG_1.JPG");
    fs::copy(PHOTO, &photo).unwrap();
    fs::create_dir(dir.path().join(".mauphim")).unwrap();
    fs::copy(format!("{GOLDEN}/IMG_1.JPG.json"), edits::file_for(&photo)).unwrap();

    let edit = Service::default().open_photo(&photo).unwrap().edit.unwrap();
    let ai = edit.ai.unwrap();
    assert_eq!(edit.params.film, "classic-chrome");
    assert_eq!(edit.params.exposure, 0.5);
    assert_eq!(ai.before.unwrap().film, "velvia");
    assert_eq!(ai.reason, "Ảnh hơi tối và lạnh.");
}

#[test]
fn old_exports_match() {
    let golden: Vec<(Params, String)> =
        serde_json::from_str(&fs::read_to_string(format!("{GOLDEN}/exports.json")).unwrap()).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let service = Service::default();
    let mut found = Vec::new();
    for (params, _) in &golden {
        let job = service.export(
            vec![Item { path: PHOTO.into(), params: Some(params.clone()) }],
            Output::default(),
            dir.path().into(),
        );
        let status = loop {
            let status = service.export_status(job).unwrap();
            if status.finished {
                break status;
            }
            thread::sleep(Duration::from_millis(20));
        };
        found.push((params.clone(), hash(Path::new(&status.files[0]))));
    }
    assert_eq!(found, golden);
}

#[test]
fn new_settings_are_versioned() {
    let dir = tempfile::tempdir().unwrap();
    let photo = dir.path().join("IMG_1.JPG");
    let save = |params: &Params| {
        Service::default().save_edit(&photo, &edits::Edit { version: 1, params: params.clone(), ai: None }).unwrap();
        serde_json::from_str::<serde_json::Value>(&fs::read_to_string(edits::file_for(&photo)).unwrap()).unwrap()
    };
    // Không dùng gì mới thì app cũ vẫn mở được.
    let plain = save(&Params { film: "velvia".into(), ..Params::default() });
    assert_eq!(plain["version"], 1);
    assert_eq!(plain["params"].as_object().unwrap().len(), 10, "{plain}");

    let mut mixer = edits::Mixer::default();
    mixer[2] = [0.0, 40.0, 0.0];
    let curves = Curves { all: vec![[0.0, 0.1], [1.0, 1.0]], ..Curves::default() };
    let crop = Crop { width: 0.5, turns: 1, angle: 3.0, ..Crop::default() };
    let all = Params { noise: 10.0, sharpness: 20.0, clarity: -30.0, vignette: 40.0, ..Params::default() };
    for params in [
        all,
        Params { mixer, ..Params::default() },
        Params { curves, ..Params::default() },
        Params { crop, ..Params::default() },
    ] {
        assert_eq!(save(&params)["version"], 2, "app cũ không biết phần này nên không được ghi đè");
        assert_eq!(edits::load(&photo).unwrap().unwrap().params, params);
    }
    let shape = Shape::Round { centre: [0.5, 0.25], radius: 0.25, outside: false };
    let area = Area { shape, exposure: 0.5, temperature: 0.0, saturation: 0.0, only: None };
    let params = Params { areas: vec![area], ..Params::default() };
    assert_eq!(save(&params)["version"], 3, "app biết khung cắt vẫn chưa biết vùng");
    assert_eq!(edits::load(&photo).unwrap().unwrap().params, params);
}

#[test]
fn spots_need_a_new_version() {
    let dir = tempfile::tempdir().unwrap();
    let photo = dir.path().join("IMG_1.JPG");
    let spot = Spot { centre: [0.5, 0.25], radius: 0.01, from: [0.6, 0.25] };
    let params = Params { spots: vec![spot], ..Params::default() };
    Service::default().save_edit(&photo, &edits::Edit { version: 1, params: params.clone(), ai: None }).unwrap();
    let file: serde_json::Value = serde_json::from_str(&fs::read_to_string(edits::file_for(&photo)).unwrap()).unwrap();
    assert_eq!(file["version"], 4, "app biết vùng vẫn chưa biết vết");
    assert_eq!(edits::load(&photo).unwrap().unwrap().params, params);
    // Kiểu chỉnh không mang vết theo.
    assert!(Params::default().with_look(&params).spots.is_empty());
    assert_eq!(params.with_look(&Params::default()).spots, params.spots);
}

#[test]
fn areas_by_colour_need_a_new_version() {
    let dir = tempfile::tempdir().unwrap();
    let photo = dir.path().join("IMG_1.JPG");
    let shape = Shape::Fade { from: [0.0, 0.0], to: [0.0, 0.5] };
    let only = Some(Near { colour: [0.25, 0.5, 0.75], spread: 40.0 });
    let area = Area { shape, exposure: 0.5, temperature: 0.0, saturation: 0.0, only };
    let params = Params { areas: vec![area], ..Params::default() };
    Service::default().save_edit(&photo, &edits::Edit { version: 1, params: params.clone(), ai: None }).unwrap();
    let file: serde_json::Value = serde_json::from_str(&fs::read_to_string(edits::file_for(&photo)).unwrap()).unwrap();
    assert_eq!(file["version"], 5, "app biết vết vẫn chưa biết màu của vùng");
    assert_eq!(edits::load(&photo).unwrap().unwrap().params, params);
}
