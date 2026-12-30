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

fn find(bench: &Bench, cx: &mut TestAppContext) -> String {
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
