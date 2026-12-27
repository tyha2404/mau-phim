use std::{
    fs,
    path::{Path, PathBuf},
    thread::sleep,
    time::{Duration, Instant},
};

use mau_phim_core::edits::{Edit, Params, Suggestion, file_for, load, save};
use mau_phim_core::export::Output;
use mau_phim_service::{Item, Job, Service};

fn photos(dir: &Path, count: usize) -> Vec<PathBuf> {
    let sample = concat!(env!("CARGO_MANIFEST_DIR"), "/../../samples/m3.jpg");
    let copy = |i| {
        let path = dir.join(format!("IMG_{i}.JPG"));
        fs::copy(sample, &path).expect("chạy scripts/fetch-sample.sh");
        path
    };
    (1..=count).map(copy).collect()
}

/// Đợi tới khi trạng thái xuất thoả `ready`.
fn wait(service: &Service, job: u64, ready: impl Fn(&Job) -> bool) -> Job {
    let started = Instant::now();
    loop {
        let status = service.export_status(job).unwrap();
        if ready(&status) {
            return status;
        }
        assert!(started.elapsed() < Duration::from_secs(60), "chờ quá lâu: {} ảnh xong", status.done);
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
    let results = service.apply_edit(&all, &new);
    for photo in &all[..3] {
        assert_eq!(load(photo).unwrap().unwrap().params, new);
    }
    assert_eq!(load(&all[1]).unwrap().unwrap().ai, Some(ai), "giữ đề xuất AI cũ");
    // Trả về bản trước đó, để hoàn tác được cho từng ảnh.
    assert_eq!(results[1].path, all[1]);
    assert_eq!(results[1].before, Some(old));
    assert_eq!(results[0].before, Some(Params::default()));
    assert!(results[0].error.is_none());
    assert_eq!(results[3].error.as_ref().unwrap().kind, "newer_version", "một ảnh lỗi không chặn ảnh khác");
}

#[test]
fn export_can_be_stopped() {
    let (dir, out) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let service = Service::default();
    let items = photos(dir.path(), 5).into_iter();
    let items = items.map(|path| Item { path, params: Some(Params::default()) }).collect();
    let job = service.export(items, Output::default(), out.path().into());
    let status = wait(&service, job, |s| s.done >= 1);
    assert_eq!((status.total, status.finished, status.stopped), (5, false, false));
    service.export_cancel(job).unwrap();

    let status = wait(&service, job, |s| s.finished);
    assert!(status.stopped);
    let files = status.files;
    assert!(!files.is_empty() && files.len() < 5, "{files:?}");
    sleep(Duration::from_millis(300));
    assert_eq!(names(out.path()).len(), files.len(), "không để lại file dở và không xuất tiếp");
    for file in &files {
        mau_phim_core::photo::open(Path::new(file)).unwrap();
    }
    assert!(service.export_cancel(99).is_err());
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
    let item = |path: &PathBuf, params| Item { path: path.clone(), params };
    let items = vec![item(&good[0], Some(velvia)), item(&broken, None), item(&good[1], None)];
    let job = service.export(items, Output::default(), out.path().into());
    let status = wait(&service, job, |s| s.finished);
    assert_eq!((status.done, status.stopped), (3, false));
    assert_eq!(names(out.path()), ["IMG_1.jpg", "IMG_2.jpg"]);
    let errors = status.errors;
    assert_eq!(errors.len(), 1);
    assert_eq!((&errors[0].path, errors[0].error.kind), (&broken, "unreadable_photo"));
    let bytes = |name: &str| fs::read(out.path().join(name)).unwrap();
    assert!(bytes("IMG_1.jpg") == bytes("IMG_2.jpg"), "cùng ảnh, cùng thông số thì ra cùng file");
}
