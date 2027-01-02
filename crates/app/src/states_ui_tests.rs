//! US1/EC8: lúc trống, lúc lỗi, và cửa sổ nhỏ nhất.

use std::{fs, os::unix::fs::PermissionsExt as _};

use gpui_kit::{AppContext as _, TestAppContext};

use crate::{
    notices::Kind,
    settings::Settings,
    test_support::{Setup, write_photo},
};

#[gpui_kit::test]
fn every_problem_has_a_way_out(cx: &mut TestAppContext) {
    // Lần đầu mở, chưa có thư mục nào: chỉ cần bấm chọn.
    let bench = Setup::new().open_with(cx, Settings::default());
    let empty = bench.folder("trống");
    bench.click(cx, "choose-folder");
    let chosen = empty.clone();
    cx.simulate_path_prompt_response(move |options| {
        assert!(options.directories && !options.files);
        Some(vec![chosen])
    });
    bench.wait(cx, "thư mục trống", |view| view.problem() == Some("Chưa có ảnh nào".into()));

    // Chép ảnh vào rồi tìm lại. Ảnh hỏng báo lỗi, không chặn ảnh khác.
    fs::write(empty.join("A_hỏng.jpg"), "không phải ảnh").unwrap();
    write_photo(&empty.join("IMG_4.jpg"), 4);
    bench.click(cx, "search-again");
    bench.wait(cx, "ảnh hỏng", |view| view.problem() == Some("A_hỏng".into()));
    assert_eq!(bench.find(cx, "export").unwrap().disabled(), Some(true));
    bench.press(cx, "right");
    bench.wait(cx, "ảnh còn lại", |view| view.is_ready());

    // Thử lại giữ nguyên ảnh đang mở.
    bench.press(cx, "left");
    bench.wait(cx, "ảnh hỏng", |view| view.problem().is_some());
    fs::remove_file(empty.join("A_hỏng.jpg")).unwrap();
    write_photo(&empty.join("A_hỏng.jpg"), 5);
    bench.click(cx, "retry-photo");
    bench.wait(cx, "ảnh đã sửa", |view| view.is_ready());
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.current_name()), Some("A_hỏng".into()));

    // Nơi lưu bị khoá ghi: có lỗi, và ảnh vẫn mở.
    let locked = bench.folder("khoá");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o555)).unwrap();
    bench.click(cx, "export");
    let out = locked.clone();
    cx.simulate_path_prompt_response(move |_| Some(vec![out]));
    bench.wait(cx, "lỗi xuất", |view| view.notice("export").is_some_and(|n| n.kind == Kind::Error));
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(bench.find(cx, "picture").is_some());

    // Thư mục biến mất rồi có lại, như rút và cắm thẻ nhớ.
    let gone = bench.photos();
    fs::remove_dir(&gone).unwrap();
    bench.click(cx, "folder");
    let chosen = gone.clone();
    cx.simulate_path_prompt_response(move |_| Some(vec![chosen]));
    bench.wait(cx, "thư mục mất", |view| view.problem() == Some("Không mở được thư mục".into()));
    fs::create_dir(&gone).unwrap();
    write_photo(&gone.join("IMG_3.jpg"), 3);
    bench.click(cx, "retry");
    bench.wait(cx, "thư mục có lại", |view| view.is_ready());
    assert!(bench.find(cx, "photo-IMG_3").is_some());
}

#[gpui_kit::test]
fn smallest_window_works(cx: &mut TestAppContext) {
    let long = "Một cái tên file rất dài không có chỗ xuống dòng_IMG_0005_bản_cuối";
    let mut setup = Setup::new().window(960., 640.).photo(&format!("{long}.jpg"), 1);
    for n in 0..20 {
        setup = setup.photo(&format!("Z_{n:02}.jpg"), n);
    }
    let bench = setup.open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    assert!(f32::from(bench.find(cx, "picture").unwrap().bounds().size.width) > 400.);
    let ids = ["export", "compare", "film-none", "film-provia"];
    for id in ids {
        let found = bench.find(cx, id).unwrap();
        let (corner, size) = (found.bounds().bottom_right(), found.bounds().size);
        assert!(found.visible() && f32::from(size.height) > 20., "{id} không thấy được");
        assert!(f32::from(corner.x) <= 960. && f32::from(corner.y) <= 640., "{id} nằm ngoài cửa sổ");
    }
    // Đi bằng bàn phím thì dải ảnh cuộn theo ảnh đang mở.
    for _ in 0..15 {
        bench.press(cx, "down");
    }
    bench.wait(cx, "ảnh ở xa", |view| view.is_ready());
    let open = bench.find(cx, "photo-Z_14").expect("ảnh đang mở phải nằm trong dải ảnh");
    assert_eq!((open.selected(), open.visible()), (Some(true), true));
    let bounds = open.bounds();
    assert!(f32::from(bounds.top()) >= 0. && f32::from(bounds.bottom()) <= 640.);
    bench.press(cx, "up");
    bench.wait(cx, "ảnh hàng trên", |view| view.is_ready());
    assert_eq!(bench.find(cx, "photo-Z_13").unwrap().selected(), Some(true));
}

#[gpui_kit::test]
fn names_are_not_covered(cx: &mut TestAppContext) {
    for (width, height) in [(960., 640.), (1440., 900.)] {
        let mut setup = Setup::new().window(width, height);
        for n in 1..=6 {
            setup = setup.photo(&format!("IMG_{n}.jpg"), n);
        }
        let bench = setup.open(cx);
        bench.wait(cx, "đủ ảnh mẫu", |view| view.samples.len() == 10);
        let mut bounds = |id: String| bench.find(cx, id.clone()).unwrap_or_else(|| panic!("thiếu {id}")).bounds();
        // Ảnh ở hàng dưới bắt đầu sau tên của hàng trên.
        let below = if width >= 1280. { 3 } else { 2 };
        let (name, next) = (bounds("name-IMG_1".into()), bounds(format!("photo-IMG_{below}")));
        assert!(name.bottom() <= next.top(), "tên {name:?} bị ảnh {next:?} che");
        for film in ["none", "velvia", "acros"] {
            let label = bounds(format!("label-{film}"));
            for part in ["sample", "picture"] {
                let above = bounds(format!("{part}-{film}"));
                assert!(above.bottom() <= label.top(), "{width}: {part}-{film} {above:?} đè lên {label:?}");
            }
        }
    }
}

#[gpui_kit::test]
fn shortcuts_open_before_any_folder(cx: &mut TestAppContext) {
    let bench = Setup::new().open_with(cx, Settings::default());
    bench.press(cx, "cmd-/");
    assert!(bench.find(cx, "shortcuts").is_some(), "bảng phím tắt phải hiện");
    bench.press(cx, "escape");
    assert!(bench.find(cx, "shortcuts").is_none());
    bench.press(cx, "cmd-o");
    let photos = bench.photos();
    cx.simulate_path_prompt_response(move |_| Some(vec![photos]));
    bench.wait(cx, "thư mục đã chọn", |view| view.problem() == Some("Chưa có ảnh nào".into()));
}

#[gpui_kit::test]
fn tab_stays_inside_a_dialog(cx: &mut TestAppContext) {
    let bench = Setup::new().photo("IMG_1.jpg", 1).open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    for (open, dialog) in [("cmd-/", "shortcuts"), ("cmd-enter", "consent")] {
        bench.press(cx, open);
        for _ in 0..7 {
            bench.press(cx, "tab");
        }
        // Tiêu điểm còn ở một nút của hộp thoại, nên Enter trả lời hộp thoại.
        bench.press(cx, "enter");
        assert!(bench.find(cx, dialog).is_none(), "{dialog}: Tab đã ra khỏi hộp thoại");
    }
}

#[gpui_kit::test]
fn long_errors_have_room(cx: &mut TestAppContext) {
    let mut setup = Setup::new().window(960., 640.).photo("IMG_0.jpg", 1);
    for n in 1..=3 {
        setup = setup.file(&format!("IMG_hỏng_tên_khá_dài_{n}.jpg"), "không phải ảnh");
    }
    let bench = setup.open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    bench.press(cx, "cmd-a");
    bench.press(cx, "cmd-e");
    let out = bench.folder("xuất");
    cx.simulate_path_prompt_response(move |_| Some(vec![out]));
    bench.wait(cx, "lỗi xuất", |view| view.notice("export").is_some_and(|n| n.kind == Kind::Error));
    let card = bench.find(cx, "notice-export").unwrap().bounds();
    let text = bench.find(cx, "text-export").expect("chữ của thông báo").bounds();
    let close = bench.find(cx, "close-export").unwrap().bounds();
    assert!(text.bottom() <= close.top(), "các lệnh lấy mất chỗ của câu lỗi");
    assert!(f32::from(text.size.width) > 0.8 * f32::from(card.size.width));
}

#[gpui_kit::test]
fn beginners_see_there_is_more(cx: &mut TestAppContext) {
    let settings =
        |folder| Settings { folder: Some(folder), ai_consent: true, ai_consent_review: true, ..Default::default() };
    let setup = Setup::new().photo("IMG_1.jpg", 1);
    let folder = setup.photos();
    let bench = setup.open_with(cx, settings(folder));
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    bench.click(cx, "ask-ai");
    bench.wait(cx, "AI chỉnh xong", |view| !view.is_asking() && view.reason().is_some());
    let (panel, more) = (bench.find(cx, "panel").unwrap().bounds(), bench.find(cx, "tool-crop").unwrap().bounds());
    assert!(more.bottom() <= panel.top(), "các mục {more:?} phải nằm ngoài phần cuộn {panel:?}");
}
