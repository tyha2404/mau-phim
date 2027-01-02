//! Spec 017: tìm ảnh nét nhất.

use gpui_kit::{AppContext as _, TestAppContext, test::TestWindowExt as _};
use image::{Rgb, RgbImage};
use mau_phim_core::marks::Mark;

use crate::{
    notices::Kind,
    test_support::{Bench, Setup},
};

fn noise(x: u32, y: u32) -> u32 {
    let mut h = x.wrapping_mul(0x9E37_79B1) ^ y.wrapping_mul(0x85EB_CA77);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h ^ (h >> 13)
}

/// Cảnh số `scene`: các mảng màu lớn của riêng nó và chi tiết nhỏ, nhoè `blur` điểm.
fn put(setup: &Setup, name: &str, scene: u32, blur: u32) {
    let crisp = RgbImage::from_fn(900, 600, |x, y| {
        let patch = noise(x / 100 + scene * 31, y / 100);
        Rgb([0, 8, 16].map(|shift| ((patch >> shift) % 150 + noise(x / 3, y / 3) % 100) as u8))
    });
    let image = RgbImage::from_fn(900, 600, |x, y| {
        let near = |c: usize| (0..blur).map(|k| crisp.get_pixel((x + k).min(899), y).0[c] as u32).sum::<u32>() / blur;
        Rgb([near(0) as u8, near(1) as u8, near(2) as u8])
    });
    image.save(setup.photos().join(name)).unwrap();
}

fn open(setup: Setup, cx: &mut TestAppContext) -> Bench {
    let bench = setup.open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    bench
}

/// Tìm, và không gửi gì cho AI nếu app hỏi.
fn find(bench: &Bench, cx: &mut TestAppContext) -> String {
    let said = find_and_stay(bench, cx);
    if bench.find(cx, "sharp-consent").is_some() {
        bench.click(cx, "sharp-decline");
    }
    said
}

/// Tìm và để yên hộp hỏi đồng ý.
fn find_and_stay(bench: &Bench, cx: &mut TestAppContext) -> String {
    bench.click(cx, "best-find");
    bench.wait(cx, "xem xong", |view| !view.is_finding() && view.notice("best").is_some_and(|n| n.kind == Kind::Done));
    cx.read_entity(&bench.view, |view, _| view.notice("best").unwrap().text.to_string())
}

fn tag(bench: &Bench, cx: &mut TestAppContext, name: &str) -> Option<String> {
    let id = gpui_kit::SharedString::from(format!("verdict-{name}"));
    bench.find(cx, id).and_then(|tag| tag.label().map(str::to_owned))
}

fn shown(bench: &Bench, cx: &mut TestAppContext) -> Vec<String> {
    cx.read_entity(&bench.view, |view, _| view.photos.iter().flatten().map(|photo| photo.name.clone()).collect())
}

/// Loạt 2, 3, 4 giống nhau và tấm 3 bị rung; 1 đứng riêng; 5 là file hỏng.
fn series() -> Setup {
    let setup = Setup::new().file("IMG_5.JPG", "không phải ảnh");
    for (name, scene, blur) in [("IMG_1.JPG", 1, 1), ("IMG_2.JPG", 2, 1), ("IMG_3.JPG", 2, 7), ("IMG_4.JPG", 2, 1)] {
        put(&setup, name, scene, blur);
    }
    setup
}

#[gpui_kit::test]
fn finds_the_sharpest(cx: &mut TestAppContext) {
    let bench = open(series(), cx);
    assert!(bench.find(cx, "show-worth").is_none() && tag(&bench, cx, "IMG_2").is_none());
    let said = find(&bench, cx);
    assert!(said.contains("2 ảnh giống") && said.contains("Không đọc được 1 ảnh"), "{said}");
    let tags = ["IMG_1", "IMG_2", "IMG_3", "IMG_4", "IMG_5"].map(|name| tag(&bench, cx, name));
    let tags: Vec<_> = tags.iter().map(|tag| tag.as_deref().unwrap_or("-")).collect();
    assert!(
        tags == ["-", "Nét nhất", "Kém nét", "Tương tự", "-"] || tags == ["-", "Tương tự", "Kém nét", "Nét nhất", "-"],
        "{tags:?}"
    );
    // Chỉ gợi ý: không ảnh nào bị đánh dấu.
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.count(Mark::Keep) + view.count(Mark::Reject)), 0);

    // Không có gì để nói thì nói vậy, và không hiện bộ lọc.
    let setup = Setup::new();
    put(&setup, "IMG_1.JPG", 1, 1);
    put(&setup, "IMG_2.JPG", 2, 1);
    let plain = open(setup, cx);
    let said = find(&plain, cx);
    assert!(said.contains("Không thấy ảnh nào giống nhau"), "{said}");
    assert!(plain.find(cx, "show-worth").is_none() && plain.find(cx, "best-find").is_some());

    // Đang xem dở: thấy tiến độ, bấm nữa không chạy thêm, vẫn đánh dấu được, và dừng được.
    let many = (0..30).fold(series(), |setup, n| setup.large_photo(&format!("IMG_{}.JPG", 10 + n), n as u8));
    let bench = open(many, cx);
    bench.act_midway(cx, |window, cx| window.click("best-find", cx));
    assert!(cx.read_entity(&bench.view, |view, _| view.is_finding()));
    assert!(bench.find(cx, "best-find").is_none());
    let progress = bench.find(cx, "best-progress").expect("tiến độ").label().unwrap().to_owned();
    assert!(progress.contains("/ 35"), "{progress}");
    bench.act_midway(cx, |window, cx| window.press("p", cx));
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.count(Mark::Keep)), 1);
    bench.act_midway(cx, |window, cx| window.click("best-stop", cx));
    assert!(cx.read_entity(&bench.view, |view, _| !view.is_finding() && !view.has_verdicts()));
    assert!(bench.find(cx, "best-find").is_some());

    // Mở thư mục khác khi đang xem: kết quả cũ không theo sang.
    bench.act_midway(cx, |window, cx| window.click("best-find", cx));
    let other = bench.folder("khác");
    std::fs::copy(bench.photos().join("IMG_1.JPG"), other.join("A.JPG")).unwrap();
    std::fs::copy(bench.photos().join("IMG_2.JPG"), other.join("B.JPG")).unwrap();
    bench.act(cx, |_, cx| {
        bench.view.update(cx, |view, cx| {
            view.settings.folder = Some(other);
            view.load_folder(cx);
        })
    });
    bench.wait(cx, "thư mục khác", |view| view.is_ready() && view.current_name().as_deref() == Some("A"));
    assert!(cx.read_entity(&bench.view, |view, _| !view.is_finding() && !view.has_verdicts()));
    assert!(cx.read_entity(&bench.view, |view, _| view.notice("best").is_none()));
}

#[gpui_kit::test]
fn two_filters_split_the_folder(cx: &mut TestAppContext) {
    let bench = open(series().window(960., 640.), cx);
    find(&bench, cx);
    let best = if tag(&bench, cx, "IMG_2").as_deref() == Some("Nét nhất") { "IMG_2" } else { "IMG_4" };
    let other = if best == "IMG_2" { "IMG_4" } else { "IMG_2" };

    // Cửa sổ nhỏ nhất: hai bộ lọc nằm gọn trong dải, và vẫn thấy trọn ba ảnh.
    let bounds = |cx: &mut TestAppContext, id: &str| bench.find(cx, id.to_owned()).expect("phải có").bounds();
    let (worth, rest) = (bounds(cx, "show-worth"), bounds(cx, "show-rest"));
    assert!(worth.top() == rest.top() && f32::from(rest.right()) <= 132. && rest.left() >= worth.right());
    assert!(bounds(cx, "photo-IMG_3").bottom() <= bounds(cx, "picking").top());
    let reject = bounds(cx, "reject-softer");
    assert!(reject.left() >= rest.right() && f32::from(reject.right()) <= 132., "{reject:?}");

    bench.click(cx, "show-worth");
    assert_eq!(shown(&bench, cx), ["IMG_1.JPG".to_owned(), format!("{best}.JPG"), "IMG_5.JPG".into()]);
    assert_eq!(bench.find(cx, "show-worth").unwrap().label(), Some("Nên xem: 3"));
    bench.click(cx, "show-rest");
    let mut rest = vec!["IMG_3.JPG".to_owned(), format!("{other}.JPG")];
    rest.sort();
    assert_eq!(shown(&bench, cx), rest);
    bench.wait(cx, "ảnh đầu của bộ lọc", |view| view.is_ready());

    // Loại như thường; ảnh vẫn ở trong bộ lọc.
    bench.press(cx, "x");
    assert_eq!(shown(&bench, cx), rest);
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.count(Mark::Reject)), 1);
    bench.press(cx, "x");

    // Dọn mất tấm nét nhất: tấm tương tự thành nét nhất.
    let path = bench.photos().join(format!("{best}.JPG"));
    bench.act(cx, |_, cx| {
        bench.view.update(cx, |view, cx| {
            view.mark_photos(&[path], Mark::Reject, cx);
            view.bin_rejected(cx);
        })
    });
    bench.wait(cx, "dọn xong", |view| view.notice("bin").is_some_and(|n| n.kind == Kind::Done));
    bench.click(cx, "show-all");
    assert_eq!(tag(&bench, cx, other).as_deref(), Some("Nét nhất"));

    // Dọn nốt tấm kém nét: loạt còn một tấm nên hết nhãn, và hết hai bộ lọc.
    bench.click(cx, "show-rest");
    let path = bench.photos().join("IMG_3.JPG");
    bench.act(cx, |_, cx| {
        bench.view.update(cx, |view, cx| {
            view.mark_photos(&[path], Mark::Reject, cx);
            view.bin_rejected(cx);
        })
    });
    bench.wait(cx, "dọn xong", |view| view.photos.as_ref().is_some_and(|photos| photos.len() == 3));
    assert!(tag(&bench, cx, other).is_none() && bench.find(cx, "show-rest").is_none());
    assert_eq!(shown(&bench, cx), ["IMG_1.JPG".to_owned(), format!("{other}.JPG"), "IMG_5.JPG".into()]);
}

fn marked(bench: &Bench, cx: &mut TestAppContext, file: &str) -> Option<Mark> {
    let path = bench.photos().join(file);
    cx.read_entity(&bench.view, |view, _| view.mark_of(&path))
}

#[gpui_kit::test]
fn rejects_the_softer_and_blurry(cx: &mut TestAppContext) {
    let setup = Setup::new();
    // Loạt 2, 3, 4: tấm 3 (hai file cùng tên) và tấm 4 bị rung. 6 đứng riêng và mất nét hẳn.
    for (name, scene, blur) in [
        ("IMG_1.JPG", 1, 1),
        ("IMG_2.JPG", 2, 1),
        ("IMG_3.JPG", 2, 7),
        ("IMG_3.jpeg", 2, 7),
        ("IMG_4.JPG", 2, 7),
        ("IMG_6.JPG", 3, 1),
    ] {
        put(&setup, name, scene, blur);
    }
    let lost = setup.photos().join("IMG_6.JPG");
    image::imageops::blur(&image::open(&lost).unwrap().into_rgb8(), 12.0).save(&lost).unwrap();
    let bench = open(setup, cx);
    assert!(bench.find(cx, "reject-softer").is_none(), "chưa tìm thì chưa có gì để loại");
    bench.click(cx, "show-all");
    bench.press(cx, "cmd-a");
    bench.press(cx, "escape");
    find(&bench, cx);
    assert_eq!(tag(&bench, cx, "IMG_6").as_deref(), Some("Có thể mờ"));
    // Tìm xong thì chưa ảnh nào bị đánh dấu.
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.count(Mark::Keep) + view.count(Mark::Reject)), 0);

    // IMG_4 đã được giữ: nút không đụng tới, và không tính nó.
    let kept = bench.photos().join("IMG_4.JPG");
    bench.act(cx, |_, cx| bench.view.update(cx, |view, cx| view.mark_photos(&[kept], Mark::Keep, cx)));
    let label = bench.find(cx, "reject-softer").expect("nút loại").label().unwrap().to_owned();
    assert_eq!(label, "Loại 3 ảnh kém nét và mờ");
    // Đang dọn hay đang áp kiểu thì nút bị khoá.
    for busy in [true, false] {
        bench.act(cx, |_, cx| {
            bench.view.update(cx, |view, cx| {
                (view.binning, view.applying) = (busy, !busy);
                cx.notify();
            })
        });
        bench.click(cx, "reject-softer");
        assert_eq!(cx.read_entity(&bench.view, |view, _| view.count(Mark::Reject)), 0, "phải bị khoá");
        bench.act(cx, |_, cx| {
            bench.view.update(cx, |view, cx| {
                (view.binning, view.applying) = (false, false);
                cx.notify();
            })
        });
    }
    bench.click(cx, "reject-softer");
    let files = ["IMG_1.JPG", "IMG_2.JPG", "IMG_3.JPG", "IMG_3.jpeg", "IMG_4.JPG", "IMG_6.JPG"];
    let (keep, out) = (Some(Mark::Keep), Some(Mark::Reject));
    let now = files.map(|file| marked(&bench, cx, file));
    assert_eq!(now, [None, None, out, out, keep, out]);
    assert!(files.iter().all(|file| bench.photos().join(file).exists()), "không file nào bị di chuyển");
    assert!(bench.find(cx, "reject-softer").is_none(), "không còn ảnh nào để loại");

    bench.click(cx, "undo-marks");
    let now = files.map(|file| marked(&bench, cx, file));
    assert_eq!(now, [None, None, None, None, keep, None]);
    assert!(bench.find(cx, "reject-softer").is_some());
}

#[gpui_kit::test]
fn a_series_left_with_nothing_is_said(cx: &mut TestAppContext) {
    let setup = Setup::new();
    for name in ["IMG_1.JPG", "IMG_2.JPG"] {
        put(&setup, name, 2, 1);
        let path = setup.photos().join(name);
        image::imageops::blur(&image::open(&path).unwrap().into_rgb8(), 12.0).save(&path).unwrap();
    }
    put(&setup, "IMG_3.JPG", 1, 1);
    let bench = open(setup, cx);
    find(&bench, cx);
    assert_eq!(tag(&bench, cx, "IMG_1").as_deref(), Some("Có thể mờ"));
    bench.click(cx, "reject-softer");
    let said = cx.read_entity(&bench.view, |view, _| view.notice("group-marks").unwrap().text.to_string());
    assert_eq!(said, "Đã loại 2 ảnh. 1 loạt không còn tấm nào.");
    assert!(bench.find(cx, "undo-marks").is_some());
}

fn reload(bench: &Bench, cx: &mut TestAppContext) {
    bench.act(cx, |_, cx| bench.view.update(cx, |view, cx| view.load_folder(cx)));
    bench.wait(cx, "đọc lại", |view| view.is_ready());
}

#[gpui_kit::test]
fn verdicts_come_back(cx: &mut TestAppContext) {
    let bench = open(series(), cx);
    find(&bench, cx);
    let before = ["IMG_2", "IMG_3", "IMG_4"].map(|name| tag(&bench, cx, name));
    reload(&bench, cx);
    assert_eq!(["IMG_2", "IMG_3", "IMG_4"].map(|name| tag(&bench, cx, name)), before);
    assert!(bench.find(cx, "show-rest").is_some() && bench.find(cx, "best-more").is_none());
    // Không ảnh nào bị đánh dấu chỉ vì nhớ nhãn.
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.count(Mark::Reject)), 0);
}

#[gpui_kit::test]
fn offers_to_look_at_the_rest(cx: &mut TestAppContext) {
    let bench = open(series(), cx);
    let label = |cx: &mut TestAppContext| bench.find(cx, "best-more").map(|it| it.label().unwrap().to_owned());
    assert_eq!(label(cx), None, "chưa xem lần nào thì chỉ có nút tìm");
    find(&bench, cx);

    // Thêm hai ảnh: nhãn cũ còn, và app nói còn bao nhiêu ảnh chưa xem.
    let setup_photos = bench.photos();
    std::fs::copy(setup_photos.join("IMG_1.JPG"), setup_photos.join("IMG_6.JPG")).unwrap();
    std::fs::copy(setup_photos.join("IMG_1.JPG"), setup_photos.join("IMG_7.JPG")).unwrap();
    reload(&bench, cx);
    assert!(tag(&bench, cx, "IMG_3").is_some());
    assert_eq!(label(cx).as_deref(), Some("Xem tiếp 2 ảnh"));

    // Dừng giữa chừng rồi tìm lại: đi tiếp, và xong thì hết lời mời.
    bench.act_midway(cx, |window, cx| window.click("best-more", cx));
    assert!(cx.read_entity(&bench.view, |view, _| view.is_finding()));
    bench.act_midway(cx, |window, cx| window.click("best-stop", cx));
    find(&bench, cx);
    assert_eq!(label(cx), None);
    assert!(tag(&bench, cx, "IMG_3").is_some());

    // Không có gì giống nhau nhưng còn ảnh chưa xem: nút tìm nói đúng như vậy.
    let setup = Setup::new();
    put(&setup, "IMG_1.JPG", 1, 1);
    put(&setup, "IMG_2.JPG", 2, 1);
    let plain = open(setup, cx);
    find(&plain, cx);
    std::fs::copy(plain.photos().join("IMG_1.JPG"), plain.photos().join("IMG_9.JPG")).unwrap();
    reload(&plain, cx);
    let more = plain.find(cx, "best-more").expect("nút xem tiếp");
    assert_eq!(more.label(), Some("Xem tiếp 1 ảnh"));
    assert!(plain.find(cx, "best-find").is_none());
}

#[gpui_kit::test]
fn an_odd_shot_does_not_split_a_series(cx: &mut TestAppContext) {
    let setup = Setup::new();
    for (name, scene, blur) in [("IMG_1.JPG", 2, 1), ("IMG_2.JPG", 1, 1), ("IMG_3.JPG", 2, 7)] {
        put(&setup, name, scene, blur);
    }
    let bench = open(setup, cx);
    find(&bench, cx);
    assert_eq!(tag(&bench, cx, "IMG_1").as_deref(), Some("Nét nhất"));
    assert_eq!(tag(&bench, cx, "IMG_3").as_deref(), Some("Kém nét"));
    assert_eq!(tag(&bench, cx, "IMG_2"), None);
}

#[gpui_kit::test]
fn the_subject_beats_the_background(cx: &mut TestAppContext) {
    let setup = Setup::new();
    // IMG_1 nét vào nền ở hai bên, IMG_2 nét vào chủ thể ở giữa; máy ghi đúng chỗ nó đã lấy nét.
    for (name, subject, focus) in [("IMG_1.JPG", false, [-330, 0, 200, 300]), ("IMG_2.JPG", true, [0, 0, 240, 300])] {
        put(&setup, name, 2, 1);
        let path = setup.photos().join(name);
        let crisp = image::open(&path).unwrap().into_rgb8();
        let soft = image::imageops::blur(&crisp, 2.5);
        let mixed = RgbImage::from_fn(900, 600, |x, y| {
            let middle = (300..600).contains(&x);
            *if middle == subject { &crisp } else { &soft }.get_pixel(x, y)
        });
        let shot = crate::m3::Shot { focus: Some(((900, 600), focus)), ..Default::default() };
        crate::m3::write(&path, &mixed, &shot);
    }
    let bench = open(setup, cx);
    find(&bench, cx);
    assert_eq!(tag(&bench, cx, "IMG_2").as_deref(), Some("Nét nhất"));
    assert_eq!(tag(&bench, cx, "IMG_1").as_deref(), Some("Kém nét"));
}

/// Spec 019: dặn `claude` giả trả lời gì về độ nét.
fn ai_says(bench: &Bench, what: &str) {
    std::fs::write(bench.photos().with_file_name("sharpness.json"), what).unwrap();
}

/// Số ảnh gửi đi trong từng lần hỏi.
fn asked(bench: &Bench) -> Vec<usize> {
    let log = std::fs::read_to_string(bench.photos().with_file_name("calls.jsonl")).unwrap_or_default();
    let images =
        |line: &str| serde_json::from_str::<serde_json::Value>(line).unwrap()["images"].as_array().unwrap().len();
    log.lines().map(images).collect()
}

fn answered(bench: &Bench, cx: &mut TestAppContext) {
    bench.wait(cx, "AI trả lời", |view| !view.is_asking_sharpness());
}

fn reason(bench: &Bench, cx: &mut TestAppContext) -> Option<String> {
    bench.find(cx, "ai-reason").map(|it| it.label().unwrap().to_owned())
}

fn see(bench: &Bench, cx: &mut TestAppContext, name: &'static str) {
    bench.click(cx, name);
    bench.wait(cx, name, |view| view.is_ready());
}

/// Đợi tới khi yêu cầu thứ `count` đã tới `claude`.
fn sent(bench: &Bench, cx: &mut TestAppContext, count: usize) {
    let start = std::time::Instant::now();
    while asked(bench).len() < count {
        assert!(start.elapsed().as_secs() < 10, "chưa gửi");
        cx.run_until_parked();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

const SECOND: &str = r#"{"say": ["blurry", "sharp", "soft"]}"#;

#[gpui_kit::test]
fn ai_gives_a_second_opinion(cx: &mut TestAppContext) {
    let bench = open(series(), cx);
    ai_says(&bench, SECOND);
    // Một nút: đo trên máy rồi hỏi AI. Chưa đồng ý thì không gửi gì, và vẫn có nhãn của app.
    find_and_stay(&bench, cx);
    assert!(bench.find(cx, "sharp-consent").is_some());
    assert_eq!(tag(&bench, cx, "IMG_3").as_deref(), Some("Kém nét"));
    bench.click(cx, "sharp-decline");
    assert!(bench.find(cx, "sharp-consent").is_none() && asked(&bench).is_empty());
    assert!(bench.find(cx, "ask-sharp").is_none(), "không có nút thứ hai");

    find_and_stay(&bench, cx);
    bench.click(cx, "sharp-agree");
    answered(&bench, cx);
    // Chỉ loạt được gửi, một lần, ba tấm.
    assert_eq!(asked(&bench), [3]);
    let tags = ["IMG_2", "IMG_3", "IMG_4"].map(|name| tag(&bench, cx, name));
    assert_eq!(tags.map(Option::unwrap), ["Kém nét", "Tương tự", "Nét nhất"]);
    assert!(bench.find(cx, "best-find").is_none(), "hỏi đủ rồi");
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.count(Mark::Keep) + view.count(Mark::Reject)), 0);
    // Lý do hiện cạnh đúng ảnh của nó; ảnh đứng riêng thì không có.
    assert_eq!(reason(&bench, cx), None);
    see(&bench, cx, "photo-IMG_2");
    assert_eq!(reason(&bench, cx).as_deref(), Some("Kém nét · AI: vì ảnh 1"));
    see(&bench, cx, "photo-IMG_4");
    assert_eq!(reason(&bench, cx).as_deref(), Some("Nét nhất · AI: vì ảnh 3"));
}

#[gpui_kit::test]
fn ai_answers_come_back(cx: &mut TestAppContext) {
    let bench = open(series(), cx);
    ai_says(&bench, SECOND);
    find_and_stay(&bench, cx);
    bench.click(cx, "sharp-agree");
    answered(&bench, cx);
    reload(&bench, cx);
    let tags = ["IMG_2", "IMG_3", "IMG_4"].map(|name| tag(&bench, cx, name));
    assert_eq!(tags.map(Option::unwrap), ["Kém nét", "Tương tự", "Nét nhất"]);
    see(&bench, cx, "photo-IMG_2");
    assert_eq!(reason(&bench, cx).as_deref(), Some("Kém nét · AI: vì ảnh 1"));
    assert!(bench.find(cx, "best-find").is_none());
    assert_eq!(asked(&bench), [3], "không hỏi lại");
}

#[gpui_kit::test]
fn ai_trouble_loses_nothing(cx: &mut TestAppContext) {
    let setup = Setup::new();
    for (name, scene) in [("IMG_1.JPG", 2), ("IMG_2.JPG", 2), ("IMG_3.JPG", 3), ("IMG_4.JPG", 3)] {
        put(&setup, name, scene, 1);
    }
    let bench = open(setup, cx);
    ai_says(&bench, r#"{"fail": "login"}"#);
    find_and_stay(&bench, cx);
    let before = ["IMG_1", "IMG_2", "IMG_3", "IMG_4"].map(|name| tag(&bench, cx, name));
    bench.click(cx, "sharp-agree");
    answered(&bench, cx);
    // Lỗi thì dừng ở loạt đầu, nhãn giữ nguyên, và có cách thử lại.
    assert_eq!(asked(&bench), [2]);
    assert_eq!(["IMG_1", "IMG_2", "IMG_3", "IMG_4"].map(|name| tag(&bench, cx, name)), before);
    let problem = cx.read_entity(&bench.view, |view, _| view.notice("ai-sharp").unwrap().clone());
    assert_eq!(problem.kind, Kind::Error);
    assert_eq!(problem.command, Some("claude"));

    // "Thôi" giữa chừng: loạt đang hỏi vẫn được nhận, loạt sau không được gửi.
    ai_says(&bench, r#"{"fail": "slow", "say": ["sharp", "blurry"]}"#);
    bench.act_midway(cx, |window, cx| window.click("retry-sharp", cx));
    sent(&bench, cx, 2);
    bench.act_midway(cx, |window, cx| window.click("sharp-stop", cx));
    assert!(cx.read_entity(&bench.view, |view, _| view.is_asking_sharpness()));
    answered(&bench, cx);
    assert_eq!(asked(&bench), [2, 2]);
    assert_eq!(tag(&bench, cx, "IMG_2").as_deref(), Some("Kém nét"));
    assert!(bench.find(cx, "best-find").is_some(), "còn một loạt chưa hỏi");

    // Sang thư mục khác giữa chừng: không áp gì vào thư mục mới, không gửi tiếp.
    for name in ["IMG_1.JPG", "IMG_2.JPG"] {
        let path = bench.photos().join(name);
        std::fs::write(&path, [std::fs::read(&path).unwrap(), vec![0]].concat()).unwrap();
    }
    reload(&bench, cx);
    // Đã đồng ý rồi thì xem tiếp là hỏi luôn, không bấm thêm.
    bench.act_midway(cx, |window, cx| window.click("best-more", cx));
    sent(&bench, cx, 3);
    let other = bench.folder("chuyến khác");
    crate::test_support::write_photo(&other.join("IMG_1.JPG"), 7);
    bench.act(cx, |_, cx| {
        bench.view.update(cx, |view, cx| {
            view.settings.folder = Some(other.clone());
            view.load_folder(cx);
        })
    });
    bench.wait(cx, "thư mục mới", |view| view.is_ready());
    assert!(!cx.read_entity(&bench.view, |view, _| view.is_asking_sharpness()));
    std::thread::sleep(std::time::Duration::from_millis(2500));
    bench.frame(cx);
    assert!(tag(&bench, cx, "IMG_1").is_none() && bench.find(cx, "ai-reason").is_none());
    assert_eq!(asked(&bench), [2, 2, 2]);
}

/// Bấm một nút tìm rồi đợi đo xong và AI trả lời xong.
fn again(bench: &Bench, cx: &mut TestAppContext, button: &'static str) {
    bench.click(cx, button);
    bench.wait(cx, "tìm lại xong", |view| !view.is_finding() && !view.is_asking_sharpness());
}

#[gpui_kit::test]
fn finds_again_when_asked(cx: &mut TestAppContext) {
    let bench = open(series(), cx);
    let tags = |cx: &mut TestAppContext| ["IMG_2", "IMG_3", "IMG_4"].map(|name| tag(&bench, cx, name).unwrap());
    ai_says(&bench, SECOND);
    assert!(bench.find(cx, "best-again").is_none(), "chưa tìm thì chưa có gì để tìm lại");
    find_and_stay(&bench, cx);
    bench.click(cx, "sharp-agree");
    answered(&bench, cx);
    let before = tags(cx);

    // Thôi giữa chừng: nhãn cũ còn nguyên.
    bench.act_midway(cx, |window, cx| window.click("best-again", cx));
    assert!(cx.read_entity(&bench.view, |view, _| view.is_finding()));
    bench.act_midway(cx, |window, cx| window.click("best-stop", cx));
    assert_eq!(tags(cx), before);
    assert_eq!(asked(&bench), [3]);

    // AI lỗi: ý kiến cũ còn nguyên, và còn nút để hỏi nốt.
    ai_says(&bench, r#"{"fail": "login"}"#);
    again(&bench, cx, "best-again");
    assert_eq!(asked(&bench), [3, 3]);
    assert_eq!(tags(cx), before);
    assert!(bench.find(cx, "best-again").is_none() && bench.find(cx, "best-find").is_some());

    ai_says(&bench, r#"{"say": ["sharp", "sharp", "blurry"]}"#);
    again(&bench, cx, "best-find");
    assert_eq!(asked(&bench), [3, 3, 3]);
    let now = tags(cx);
    assert_eq!(now[2], "Kém nét", "theo câu trả lời mới: {now:?}");
    assert_ne!(now, before);
    assert!(bench.find(cx, "best-again").is_some() && bench.find(cx, "best-find").is_none());
}

/// Những thứ mới nằm đúng chỗ app đã dành cho loại việc đó.
#[gpui_kit::test]
fn new_controls_sit_where_the_app_puts_them(cx: &mut TestAppContext) {
    for (width, height) in [(1440., 900.), (960., 640.)] {
        let bench = open(series().window(width, height), cx);
        ai_says(&bench, SECOND);
        find_and_stay(&bench, cx);
        bench.act_midway(cx, |window, cx| window.click("sharp-agree", cx));
        // Việc chạy lâu là thông báo nổi có thanh tiến độ, như khi xuất ảnh.
        let running = cx.read_entity(&bench.view, |view, _| view.notice("ai-sharp").cloned()).expect("tiến độ hỏi AI");
        assert_eq!((running.kind, running.progress), (Kind::Running, Some(0.)));
        assert!(bench.find(cx, "sharp-stop").is_some());
        answered(&bench, cx);
        assert!(cx.read_entity(&bench.view, |view, _| view.notice("ai-sharp").is_none()));

        let edge = |cx: &mut TestAppContext, id: &'static str| bench.find(cx, id).expect(id).bounds();
        let strip = edge(cx, "folder").origin.x + gpui_kit::px(if width > 1200. { 232. } else { 132. } - 16.);
        // Tìm lại nằm cạnh tên thư mục, trong dải ảnh.
        let again = edge(cx, "best-again");
        assert!(again.right() <= strip && again.bottom() <= edge(cx, "show-worth").top(), "{again:?}");
        let reject = edge(cx, "reject-softer");
        assert!(reject.right() <= strip, "nút loại tràn khỏi dải: {reject:?}");
        // Lý do của AI nổi trên ảnh, không nằm trong bảng bên phải.
        see(&bench, cx, "photo-IMG_2");
        assert!(edge(cx, "ai-reason").right() < edge(cx, "export").left());
        // Đang chọn nhiều: Thùng rác nằm cùng hàng với số ảnh đã chọn.
        bench.click(cx, "picking");
        let (count, trash) = (edge(cx, "picked-count"), edge(cx, "pick-trash"));
        assert!(trash.top() <= count.bottom() && trash.bottom() >= count.top(), "{count:?} {trash:?}");
        assert!(trash.size.width < gpui_kit::px(48.));
    }
}
