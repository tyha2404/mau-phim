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

#[test]
fn measures_again_when_asked() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("IMG_1.JPG");
    RgbImage::from_fn(900, 600, |x, y| Rgb([(x / 4) as u8, (y / 3) as u8, ((x / 7 + y / 5) % 2 * 200) as u8]))
        .save(&path)
        .unwrap();
    let service = Service::default().with_seen(dir.path().join("dữ liệu"));
    let paths = vec![path.clone()];
    assert!(service.survey(paths.clone(), &Survey::default()).unwrap()[0].1.is_some());

    // Hỏng file mà giữ kích thước và giờ sửa: lần tìm thường vẫn tin kết quả đã nhớ.
    let (length, modified) = (fs::metadata(&path).unwrap().len(), fs::metadata(&path).unwrap().modified().unwrap());
    fs::write(&path, vec![0; length as usize]).unwrap();
    fs::File::options().write(true).open(&path).unwrap().set_modified(modified).unwrap();
    assert!(service.survey(paths.clone(), &Survey::default()).unwrap()[0].1.is_some());

    assert!(service.survey(paths, &Survey::again()).unwrap()[0].1.is_none());
}

#[test]
fn surveys_only_what_is_new() {
    use std::os::unix::fs::PermissionsExt as _;

    let dir = tempfile::tempdir().unwrap();
    let (folder, data) = (dir.path().join("ảnh"), dir.path().join("dữ liệu"));
    fs::create_dir(&folder).unwrap();
    let put = |name: &str, shade: u8| -> PathBuf {
        let path = folder.join(name);
        RgbImage::from_fn(900, 600, |x, y| Rgb([(x / 4) as u8, (y / 3) as u8, shade ^ (x / 7 + y / 5) as u8]))
            .save(&path)
            .unwrap();
        path
    };
    let mode = |path: &PathBuf, mode| fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    let service = Service::default().with_seen(data.clone());
    let mut paths = vec![put("IMG_1.JPG", 10), put("IMG_2.JPG", 90)];
    assert!(service.recall(&paths).is_empty(), "chưa xem thì chưa nhớ gì");

    // Thư mục khoá ghi: vẫn nhớ, và không thêm gì vào đó.
    mode(&folder, 0o555);
    let first = service.survey(paths.clone(), &Survey::default()).unwrap();
    mode(&folder, 0o755);
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 2);
    assert_eq!(Service::default().with_seen(data.clone()).recall(&paths), first);

    // Ảnh mới thêm: chỉ nó được đọc. Ảnh cũ bị khoá đọc mà vẫn có kết quả là không đọc lại.
    paths.push(put("IMG_3.JPG", 200));
    assert_eq!(service.recall(&paths).len(), 2);
    mode(&paths[0], 0o000);
    let survey = Survey::default();
    let all = service.survey(paths.clone(), &survey).unwrap();
    mode(&paths[0], 0o644);
    assert_eq!(survey.done(), 3);
    assert!(all.iter().all(|(_, look)| look.is_some()));
    assert_eq!(all[..2], first[..]);

    // Ảnh bị thay thì được đo lại.
    put("IMG_2.JPG", 10);
    fs::write(&paths[1], [fs::read(&paths[1]).unwrap(), vec![0]].concat()).unwrap();
    assert_eq!(service.recall(&paths).len(), 2);

    // Dừng giữa chừng: phần đã đo được nhớ, lần sau chỉ đo phần còn lại.
    let many: Vec<_> = (10..60).map(|n| put(&format!("IMG_{n}.JPG"), n)).collect();
    let survey = Survey::default();
    thread::scope(|scope| {
        scope.spawn(|| {
            while survey.done() == 0 {
                thread::sleep(Duration::from_millis(1));
            }
            survey.stop();
        });
        assert!(service.survey(many.clone(), &survey).is_none());
    });
    let kept = service.recall(&many).len();
    assert!(kept > 0 && kept < 50, "{kept}");
    // Những gì nhớ về ảnh khác trong thư mục không bị mất.
    assert_eq!(service.recall(&paths).len(), 2);
    assert_eq!(service.survey(many.clone(), &Survey::default()).unwrap().len(), 50);
    assert_eq!(service.recall(&many).len(), 50);
}

#[test]
fn asks_and_remembers_what_the_ai_said() {
    use std::os::unix::fs::PermissionsExt as _;

    use mau_phim_core::{best::Grade, lang::Lang};

    let dir = tempfile::tempdir().unwrap();
    let (folder, data, claude) = (dir.path().join("ảnh"), dir.path().join("dữ liệu"), dir.path().join("claude"));
    fs::create_dir(&folder).unwrap();
    fs::copy(concat!(env!("CARGO_MANIFEST_DIR"), "/../app/tests/fake-claude.py"), &claude).unwrap();
    fs::set_permissions(&claude, fs::Permissions::from_mode(0o755)).unwrap();
    let say = |what: &str| fs::write(dir.path().join("sharpness.json"), what).unwrap();
    let calls = || fs::read_to_string(dir.path().join("calls.jsonl")).unwrap_or_default().lines().count();
    let [raw, jpeg, other] = ["IMG_1.CR2", "IMG_1.JPG", "IMG_2.JPG"].map(|name| folder.join(name));
    fs::copy(format!("{SAMPLES}/m3.CR2"), &raw).unwrap();
    fs::copy(format!("{SAMPLES}/m3.jpg"), &jpeg).unwrap();
    fs::copy(format!("{SAMPLES}/m3.jpg"), &other).unwrap();
    let paths = vec![raw.clone(), jpeg.clone(), other.clone()];
    let service = || Service::with_claude(claude.clone(), Duration::from_secs(10)).with_seen(data.clone());
    service().survey(paths.clone(), &Survey::default()).unwrap();
    let shots = vec![vec![raw.clone(), jpeg.clone()], vec![other.clone()]];

    // Chưa đồng ý, hoặc câu trả lời thiếu: không có gì được gửi hay được nhớ.
    assert_eq!(service().ask_sharpness(&shots, false, Lang::Vi).unwrap_err().kind, "consent_needed");
    assert_eq!(calls(), 0);
    say(r#"{"fail": "short"}"#);
    assert_eq!(service().ask_sharpness(&shots, true, Lang::Vi).unwrap_err().kind, "ai_failed");
    assert!(service().opinions(&paths).is_empty());

    say(r#"{"say": ["blurry", "sharp"]}"#);
    let said = service().ask_sharpness(&shots, true, Lang::Vi).unwrap();
    assert_eq!(calls(), 2, "mỗi loạt một lần hỏi");
    let grades = |said: &mau_phim_core::best::Opinions| grades_of(&paths, said);
    let wanted = [Some(Grade::Blurry), Some(Grade::Blurry), Some(Grade::Sharp)];
    assert_eq!(grades(&said), wanted);
    assert_eq!(grades(&service().opinions(&paths)), wanted);
    // Xem lại không làm quên; ảnh bị thay thì quên ý kiến về nó.
    service().survey(paths.clone(), &Survey::default()).unwrap();
    assert_eq!(grades(&service().opinions(&paths)), wanted);
    fs::write(&other, [fs::read(&other).unwrap(), vec![0]].concat()).unwrap();
    service().survey(paths.clone(), &Survey::default()).unwrap();
    assert_eq!(grades(&service().opinions(&paths)), [Some(Grade::Blurry), Some(Grade::Blurry), None]);
}

fn grades_of(paths: &[PathBuf], said: &mau_phim_core::best::Opinions) -> Vec<Option<mau_phim_core::best::Grade>> {
    paths.iter().map(|path| said.get(path).map(|opinion| opinion.grade)).collect()
}
