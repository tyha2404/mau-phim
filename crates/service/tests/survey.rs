//! Spec 017: xem cả thư mục.

use std::{fs, path::PathBuf, thread, time::Duration};

use image::{Rgb, RgbImage, imageops};
use mau_phim_core::best::{Verdict, judge};
use mau_phim_service::{Service, Survey};

const SAMPLES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../samples");

#[test]
fn surveys_a_folder() {
    let dir = tempfile::tempdir().unwrap();
    let put = |name: &str| -> PathBuf { dir.path().join(name) };
    // Cùng một tấm: RAW, và JPEG máy ghi cùng lúc. Rồi một bản nhoè của tấm đó.
    fs::copy(format!("{SAMPLES}/m3.CR2"), put("IMG_1.CR2")).unwrap();
    fs::copy(format!("{SAMPLES}/m3.jpg"), put("IMG_1.JPG")).unwrap();
    let sharp = image::open(format!("{SAMPLES}/m3.jpg")).unwrap().into_rgb8();
    let small = imageops::thumbnail(&sharp, 700, 467);
    imageops::resize(&small, 3000, 2000, imageops::FilterType::Triangle).save(put("IMG_2.JPG")).unwrap();
    fs::write(put("IMG_3.JPG"), "không phải ảnh").unwrap();
    RgbImage::from_fn(900, 600, |x, y| Rgb([(x / 4) as u8, (y / 3) as u8, ((x / 7 + y / 5) % 2 * 200) as u8]))
        .save(put("IMG_4.JPG"))
        .unwrap();
    let paths: Vec<_> =
        ["IMG_1.CR2", "IMG_1.JPG", "IMG_2.JPG", "IMG_3.JPG", "IMG_4.JPG"].into_iter().map(put).collect();
    let before: Vec<_> = paths.iter().map(|path| fs::read(path).unwrap()).collect();

    let survey = Survey::default();
    let seen = Service::default().survey(paths.clone(), &survey).expect("không ai bấm dừng");
    assert_eq!(survey.done(), 5);
    assert!(seen.iter().map(|(path, _)| path).eq(&paths), "đúng thứ tự");
    let read: Vec<_> = seen.iter().map(|(_, look)| look.is_some()).collect();
    assert_eq!(read, [true, true, true, false, true]);
    let verdicts = judge(&seen);
    let of = |at: usize| verdicts.get(&paths[at]).copied();
    assert_eq!((of(0), of(1)), (Some(Verdict::Best), Some(Verdict::Best)));
    assert!(matches!(of(2), Some(Verdict::Softer | Verdict::Blurry)), "{:?}", of(2));
    assert_eq!((of(3), of(4)), (None, None));

    // Chỉ đọc: file còn nguyên và không có gì mới.
    assert!(paths.iter().zip(&before).all(|(path, old)| fs::read(path).unwrap() == *old));
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 5);

    // Dừng giữa chừng: không có kết quả, và không đọc nốt.
    let survey = Survey::default();
    let many: Vec<_> = (0..400).map(|_| paths[1].clone()).collect();
    thread::scope(|scope| {
        scope.spawn(|| {
            while survey.done() == 0 {
                thread::sleep(Duration::from_millis(1));
            }
            survey.stop();
        });
        assert!(Service::default().survey(many, &survey).is_none());
    });
    assert!(survey.done() < 40, "{}", survey.done());
    assert_eq!(Service::default().survey(Vec::new(), &Survey::default()), Some(Vec::new()));
}
