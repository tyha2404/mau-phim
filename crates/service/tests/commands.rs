use std::{fs, os::unix::fs::PermissionsExt, thread::sleep, time::Duration};

use mau_phim_core::Error;
use mau_phim_core::export::Output;
use mau_phim_service::{Failure, Item, Service};

#[test]
fn errors_say_what_to_do() {
    let dir = tempfile::tempdir().unwrap();
    let service = Service::default();

    let gone = service.list_folder(&dir.path().join("none")).unwrap_err();
    let broken = dir.path().join("a.CR2");
    fs::write(&broken, "khong phai anh").unwrap();
    let unreadable = service.open_photo(&broken).unwrap_err();
    let unknown = Failure::crashed("missing field");

    let good = dir.path().join("b.jpg");
    fs::copy(concat!(env!("CARGO_MANIFEST_DIR"), "/../../samples/m3.jpg"), &good)
        .expect("chạy scripts/fetch-sample.sh");
    let locked = dir.path().join("locked");
    fs::create_dir(&locked).unwrap();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o555)).unwrap();
    let job = service.export(vec![Item { path: good, params: Some(Default::default()) }], Output::default(), locked);
    let status = loop {
        let status = service.export_status(job).unwrap();
        if status.finished {
            break status;
        }
        sleep(Duration::from_millis(50));
    };
    assert_eq!((status.done, status.total, status.files.len()), (1, 1, 0));
    assert_eq!(status.errors[0].error.kind, "read_only");

    let full = Failure::from(Error::DiskFull("os error 28".into()));
    let newer = Failure::from(Error::NewerVersion);
    let all = [
        (gone, "not_found", "Chọn lại"),
        (unreadable, "unreadable_photo", "Chép lại"),
        (full, "disk_full", "Dọn bớt"),
        (newer, "newer_version", "Cập nhật"),
        (unknown, "unknown", "Thử lại"),
    ];
    for (failure, kind, advice) in all {
        assert_eq!(failure.kind, kind);
        assert!(failure.message.vi.contains(advice), "{kind}: {}", failure.message.vi);
        for raw in ["os error", "Unreadable", "missing field", "No such"] {
            assert!(!failure.message.vi.contains(raw), "chi tiết kỹ thuật chỉ vào log: {}", failure.message.vi);
        }
    }
}
