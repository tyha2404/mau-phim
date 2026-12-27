mod common;

use std::{fs, path::Path, process::Command};

use common::*;
use exif::{In, Tag};
use mau_phim_core::{
    Error,
    develop::{preview, shrink},
    edits::Params,
    export::{Output, Size, export},
    photo,
};

fn chrome() -> Params {
    Params { film: "classic-chrome".into(), ..Params::default() }
}

/// Trung bình màu của từng ô, để so ảnh lớn với ảnh nhỏ. Mép ô tính theo tỷ lệ, để ô của hai ảnh trùng nhau.
fn blocks(image: &image::RgbImage) -> Vec<[f32; 3]> {
    let (across, down) = (30, 20);
    let (w, h) = image.dimensions();
    let mean = |bx: u32, by: u32| {
        let (mut sum, mut count) = ([0.0f64; 3], 0.0);
        for y in by * h / down..(by + 1) * h / down {
            for x in bx * w / across..(bx + 1) * w / across {
                let p = image.get_pixel(x, y).0;
                (0..3).for_each(|c| sum[c] += p[c] as f64);
                count += 1.0;
            }
        }
        sum.map(|s| (s / count) as f32)
    };
    (0..down).flat_map(|y| (0..across).map(move |x| (x, y))).map(|(x, y)| mean(x, y)).collect()
}

#[test]
fn export_matches_preview() {
    let dir = tempfile::tempdir().unwrap();
    let source = sample("m3.CR2");
    let photo = photo::open(&source).unwrap();
    let velvia = Params { film: "velvia".into(), ..Params::default() };
    for params in [velvia, chrome()] {
        let file = export(&source, &photo, &params, Output::default(), dir.path()).unwrap();
        let exported = image::open(&file).unwrap().to_rgb8();
        assert_eq!(exported.dimensions(), (6000, 4000));
        let shown = preview(&photo, &params, 1600);
        assert_eq!(shown.dimensions(), (1600, 1067));
        let worst = blocks(&shrink(&exported, 1600))
            .iter()
            .zip(blocks(&shown))
            .flat_map(|(a, b)| [0, 1, 2].map(|c| (a[c] - b[c]).abs()))
            .fold(0.0, f32::max);
        assert!(worst < 3.0, "{}: màu lệch {worst}/255 so với xem trước", params.film);
    }
    let file = dir.path().join("m3.jpg");

    let read = |path: &Path| {
        exif::Reader::new().read_from_container(&mut std::io::BufReader::new(fs::File::open(path).unwrap())).unwrap()
    };
    let (before, after) = (read(&source), read(&file));
    for tag in
        [Tag::Make, Tag::Model, Tag::DateTimeOriginal, Tag::ExposureTime, Tag::PhotographicSensitivity, Tag::LensModel]
    {
        let text = |e: &exif::Exif| e.get_field(tag, In::PRIMARY).map(|f| f.display_value().to_string());
        assert_eq!(text(&after), text(&before), "{tag}");
        assert!(text(&after).is_some(), "{tag}");
    }
    assert!(after.get_field(Tag::Orientation, In::PRIMARY).is_none(), "điểm ảnh đã xoay sẵn");
}

#[test]
fn exports_for_sharing() {
    let dir = tempfile::tempdir().unwrap();
    let source = sample("m3.CR2");
    let photo = photo::open(&source).unwrap();
    let shown = preview(&photo, &chrome(), 1600);
    for (size, wanted, most) in [(Size::Share, (2048, 1365), 3_000_000), (Size::Send, (1280, 853), 1_000_000)] {
        let file = export(&source, &photo, &chrome(), Output { size, info: false }, dir.path()).unwrap();
        let bytes = fs::read(&file).unwrap();
        assert!(bytes.len() < most, "{size:?}: {} byte", bytes.len());
        let exported = image::load_from_memory(&bytes).unwrap().to_rgb8();
        assert_eq!(exported.dimensions(), wanted);
        let pairs = blocks(&exported).into_iter().zip(blocks(&shown));
        let worst = pairs.flat_map(|(a, b)| [0, 1, 2].map(|c| (a[c] - b[c]).abs())).fold(0.0, f32::max);
        assert!(worst < 4.0, "{size:?}: màu lệch {worst}/255 so với xem trước");
        // Không còn chút thông tin chụp nào trong file.
        assert!(exif::Reader::new().read_from_container(&mut std::io::Cursor::new(&bytes)).is_err());
        assert!(!bytes.windows(5).any(|part| part == b"Canon"));
    }

    // Ảnh vốn nhỏ thì giữ cỡ của nó.
    let small = dir.path().join("a.jpg");
    image::RgbImage::from_pixel(300, 200, image::Rgb([90, 120, 200])).save(&small).unwrap();
    let output = Output { size: Size::Send, info: true };
    let file = export(&small, &photo::open(&small).unwrap(), &chrome(), output, dir.path()).unwrap();
    assert_eq!(image::image_dimensions(file).unwrap(), (300, 200));
}

#[test]
fn never_overwrites() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("a.jpg");
    image::RgbImage::from_pixel(30, 20, image::Rgb([90, 120, 200])).save(&source).unwrap();
    let before = fs::read(&source).unwrap();
    let photo = photo::open(&source).unwrap();
    let names: Vec<_> =
        (0..3).map(|_| export(&source, &photo, &chrome(), Output::default(), dir.path()).unwrap()).collect();
    assert_eq!(names, ["a-2.jpg", "a-3.jpg", "a-4.jpg"].map(|n| dir.path().join(n)));
    assert_eq!(fs::read(&source).unwrap(), before);
}

/// Ổ đĩa ảo 3 MB, tháo ra khi xong.
struct SmallDisk(tempfile::TempDir);

impl SmallDisk {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let (file, mount) = (dir.path().join("disk.dmg"), dir.path().join("disk"));
        fs::create_dir(&mount).unwrap();
        let run = |command: &mut Command| assert!(command.output().unwrap().status.success(), "{command:?}");
        run(Command::new("hdiutil").args(["create", "-size", "3m", "-fs", "HFS+", "-volname", "mauphim"]).arg(&file));
        run(Command::new("hdiutil").args(["attach", "-nobrowse", "-mountpoint"]).arg(&mount).arg(&file));
        Self(dir)
    }
}

impl Drop for SmallDisk {
    fn drop(&mut self) {
        let _ = Command::new("hdiutil").args(["detach", "-force"]).arg(self.0.path().join("disk")).output();
    }
}

#[test]
fn full_disk_leaves_nothing() {
    let disk = SmallDisk::new();
    let place = disk.0.path().join("disk");
    let photo = photo::open(&sample("m3.jpg")).unwrap();
    let result = export(&sample("m3.jpg"), &photo, &Params::default(), Output::default(), &place);
    assert!(matches!(result, Err(Error::DiskFull(_))), "{result:?}");
    let left: Vec<_> = fs::read_dir(&place).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert!(left.iter().all(|n| !n.to_string_lossy().contains("m3")), "còn sót {left:?}");
}

#[test]
fn original_is_untouched() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["m3.CR2", "m3.jpg"] {
        let source = dir.path().join(name);
        fs::copy(sample(name), &source).unwrap();
        let photo = photo::open(&source).unwrap();
        preview(&photo, &chrome(), 1600);
        export(&source, &photo, &chrome(), Output::default(), dir.path()).unwrap();
        assert!(fs::read(&source).unwrap() == fs::read(sample(name)).unwrap(), "{name} đã bị đổi");
    }
}
