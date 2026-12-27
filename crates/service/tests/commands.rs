use std::{fs, os::unix::fs::PermissionsExt, thread::sleep, time::Duration};

use mau_phim_core::Error;
use mau_phim_service::{Failure, Reply, Service};
use serde_json::{Value, json};

fn json_of(reply: Reply) -> Value {
    match reply {
        Reply::Json(value) => value,
        Reply::Jpeg(_) => panic!("cần JSON"),
    }
}

#[test]
fn errors_say_what_to_do() {
    let dir = tempfile::tempdir().unwrap();
    let service = Service::default();
    let fail = |command: &str, args: Value| service.call(command, args).expect_err(command);

    let gone = fail("list_folder", json!({"folder": dir.path().join("none")}));
    let broken = dir.path().join("a.CR2");
    fs::write(&broken, "khong phai anh").unwrap();
    let unreadable = fail("open_photo", json!({"path": broken}));
    let unknown = fail("nothing", json!({}));
    let bad_input = fail("open_photo", json!({}));

    let good = dir.path().join("b.jpg");
    fs::copy(concat!(env!("CARGO_MANIFEST_DIR"), "/../../samples/m3.jpg"), &good)
        .expect("chạy scripts/fetch-sample.sh");
    let locked = dir.path().join("locked");
    fs::create_dir(&locked).unwrap();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o555)).unwrap();
    let args = json!({"items": [{"path": good, "params": {}}], "folder": locked});
    let job = json_of(service.call("export", args).unwrap());
    let status = loop {
        let status = json_of(service.call("export_status", json!({"job": job})).unwrap());
        if status["finished"] == true {
            break status;
        }
        sleep(Duration::from_millis(50));
    };
    assert_eq!((&status["done"], &status["total"], &status["files"]), (&json!(1), &json!(1), &json!([])));
    assert_eq!(status["errors"][0]["error"]["kind"], "read_only");

    let full = Failure::from(Error::DiskFull("os error 28".into()));
    let newer = Failure::from(Error::NewerVersion);
    let all = [
        (gone, "not_found", "Chọn lại"),
        (unreadable, "unreadable_photo", "Chép lại"),
        (full, "disk_full", "Dọn bớt"),
        (newer, "newer_version", "Cập nhật"),
        (unknown, "unknown", "Thử lại"),
        (bad_input, "unknown", "Thử lại"),
    ];
    for (failure, kind, advice) in all {
        assert_eq!(failure.kind, kind);
        assert!(failure.message.contains(advice), "{kind}: {}", failure.message);
        for raw in ["os error", "Unreadable", "missing field", "No such"] {
            assert!(!failure.message.contains(raw), "chi tiết kỹ thuật chỉ vào log: {}", failure.message);
        }
    }
}
