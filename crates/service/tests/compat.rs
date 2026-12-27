//! App mới phải mở được bản chỉnh và cho ra ảnh giống hệt app cũ (spec 002, US1/AC6 và US1/AC7).
//! `golden/` do app cũ (commit 79c0e30) ghi ra; chỉ tạo lại khi cố ý đổi màu.

use std::{fs, path::Path, thread, time::Duration};

use mau_phim_core::edits::{self, Params};
use mau_phim_service::{Reply, Service};
use serde_json::{Value, json};

const GOLDEN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden");
const PHOTO: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../samples/m3.jpg");

fn call(service: &Service, command: &str, args: Value) -> Value {
    match service.call(command, args).unwrap() {
        Reply::Json(value) => value,
        Reply::Jpeg(_) => panic!("{command} trả về ảnh"),
    }
}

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

    let edit = &call(&Service::default(), "open_photo", json!({"path": photo}))["edit"];
    assert_eq!(edit["params"]["film"], "classic-chrome");
    assert_eq!(edit["params"]["exposure"], 0.5);
    assert_eq!(edit["ai"]["before"]["film"], "velvia");
    assert_eq!(edit["ai"]["reason"], "Ảnh hơi tối và lạnh.");
}

#[test]
fn old_exports_match() {
    let golden: Vec<(Params, String)> =
        serde_json::from_str(&fs::read_to_string(format!("{GOLDEN}/exports.json")).unwrap()).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let service = Service::default();
    let mut found = Vec::new();
    for (params, _) in &golden {
        let job =
            call(&service, "export", json!({"items": [{"path": PHOTO, "params": params}], "folder": dir.path()}));
        let status = loop {
            let status = call(&service, "export_status", json!({"job": job}));
            if status["finished"] == true {
                break status;
            }
            thread::sleep(Duration::from_millis(20));
        };
        found.push((params.clone(), hash(Path::new(status["files"][0].as_str().unwrap()))));
    }
    assert_eq!(found, golden);
}
