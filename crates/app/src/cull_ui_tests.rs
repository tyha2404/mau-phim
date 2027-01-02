//! Spec 014: dọn ảnh đã loại, xem nhanh ảnh RAW, đánh dấu rồi sang ảnh kế.

use std::{fs, path::Path};

use gpui_kit::{AppContext as _, Bounds, Pixels, TestAppContext, px, size, test::TestWindowExt as _};
use mau_phim_core::{
    edits,
    marks::{self, Mark},
};

use crate::{
    marks_bar::Show,
    notices::Kind,
    test_support::{Bench, Setup},
};

fn photos(count: u8) -> Setup {
    (1..=count).fold(Setup::new(), |setup, n| setup.photo(&format!("IMG_{n}.JPG"), n))
}

fn open(setup: Setup, cx: &mut TestAppContext) -> Bench {
    let bench = setup.open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    bench
}

fn names(folder: &Path) -> Vec<String> {
    let files = fs::read_dir(folder).unwrap().map(|file| file.unwrap().file_name().into_string().unwrap());
    let mut names: Vec<_> = files.filter(|name| !name.starts_with('.')).collect();
    names.sort();
    names
}

fn mark(bench: &Bench, cx: &mut TestAppContext, file: &str) -> Option<Mark> {
    let path = bench.photos().join(file);
    cx.read_entity(&bench.view, |view, _| view.mark_of(&path))
}

fn reject(bench: &Bench, cx: &mut TestAppContext, files: &[&str]) {
    let paths: Vec<_> = files.iter().map(|file| bench.photos().join(file)).collect();
    bench.act(cx, |_, cx| bench.view.update(cx, |view, cx| view.mark_photos(&paths, Mark::Reject, cx)));
}

fn name(bench: &Bench, cx: &mut TestAppContext) -> Option<String> {
    cx.read_entity(&bench.view, |view, _| view.current_name())
}

fn text(bench: &Bench, cx: &mut TestAppContext, key: &str) -> String {
    cx.read_entity(&bench.view, |view, _| view.notice(key).unwrap().text.to_string())
}

#[gpui_kit::test]
fn rejected_photos_go_to_the_bin(cx: &mut TestAppContext) {
    // IMG_4 có cả hai kiểu file; chỉ bản JPEG bị loại.
    let bench = open(photos(5).file("IMG_4.CR2", "không phải ảnh"), cx);
    let everything = names(&bench.photos());
    bench.click(cx, "show-rejected");
    assert!(bench.find(cx, "bin-rejected").is_none(), "chưa loại ảnh nào thì không có gì để dọn");
    bench.click(cx, "show-all");

    bench.press(cx, "right");
    bench.wait(cx, "IMG_2", |view| view.is_ready());
    bench.press(cx, "2");
    bench.press(cx, "x");
    reject(&bench, cx, &["IMG_4.JPG"]);
    assert!(bench.find(cx, "bin-rejected").is_none(), "chỉ dọn khi đang nhìn thấy những ảnh sẽ dọn");
    bench.click(cx, "show-rejected");
    let label = bench.find(cx, "bin-rejected").expect("nút dọn").label().unwrap().to_owned();
    assert_eq!(label, "Bỏ 2 ảnh vào Thùng rác");

    // Esc và Huỷ không đụng tới gì; phím của cửa sổ không chạy sau lưng hộp thoại.
    bench.click(cx, "bin-rejected");
    assert!(bench.find(cx, "bin-dialog").is_some());
    bench.press(cx, "p");
    bench.press(cx, "escape");
    assert!(bench.find(cx, "bin-dialog").is_none());
    bench.click(cx, "bin-rejected");
    bench.click(cx, "bin-cancel");
    assert_eq!(names(&bench.photos()), everything);
    assert_eq!(mark(&bench, cx, "IMG_2.JPG"), Some(Mark::Reject));

    bench.click(cx, "bin-rejected");
    bench.click(cx, "bin-confirm");
    bench.wait(cx, "dọn xong", |view| view.notice("bin").is_some_and(|n| n.kind == Kind::Done));
    assert_eq!(names(&bench.photos()), ["IMG_1.JPG", "IMG_3.JPG", "IMG_4.CR2", "IMG_5.JPG"]);
    assert_eq!(names(&bench.bin()), ["IMG_2.JPG", "IMG_4.JPG"]);
    assert_eq!(text(&bench, cx, "bin"), "Đã bỏ 2 ảnh vào Thùng rác.");
    // Về lại mọi ảnh, ở ảnh gần nhất còn lại, và phím chạy tiếp.
    bench.wait(cx, "ảnh kế", |view| view.is_ready());
    assert_eq!(name(&bench, cx).as_deref(), Some("IMG_3"));
    assert!(cx.read_entity(&bench.view, |view, _| view.show == Show::All));
    assert!(bench.find(cx, "photo-IMG_2").is_none() && bench.find(cx, "photo-IMG_5").is_some());
    bench.press(cx, "left");
    bench.wait(cx, "IMG_1", |view| view.is_ready());
    assert_eq!(name(&bench, cx).as_deref(), Some("IMG_1"));

    // Lấy ảnh về: bản chỉnh còn, dấu loại thì không.
    bench.wait(cx, "ghi dấu", |view| view.marks_are_saved());
    assert!(marks::load(&bench.photos()).unwrap().is_empty());
    let back = bench.photos().join("IMG_2.JPG");
    fs::rename(bench.bin().join("IMG_2.JPG"), &back).unwrap();
    bench.act(cx, |_, cx| bench.view.update(cx, |view, cx| view.load_folder(cx)));
    bench.wait(cx, "đọc lại", |view| view.is_ready());
    assert_eq!(mark(&bench, cx, "IMG_2.JPG"), None);
    assert_eq!(edits::load(&back).unwrap().unwrap().params.film, "velvia");

    // Dọn hết cả thư mục.
    let all = names(&bench.photos());
    reject(&bench, cx, &all.iter().map(String::as_str).collect::<Vec<_>>());
    bench.click(cx, "show-rejected");
    bench.click(cx, "bin-rejected");
    bench.click(cx, "bin-confirm");
    bench.wait(cx, "thư mục trống", |view| view.problem().is_some_and(|title| title == "Chưa có ảnh nào"));
    assert!(names(&bench.photos()).is_empty());
    assert_eq!(name(&bench, cx), None);
}

#[gpui_kit::test]
fn says_which_photos_stayed(cx: &mut TestAppContext) {
    let bench = open(photos(5), cx);
    let path = |file: &str| bench.photos().join(file);
    let lock = |flag: &str| {
        let done = std::process::Command::new("chflags").arg(flag).arg(path("IMG_2.JPG")).status();
        assert!(done.unwrap().success());
    };
    reject(&bench, cx, &["IMG_2.JPG", "IMG_3.JPG", "IMG_4.JPG"]);
    bench.click(cx, "show-rejected");

    // Đang xuất ảnh thì chưa dọn, đang dọn thì chưa xuất và chưa áp kiểu.
    let out = bench.folder("xuất");
    let start = |cx: &mut TestAppContext| {
        let (paths, out) = (vec![path("IMG_1.JPG")], out.clone());
        bench.act(cx, |_, cx| bench.view.update(cx, |view, cx| view.export_to(paths, out, cx)));
    };
    bench.act(cx, |window, cx| {
        bench.view.update(cx, |view, cx| {
            view.export_to(vec![path("IMG_1.JPG")], out.clone(), cx);
            view.ask_bin(window, cx);
        })
    });
    assert!(bench.find(cx, "bin-dialog").is_none());
    bench.wait(cx, "xuất xong", |view| !view.is_exporting());
    bench.act(cx, |_, cx| bench.view.update(cx, |view, _| view.binning = true));
    start(cx);
    assert!(!cx.read_entity(&bench.view, |view, _| view.is_exporting()), "đang dọn thì chưa xuất");
    let other = vec![path("IMG_5.JPG")];
    let applying = bench.act(cx, |_, cx| {
        bench.view.update(cx, |view, cx| {
            view.apply(other, Default::default(), cx);
            view.applying
        })
    });
    assert!(!applying, "đang dọn thì chưa áp kiểu");
    bench.click(cx, "bin-rejected");
    assert!(bench.find(cx, "bin-dialog").is_none(), "đang dọn thì không dọn lần nữa");
    bench.act(cx, |_, cx| bench.view.update(cx, |view, _| view.binning = false));

    // Một ảnh bị khoá, một ảnh đã bị xoá ở ngoài app trong lúc hộp thoại đang mở.
    lock("uchg");
    bench.click(cx, "bin-rejected");
    fs::remove_file(path("IMG_3.JPG")).unwrap();
    bench.click(cx, "bin-confirm");
    bench.wait(cx, "báo ảnh ở lại", |view| view.notice("bin").is_some_and(|n| n.kind == Kind::Error));
    lock("nouchg");
    let said = text(&bench, cx, "bin");
    assert!(said.contains("Đã bỏ 1 ảnh"), "ảnh đã mất từ trước không được tính: {said}");
    assert!(said.contains("IMG_2") && said.contains("khoá") && !said.contains("IMG_3"), "{said}");
    assert_eq!(names(&bench.photos()), ["IMG_1.JPG", "IMG_2.JPG", "IMG_5.JPG"]);
    assert_eq!(names(&bench.bin()), ["IMG_4.JPG"]);
    assert_eq!(mark(&bench, cx, "IMG_2.JPG"), Some(Mark::Reject));
    let shown = cx.read_entity(&bench.view, |view, _| view.photos.as_ref().unwrap().len());
    assert_eq!(shown, 1, "vẫn đang xem ảnh đã loại, chỉ còn ảnh ở lại");

    // Ổ không có Thùng rác: không xoá hẳn, và nói vậy.
    fs::remove_dir_all(bench.bin()).unwrap();
    bench.click(cx, "bin-rejected");
    bench.click(cx, "bin-confirm");
    bench.wait(cx, "báo không có Thùng rác", |view| {
        view.notice("bin").is_some_and(|n| n.text.to_string().contains("không có Thùng rác"))
    });
    assert!(path("IMG_2.JPG").exists());
}

#[gpui_kit::test]
fn raw_photos_show_at_once(cx: &mut TestAppContext) {
    let setup = Setup::new().photo("IMG_1.JPG", 1).raw("IMG_2.CR2").raw("IMG_3.CR2").file("IMG_4.CR2", "hỏng");
    let bench = open(setup.photo("IMG_5.JPG", 5), cx);
    let place = |cx: &mut TestAppContext| cx.read_entity(&bench.view, |view, _| view.shown()).unwrap().image;

    // Bản xem nhanh tới trước: đánh dấu được ngay, còn chỉnh thì chưa.
    let press = |cx: &mut TestAppContext, key: &str| bench.act_midway(cx, |window, cx| window.press(key, cx));
    press(cx, "right");
    bench.step_until(cx, "bản xem nhanh", |view| view.has_glimpse());
    assert!(!cx.read_entity(&bench.view, |view, _| view.is_ready()));
    assert!(bench.find(cx, "glimpse").is_some());
    let early = place(cx);
    press(cx, "x");
    assert_eq!(mark(&bench, cx, "IMG_2.CR2"), Some(Mark::Reject));
    press(cx, "]");
    press(cx, "z");
    bench.act_midway(cx, |window, cx| window.click("film-velvia", cx));
    assert!(cx.read_entity(&bench.view, |view, _| view.has_glimpse()));
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.params()), Default::default());

    // Bản chính xác thay vào đúng chỗ đó.
    bench.wait(cx, "bản chính xác", |view| view.is_ready());
    assert!(bench.find(cx, "glimpse").is_none() && bench.find(cx, "picture").is_some());
    assert!(!cx.read_entity(&bench.view, |view, _| view.has_glimpse()));
    assert_eq!(place(cx), early, "ảnh không được nhảy chỗ");

    // Lướt đi khi bản xem nhanh vừa hiện, rồi lướt tiếp trước khi ảnh sau kịp đọc:
    // chỉ ảnh dừng lại được hiện, và ảnh lướt qua xong muộn không chen vào.
    press(cx, "right");
    bench.step_until(cx, "bản xem nhanh của IMG_3", |view| view.has_glimpse());
    press(cx, "right");
    assert!(!cx.read_entity(&bench.view, |view, _| view.has_glimpse() || view.is_ready()));
    press(cx, "right");
    assert_eq!(name(&bench, cx).as_deref(), Some("IMG_5"));
    bench.step_until(cx, "ảnh cuối", |view| view.has_glimpse() || view.is_ready());
    let last = cx.read_entity(&bench.view, |view, _| view.picture_id());
    assert!(last.is_some(), "JPEG không có bản xem nhanh");
    bench.frame(cx);
    assert!(!cx.read_entity(&bench.view, |view, _| view.has_glimpse()));
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.picture_id()), last);

    // Không có bản xem nhanh thì vẫn đi tiếp tới kết quả đọc cả ảnh.
    bench.press(cx, "left");
    bench.wait(cx, "báo ảnh hỏng", |view| view.problem().is_some());
    assert!(!cx.read_entity(&bench.view, |view, _| view.has_glimpse()));
}

#[gpui_kit::test]
fn marks_and_moves_on(cx: &mut TestAppContext) {
    let bench = open(photos(6), cx);
    let marks = |cx: &mut TestAppContext| {
        let files = ["IMG_1.JPG", "IMG_2.JPG", "IMG_3.JPG", "IMG_4.JPG", "IMG_5.JPG", "IMG_6.JPG"];
        files.map(|file| mark(&bench, cx, file))
    };
    let (keep, reject) = (Some(Mark::Keep), Some(Mark::Reject));
    let at = |cx: &mut TestAppContext, wanted: &str| {
        bench.wait(cx, wanted, |view| view.is_ready());
        assert_eq!(name(&bench, cx).as_deref(), Some(wanted));
    };
    bench.press(cx, "shift-p");
    at(cx, "IMG_2");
    bench.press(cx, "shift-x");
    at(cx, "IMG_3");
    assert_eq!(marks(cx), [keep, reject, None, None, None, None]);
    // Ảnh đã có dấu đó thì giữ nguyên, không bật tắt như P.
    bench.press(cx, "left");
    at(cx, "IMG_2");
    bench.press(cx, "shift-x");
    at(cx, "IMG_3");
    assert_eq!(marks(cx), [keep, reject, None, None, None, None]);

    // Giữ phím: ảnh chưa kịp hiện thì không bị loại.
    bench.act(cx, |_, cx| {
        bench.view.update(cx, |view, cx| (0..3).for_each(|_| view.mark_and_go(Mark::Reject, cx)));
    });
    at(cx, "IMG_4");
    assert_eq!(marks(cx), [keep, reject, reject, None, None, None]);

    // Đang chọn nhiều ảnh hoặc đang so: chỉ đánh dấu.
    bench.press(cx, "space");
    bench.press(cx, "shift-p");
    at(cx, "IMG_4");
    bench.press(cx, "escape");
    bench.press(cx, "d");
    bench.wait(cx, "hai ảnh", |view| view.versus_names().is_some());
    bench.press(cx, "shift-p");
    let pair = cx.read_entity(&bench.view, |view, _| view.versus_names());
    assert_eq!(pair, Some(("IMG_4".into(), "IMG_5".into())));
    bench.press(cx, "escape");
    assert_eq!(marks(cx), [keep, reject, reject, keep, keep, None]);

    // Ảnh cuối: đánh dấu rồi ở lại.
    bench.press(cx, "right");
    at(cx, "IMG_5");
    bench.press(cx, "right");
    at(cx, "IMG_6");
    bench.press(cx, "shift-p");
    at(cx, "IMG_6");

    // Đang lọc: ảnh vừa đổi dấu rời dải, và không ảnh nào bị bỏ qua.
    bench.click(cx, "show-kept");
    bench.press(cx, "up");
    bench.press(cx, "left");
    at(cx, "IMG_1");
    bench.press(cx, "shift-x");
    at(cx, "IMG_4");
    bench.press(cx, "shift-p");
    at(cx, "IMG_5");
    assert_eq!(marks(cx), [reject, reject, reject, keep, keep, keep]);
}

#[gpui_kit::test]
fn binning_fits_the_smallest_window(cx: &mut TestAppContext) {
    let bench = open(photos(3).window(960., 640.), cx);
    reject(&bench, cx, &["IMG_1.JPG", "IMG_2.JPG"]);
    bench.click(cx, "show-rejected");
    let window = Bounds { origin: Default::default(), size: size(px(960.), px(640.)) };
    let inside = |cx: &mut TestAppContext, id: &'static str, frame: Bounds<Pixels>| {
        let bounds = bench.find(cx, id).unwrap_or_else(|| panic!("thiếu {id}")).bounds();
        assert!(frame.contains(&bounds.origin) && frame.contains(&bounds.bottom_right()), "{id}: {bounds:?}");
        bounds
    };
    // Nút nằm gọn trong dải hẹp, không đè lên ảnh đầu tiên.
    let strip = Bounds { size: size(px(132.), px(640.)), ..window };
    let button = inside(cx, "bin-rejected", strip);
    assert!(button.bottom() <= bench.find(cx, "photo-IMG_1").unwrap().bounds().top());
    bench.click(cx, "bin-rejected");
    let dialog = inside(cx, "bin-dialog", window);
    let cancel = inside(cx, "bin-cancel", dialog);
    let confirm = inside(cx, "bin-confirm", dialog);
    assert!(cancel.right() <= confirm.left(), "nút chính ở bên phải");
}

#[gpui_kit::test]
fn binning_survives_a_folder_change(cx: &mut TestAppContext) {
    let bench = open(photos(3), cx);
    let old = bench.photos();
    let new = bench.folder("chuyến khác");
    crate::test_support::write_photo(&new.join("IMG_2.JPG"), 7);
    marks::save(&new, &marks::Marks::from([("IMG_2.JPG".into(), Mark::Reject)])).unwrap();
    let go = |cx: &mut gpui_kit::App, to: &Path| {
        bench.view.update(cx, |view, cx| {
            view.settings.folder = Some(to.to_owned());
            view.load_folder(cx);
        });
    };
    reject(&bench, cx, &["IMG_2.JPG"]);
    bench.wait(cx, "ghi dấu", |view| view.marks_are_saved());
    bench.click(cx, "show-rejected");
    bench.click(cx, "bin-rejected");
    // Sang thư mục khác trước khi việc dọn kịp chạy. Ở đó cũng có một IMG_2 đã loại.
    bench.act_midway(cx, |window, cx| {
        window.click("bin-confirm", cx);
        go(cx, &new);
    });
    assert!(cx.read_entity(&bench.view, |view, _| view.binning));
    bench.wait(cx, "dọn xong", |view| !view.binning && view.is_ready());
    assert_eq!((names(&old), names(&new)), (vec!["IMG_1.JPG".into(), "IMG_3.JPG".into()], vec!["IMG_2.JPG".into()]));
    assert!(marks::load(&old).unwrap().is_empty());
    assert_eq!(marks::load(&new).unwrap().len(), 1);
    let path = new.join("IMG_2.JPG");
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.mark_of(&path)), Some(Mark::Reject));

    // Đi rồi về đúng thư mục cũ: dải ảnh không còn ảnh đã dọn.
    bench.act(cx, |_, cx| go(cx, &old));
    bench.wait(cx, "thư mục cũ", |view| view.is_ready());
    reject(&bench, cx, &["IMG_3.JPG"]);
    bench.wait(cx, "ghi dấu", |view| view.marks_are_saved());
    bench.click(cx, "show-rejected");
    bench.click(cx, "bin-rejected");
    bench.act_midway(cx, |window, cx| {
        window.click("bin-confirm", cx);
        go(cx, &new);
        go(cx, &old);
    });
    bench.wait(cx, "dọn xong", |view| !view.binning && view.is_ready());
    let left = cx.read_entity(&bench.view, |view, _| view.photos.as_ref().unwrap().len());
    assert_eq!((left, marks::load(&old).unwrap().len()), (1, 0));

    // Mọi ảnh cần dọn đã bị xoá ở ngoài app: nói đúng như vậy, không nhận là đã dọn.
    reject(&bench, cx, &["IMG_1.JPG"]);
    let gone = old.join("IMG_1.JPG");
    fs::remove_file(&gone).unwrap();
    bench.act(cx, |_, cx| bench.view.update(cx, |view, cx| view.bin_rejected(cx)));
    bench.wait(cx, "báo ảnh đã mất", |view| view.notice("bin").is_some_and(|n| n.kind == Kind::Done));
    assert_eq!(text(&bench, cx, "bin"), "Các ảnh này không còn trong thư mục.");
}

/// Chọn `count` ảnh đầu bằng phím cách, như người dùng.
fn pick_first(bench: &Bench, cx: &mut TestAppContext, count: u8) {
    for n in 1..=count {
        if n > 1 {
            bench.press(cx, "right");
            bench.wait(cx, "ảnh kế", |view| view.is_ready());
        }
        bench.press(cx, "space");
    }
}

fn marks_of(bench: &Bench, cx: &mut TestAppContext, count: u8) -> Vec<Option<Mark>> {
    (1..=count).map(|n| mark(bench, cx, &format!("IMG_{n}.JPG"))).collect()
}

#[gpui_kit::test]
fn marks_the_picked_photos(cx: &mut TestAppContext) {
    let (keep, rejected) = (Some(Mark::Keep), Some(Mark::Reject));
    let bench = open(photos(5), cx);
    assert!(bench.find(cx, "pick-reject").is_none(), "chưa chọn gì thì không có nút nhóm");
    // IMG_1 đã được giữ từ trước: nút nhóm không bật tắt như phím P.
    bench.press(cx, "p");
    pick_first(&bench, cx, 3);
    for id in ["pick-keep", "pick-reject", "pick-clear"] {
        assert!(bench.find(cx, id).is_some(), "thiếu {id}");
    }
    bench.click(cx, "pick-keep");
    assert_eq!(marks_of(&bench, cx, 5), [keep, keep, keep, None, None]);
    // Bấm chuột xong thì phím lại là của ảnh: Space bỏ chọn ảnh đang mở, không bấm lại nút.
    let picked = |cx: &mut TestAppContext| cx.read_entity(&bench.view, |view, _| view.picked_count());
    bench.press(cx, "space");
    assert_eq!(picked(cx), Some(2));
    bench.press(cx, "space");
    bench.click(cx, "pick-reject");
    assert_eq!(marks_of(&bench, cx, 5), [rejected, rejected, rejected, None, None]);
    bench.click(cx, "pick-reject");
    assert_eq!(marks_of(&bench, cx, 5), [rejected, rejected, rejected, None, None]);
    bench.wait(cx, "ghi dấu", |view| view.marks_are_saved());
    assert_eq!(marks::load(&bench.photos()).unwrap().len(), 3);
}

#[gpui_kit::test]
fn a_group_mark_can_be_undone(cx: &mut TestAppContext) {
    let (keep, rejected) = (Some(Mark::Keep), Some(Mark::Reject));
    let bench = open(photos(5), cx);
    bench.press(cx, "p");
    reject(&bench, cx, &["IMG_2.JPG"]);
    let before = vec![keep, rejected, None, None];
    pick_first(&bench, cx, 3);

    for (button, made, said) in [
        ("pick-keep", [keep, keep, keep, None], "Đã giữ 3 ảnh."),
        ("pick-reject", [rejected, rejected, rejected, None], "Đã loại 3 ảnh."),
        ("pick-clear", [None, None, None, None], "Đã bỏ dấu 3 ảnh."),
    ] {
        bench.click(cx, button);
        assert_eq!(marks_of(&bench, cx, 4), made);
        assert_eq!(text(&bench, cx, "group-marks"), said);
        bench.click(cx, "undo-marks");
        assert_eq!(marks_of(&bench, cx, 4), before, "sau {button}");
        assert!(bench.find(cx, "undo-marks").is_none(), "đã hoàn tác thì thôi mời nữa");
    }

    // Đang lọc: ảnh rời bộ lọc thì không còn được chọn, và hoàn tác vẫn trả đủ dấu.
    bench.press(cx, "escape");
    bench.click(cx, "show-rejected");
    bench.wait(cx, "IMG_2", |view| view.is_ready());
    bench.press(cx, "cmd-a");
    bench.click(cx, "pick-keep");
    assert!(cx.read_entity(&bench.view, |view, _| view.picked.is_none()));
    assert!(bench.find(cx, "pick-keep").is_none());
    bench.click(cx, "undo-marks");
    assert_eq!(marks_of(&bench, cx, 4), before);

    // Sang thư mục khác thì không còn gì để hoàn tác.
    bench.press(cx, "cmd-a");
    bench.click(cx, "pick-clear");
    let other = bench.folder("chuyến khác");
    crate::test_support::write_photo(&other.join("IMG_2.JPG"), 7);
    bench.act(cx, |_, cx| {
        bench.view.update(cx, |view, cx| {
            view.settings.folder = Some(other.clone());
            view.load_folder(cx);
        })
    });
    bench.wait(cx, "thư mục mới", |view| view.is_ready());
    assert!(bench.find(cx, "undo-marks").is_none());
}

#[gpui_kit::test]
fn trashes_the_picked_photos(cx: &mut TestAppContext) {
    let bench = open(photos(5), cx);
    let everything = names(&bench.photos());
    assert!(bench.find(cx, "pick-trash").is_none(), "chưa chọn gì thì không có nút nhóm");
    pick_first(&bench, cx, 2);
    let label = bench.find(cx, "pick-trash").expect("nút Thùng rác").label().unwrap().to_owned();
    assert_eq!(label, "Bỏ 2 ảnh vào Thùng rác");

    // Nút và phím Delete đều hỏi trước; Esc và Huỷ không đụng gì, và ảnh vẫn được chọn.
    let asked = |cx: &mut TestAppContext| bench.find(cx, "bin-dialog").map(|it| it.label().unwrap().to_owned());
    for (key, away) in [(None, "escape"), (Some("backspace"), "bin-cancel"), (Some("delete"), "escape")] {
        match key {
            None => bench.click(cx, "pick-trash"),
            Some(key) => bench.press(cx, key),
        }
        assert_eq!(asked(cx).as_deref(), Some("Bỏ 2 ảnh vào Thùng rác?"));
        if away == "escape" {
            bench.press(cx, away);
        } else {
            bench.click(cx, away);
        }
        assert!(asked(cx).is_none());
        assert_eq!(names(&bench.photos()), everything);
        assert_eq!(cx.read_entity(&bench.view, |view, _| view.picked_paths().len()), 2);
    }

    bench.press(cx, "backspace");
    bench.click(cx, "bin-confirm");
    bench.wait(cx, "dọn xong", |view| view.notice("bin").is_some_and(|n| n.kind == Kind::Done));
    assert_eq!(names(&bench.photos()), ["IMG_3.JPG", "IMG_4.JPG", "IMG_5.JPG"]);
    assert_eq!(names(&bench.bin()), ["IMG_1.JPG", "IMG_2.JPG"]);
    assert_eq!(text(&bench, cx, "bin"), "Đã bỏ 2 ảnh vào Thùng rác.");
    assert!(bench.find(cx, "photo-IMG_1").is_none() && bench.find(cx, "photo-IMG_3").is_some());
    assert!(bench.find(cx, "pick-trash").is_none());
}

#[gpui_kit::test]
fn delete_asks_for_the_open_photo_and_stays_out_of_the_way(cx: &mut TestAppContext) {
    let bench = open(photos(4), cx);
    let asked = |cx: &mut TestAppContext| bench.find(cx, "bin-dialog").map(|it| it.label().unwrap().to_owned());

    // Đang gõ chữ, đang cắt, đang so và đang có hộp thoại: phím Delete không dọn ảnh.
    bench.click(cx, "wish");
    bench.press(cx, "backspace");
    assert!(asked(cx).is_none(), "đang gõ");
    bench.click(cx, "picture");
    bench.press(cx, "c");
    bench.press(cx, "backspace");
    assert!(asked(cx).is_none(), "đang cắt");
    bench.press(cx, "escape");
    bench.press(cx, "d");
    bench.wait(cx, "hai ảnh", |view| view.versus_names().is_some());
    bench.press(cx, "backspace");
    assert!(asked(cx).is_none(), "đang so");
    bench.press(cx, "escape");
    bench.press(cx, "cmd-/");
    bench.press(cx, "backspace");
    assert!(asked(cx).is_none(), "đang có hộp thoại");
    bench.press(cx, "escape");

    // Không chọn gì: hỏi cho riêng ảnh đang mở. Ảnh đang giữ thì nói rõ.
    bench.wait(cx, "ảnh đầu", |view| view.is_ready());
    bench.press(cx, "backspace");
    assert_eq!(asked(cx).as_deref(), Some("Bỏ 1 ảnh vào Thùng rác?"));
    assert!(bench.find(cx, "bin-kept").is_none());
    bench.press(cx, "escape");
    bench.press(cx, "p");
    bench.press(cx, "backspace");
    let kept = bench.find(cx, "bin-kept").expect("nói số ảnh đang giữ").label().unwrap().to_owned();
    assert_eq!(kept, "Trong đó có 1 ảnh đang được giữ.");
    bench.click(cx, "bin-confirm");
    bench.wait(cx, "dọn xong", |view| view.notice("bin").is_some_and(|n| n.kind == Kind::Done));
    assert_eq!(names(&bench.bin()), ["IMG_1.JPG"]);
    bench.wait(cx, "ảnh kế", |view| view.is_ready());
    assert_eq!(name(&bench, cx).as_deref(), Some("IMG_2"));
}

#[gpui_kit::test]
fn delete_in_an_empty_folder_asks_nothing(cx: &mut TestAppContext) {
    let bench = Setup::new().open(cx);
    bench.wait(cx, "thư mục trống", |view| view.photos.as_ref().is_some_and(Vec::is_empty));
    bench.press(cx, "backspace");
    assert!(bench.find(cx, "bin-dialog").is_none());
}

#[gpui_kit::test]
fn what_cannot_be_trashed_stays(cx: &mut TestAppContext) {
    let bench = open(photos(4), cx);
    pick_first(&bench, cx, 2);

    // Đang dọn hay đang áp kiểu thì các nút của nhóm bị khoá, và Delete không hỏi.
    for busy in [true, false] {
        bench.act(cx, |_, cx| {
            bench.view.update(cx, |view, cx| {
                (view.binning, view.applying) = (busy, !busy);
                cx.notify();
            })
        });
        for id in ["pick-keep", "pick-reject", "pick-trash"] {
            bench.click(cx, id);
            assert_eq!(marks_of(&bench, cx, 2), [None, None], "{id} phải bị khoá");
        }
        bench.press(cx, "backspace");
        assert!(bench.find(cx, "bin-dialog").is_none());
        bench.act(cx, |_, cx| bench.view.update(cx, |view, _| (view.binning, view.applying) = (false, false)));
    }

    // Ổ không có Thùng rác: không xoá hẳn, ảnh ở nguyên và vẫn được chọn.
    fs::remove_dir_all(bench.bin()).unwrap();
    bench.press(cx, "backspace");
    bench.click(cx, "bin-confirm");
    bench.wait(cx, "báo lỗi", |view| view.notice("bin").is_some_and(|n| n.kind == Kind::Error));
    assert!(text(&bench, cx, "bin").contains("không có Thùng rác"));
    assert_eq!(names(&bench.photos()).len(), 4);
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.picked_paths().len()), 2);

    // Bấm xác nhận hai lần chỉ dọn một lần, và không báo lỗi vì lần thứ hai.
    fs::create_dir(bench.bin()).unwrap();
    bench.press(cx, "backspace");
    bench.act_midway(cx, |window, cx| {
        window.click("bin-confirm", cx);
        window.render_frame(cx);
        assert!(window.try_find("bin-confirm").is_none());
    });
    bench.wait(cx, "dọn xong", |view| !view.binning && view.is_ready());
    assert_eq!(names(&bench.bin()), ["IMG_1.JPG", "IMG_2.JPG"]);
}

#[gpui_kit::test]
fn binning_drops_the_undo_for_photos_that_left(cx: &mut TestAppContext) {
    let bench = open(photos(3), cx);
    let folder = bench.photos();
    let group = |cx: &mut TestAppContext, file: &str, mark: Mark| {
        let paths = vec![folder.join(file)];
        bench.act(cx, |_, cx| bench.view.update(cx, |view, cx| view.mark_group(paths, Some(mark), cx)));
    };
    let bin = |cx: &mut TestAppContext| {
        bench.click(cx, "show-rejected");
        bench.click(cx, "bin-rejected");
        bench.click(cx, "bin-confirm");
        bench.wait(cx, "dọn xong", |view| view.notice("bin").is_some_and(|n| n.kind == Kind::Done));
        // Dọn hết ảnh bị loại thì có thể không còn bộ lọc nào để bấm.
        if bench.find(cx, "show-all").is_some() {
            bench.click(cx, "show-all");
        }
    };
    // Ảnh của lời "Hoàn tác" còn ở lại thì lời đó vẫn dùng được.
    reject(&bench, cx, &["IMG_2.JPG"]);
    group(cx, "IMG_1.JPG", Mark::Keep);
    bin(cx);
    assert!(bench.find(cx, "undo-marks").is_some());
    // Đã vào Thùng rác hết thì không còn gì để hoàn tác.
    group(cx, "IMG_3.JPG", Mark::Reject);
    bin(cx);
    assert!(bench.find(cx, "undo-marks").is_none());
    assert!(bench.find(cx, "notice-group-marks").is_none());
}
