mod common;

use std::fs;

use common::*;
use mau_phim_core::{
    Error,
    edits::Params,
    export::{Output, export},
    folder, photo,
};

#[test]
fn lists_only_photos() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["b.JPG", "a.CR2", "c.jpeg", "note.txt", "x.CR3", "._a.CR2", ".hidden.jpg"] {
        fs::write(dir.path().join(name), "").unwrap();
    }
    fs::create_dir(dir.path().join("sub.jpg")).unwrap();
    let names: Vec<String> = folder::list(dir.path())
        .unwrap()
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["a.CR2", "b.JPG", "c.jpeg"]);
    assert!(matches!(folder::list(&dir.path().join("none")), Err(Error::NotFound(_))));

    for (path, size) in
        [(sample("m3.CR2"), (320, 213)), (sample("m3.jpg"), (320, 213)), (m3_turned(dir.path(), 6), (213, 320))]
    {
        let small = image::load_from_memory(&folder::thumbnail(&path, 320).unwrap()).unwrap().to_rgb8();
        assert_eq!(small.dimensions(), size, "{path:?}");
    }
}

#[test]
fn vietnamese_paths_work() {
    let dir = tempfile::tempdir().unwrap();
    let place = dir.path().join("Đà Lạt tháng 12 – ảnh đẹp");
    fs::create_dir(&place).unwrap();
    let source = place.join("Buổi sáng ở hồ.jpg");
    image::RgbImage::from_pixel(30, 20, image::Rgb([90, 120, 200])).save(&source).unwrap();
    assert_eq!(folder::list(&place).unwrap(), std::slice::from_ref(&source));
    let photo = photo::open(&source).unwrap();
    let out = export(&source, &photo, &Params::default(), Output::default(), &place).unwrap();
    assert_eq!(out, place.join("Buổi sáng ở hồ-2.jpg"));
}
