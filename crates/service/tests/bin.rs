//! Spec 014: chuyển ảnh vào Thùng rác.

use std::{
    fs,
    path::{Path, PathBuf},
    process::{self, Command},
};

use mau_phim_service::{Binned, Service};

fn put(folder: &Path, name: &str) -> PathBuf {
    let path = folder.join(name);
    fs::write(&path, name).unwrap();
    path
}

fn kinds(results: &[Binned]) -> Vec<Option<&'static str>> {
    results.iter().map(|one| one.error.as_ref().map(|error| error.kind)).collect()
}

fn lock(path: &Path, on: bool) {
    let flag = if on { "uchg" } else { "nouchg" };
    assert!(Command::new("chflags").arg(flag).arg(path).status().unwrap().success());
}

#[test]
fn bins_photos_one_by_one() {
    let dir = tempfile::tempdir().unwrap();
    let bin = dir.path().join("thùng rác");
    fs::create_dir(&bin).unwrap();
    // Tên riêng của lần chạy này, để tìm lại được trong Thùng rác thật.
    let name = format!("mau-phim-test-{}", process::id());

    for service in [Service::default().with_bin(bin.clone()), Service::default()] {
        let photos = tempfile::tempdir().unwrap();
        let home = photos.path();
        let first = put(home, &format!("{name} Ảnh 1.JPG"));
        let locked = put(home, "khoá.JPG");
        let last = put(home, &format!("{name} 2.CR2"));
        let kept = put(home, "giữ.JPG");
        lock(&locked, true);
        // Ảnh bị khoá ở lại, ảnh đã mất từ trước không phải là lỗi, ảnh sau đó vẫn được dọn.
        let results = service.bin(&[first.clone(), locked.clone(), home.join("đã mất.JPG"), last.clone()]);
        lock(&locked, false);
        assert_eq!(kinds(&results), [None, Some("photo_locked"), None, None]);
        let missing: Vec<_> = results.iter().map(|one| one.missing).collect();
        assert_eq!(missing, [false, false, true, false]);
        assert!(!first.exists() && !last.exists() && locked.exists() && kept.exists());

        // Rút thẻ nhớ thì không được coi là đã dọn xong.
        assert_eq!(kinds(&service.bin(&[home.join("đã rút/IMG_1.JPG")])), [Some("not_found")]);
    }
    assert_eq!(fs::read_to_string(bin.join(format!("{name} 2.CR2"))).unwrap(), format!("{name} 2.CR2"));

    // Lần thứ hai dùng Thùng rác của máy: file còn nguyên ở đó. Dọn đúng hai file của test này.
    let system = PathBuf::from(std::env::var_os("HOME").unwrap()).join(".Trash");
    for each in [format!("{name} Ảnh 1.JPG"), format!("{name} 2.CR2")] {
        let binned = system.join(&each);
        assert_eq!(fs::read_to_string(&binned).unwrap(), each, "phải lấy lại được");
        fs::remove_file(binned).unwrap();
    }

    // Ổ không có Thùng rác: báo, và ảnh vẫn ở đó.
    let photo = put(dir.path(), "IMG_1.JPG");
    let without = Service::default().with_bin(dir.path().join("không có"));
    assert_eq!(kinds(&without.bin(std::slice::from_ref(&photo))), [Some("no_bin")]);
    assert!(photo.exists());
}
