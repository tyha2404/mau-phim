use std::{
    fs,
    path::{Path, PathBuf},
    thread::sleep,
    time::{Duration, Instant},
};

use mau_phim_core::edits::{Edit, Params, Suggestion, file_for, load, save};
use mau_phim_service::{Reply, Service};
use serde_json::{Value, json};

fn photos(dir: &Path, count: usize) -> Vec<PathBuf> {
    let sample = concat!(env!("CARGO_MANIFEST_DIR"), "/../../samples/m3.jpg");
    let copy = |i| {
        let path = dir.join(format!("IMG_{i}.JPG"));
        fs::copy(sample, &path).expect("chạy scripts/fetch-sample.sh");
        path
    };
    (1..=count).map(copy).collect()
}

fn call(service: &Service, command: &str, args: Value) -> Value {
    match service.call(command, args).unwrap_or_else(|e| panic!("{command}: {e:?}")) {
        Reply::Json(value) => value,
        Reply::Jpeg(_) => panic!("cần JSON"),
    }
}

/// Đợi tới khi trạng thái xuất thoả `ready`.
fn wait(service: &Service, job: &Value, ready: impl Fn(&Value) -> bool) -> Value {
    let started = Instant::now();
    loop {
        let status = call(service, "export_status", json!({"job": job}));
        if ready(&status) {
            return status;
        }
        assert!(started.elapsed() < Duration::from_secs(60), "chờ quá lâu: {status}");
        sleep(Duration::from_millis(10));
    }
}

fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<_> =
        fs::read_dir(folder).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    names
}

#[test]
fn applies_to_selected_photos() {
    let dir = tempfile::tempdir().unwrap();
    let service = Service::default();
    let all = photos(dir.path(), 4);
    let old = Params { film: "acros".into(), exposure: 1.0, ..Params::default() };
    let ai = Suggestion { params: old.clone(), before: None, reason: "r".into(), wish: "w".into(), at: "1".into() };
    save(&all[1], &Edit { version: 1, params: old.clone(), ai: Some(ai.clone()) }).unwrap();
    fs::write(file_for(&all[3]).with_file_name("IMG_4.JPG.json"), r#"{"version": 9, "params": {}}"#).unwrap();

    let new = Params { film: "velvia".into(), shadows: 20.0, ..Params::default() };
    let results = call(&service, "apply_edit", json!({"paths": all[..].to_vec(), "params": new}));
    for photo in &all[..3] {
        assert_eq!(load(photo).unwrap().unwrap().params, new);
    }
    assert_eq!(load(&all[1]).unwrap().unwrap().ai, Some(ai), "giữ đề xuất AI cũ");
    // Trả về bản trước đó, để hoàn tác được cho từng ảnh.
    assert_eq!(results[1]["path"], json!(all[1]));
    assert_eq!(results[1]["before"], json!(old));
    assert_eq!(results[0]["before"], json!(Params::default()));
    assert!(results[0].get("error").is_none());
    assert_eq!(results[3]["error"]["kind"], "newer_version", "một ảnh lỗi không chặn ảnh khác");
}

#[test]
fn export_can_be_stopped() {
    let (dir, out) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let service = Service::default();
    let items: Vec<Value> = photos(dir.path(), 5).iter().map(|p| json!({"path": p, "params": {}})).collect();
    let job = call(&service, "export", json!({"items": items, "folder": out.path()}));
    let status = wait(&service, &job, |s| s["done"].as_u64() >= Some(1));
    assert_eq!((&status["total"], &status["finished"], &status["stopped"]), (&json!(5), &json!(false), &json!(false)));
    call(&service, "export_cancel", json!({"job": job}));

    let status = wait(&service, &job, |s| s["finished"] == true);
    assert_eq!(status["stopped"], true);
    let files = status["files"].as_array().unwrap();
    assert!(!files.is_empty() && files.len() < 5, "{status}");
    sleep(Duration::from_millis(300));
    assert_eq!(names(out.path()).len(), files.len(), "không để lại file dở và không xuất tiếp");
    for file in files {
        mau_phim_core::photo::open(Path::new(file.as_str().unwrap())).unwrap();
    }
    assert!(service.call("export_cancel", json!({"job": 99})).is_err());
}

#[test]
fn one_bad_photo_does_not_stop_the_rest() {
    let (dir, out) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let service = Service::default();
    let good = photos(dir.path(), 2);
    let broken = dir.path().join("hỏng.CR2");
    fs::write(&broken, "không phải ảnh").unwrap();
    let velvia = Params { film: "velvia".into(), ..Params::default() };
    save(&good[1], &Edit { version: 1, params: velvia.clone(), ai: None }).unwrap();

    // Không kèm thông số thì dùng bản chỉnh đã lưu của ảnh đó.
    let items = json!([{"path": good[0], "params": velvia}, {"path": broken}, {"path": good[1]}]);
    let job = call(&service, "export", json!({"items": items, "folder": out.path()}));
    let status = wait(&service, &job, |s| s["finished"] == true);
    assert_eq!((&status["done"], &status["stopped"]), (&json!(3), &json!(false)));
    assert_eq!(names(out.path()), ["IMG_1.jpg", "IMG_2.jpg"]);
    let errors = status["errors"].as_array().unwrap();
    assert_eq!(errors.len(), 1);
    assert_eq!((&errors[0]["path"], &errors[0]["error"]["kind"]), (&json!(broken), &json!("unreadable_photo")));
    let bytes = |name: &str| fs::read(out.path().join(name)).unwrap();
    assert!(bytes("IMG_1.jpg") == bytes("IMG_2.jpg"), "cùng ảnh, cùng thông số thì ra cùng file");
}
