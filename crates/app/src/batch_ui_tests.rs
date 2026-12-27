//! US1/AC5: chỉnh và xuất cả bộ ảnh.

use std::{fs, os::unix::fs::PermissionsExt as _, path::Path};

use gpui_kit::{AppContext as _, Modifiers, TestAppContext, test::TestWindowExt as _};

use crate::{
    notices::Kind,
    test_support::{Bench, Setup},
};

fn files(folder: &Path) -> Vec<String> {
    let mut names: Vec<_> =
        fs::read_dir(folder).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    names
}

fn export(bench: &Bench, cx: &mut TestAppContext, out: &Path) {
    bench.click(cx, "export");
    let out = out.to_owned();
    cx.simulate_path_prompt_response(move |_| Some(vec![out]));
    bench.frame(cx);
}

fn said(bench: &Bench, cx: &mut TestAppContext, key: &'static str) -> String {
    cx.read_entity(&bench.view, |view, _| view.notice(key).unwrap().text.to_string())
}

#[gpui_kit::test]
fn edits_a_whole_set(cx: &mut TestAppContext) {
    let bench = Setup::new()
        .window(960., 640.)
        .large_photo("IMG_1.JPG", 1)
        .large_photo("IMG_2.JPG", 2)
        .large_photo("IMG_3.JPG", 3)
        .file("IMG_4.JPG", "không phải ảnh")
        .open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    bench.click(cx, "film-velvia");

    bench.click(cx, "picking");
    let picked = |cx: &mut TestAppContext| cx.read_entity(&bench.view, |view, _| view.picked_count());
    assert_eq!(picked(cx), Some(1));
    bench.click(cx, "photo-IMG_2");
    bench.scroll(cx, "photo-IMG_2", -200.);
    bench.act(cx, |window, cx| window.click_with_modifiers("photo-IMG_4", Modifiers::shift(), cx));
    assert_eq!(picked(cx), Some(4));
    bench.click(cx, "photo-IMG_3");
    assert_eq!(bench.find(cx, "photo-IMG_3").unwrap().selected(), Some(false));
    bench.click(cx, "photo-IMG_3");
    // Chọn ảnh không làm đổi ảnh đang mở.
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.current_name()), Some("IMG_1".into()));

    assert_eq!(bench.find(cx, "apply").unwrap().label(), Some("Áp kiểu này cho 3 ảnh"));
    bench.click(cx, "apply");
    bench.wait(cx, "áp xong", |view| view.notice("apply").is_some_and(|n| n.kind == Kind::Done));
    assert_eq!(said(&bench, cx, "apply"), "Đã áp cho 3 ảnh.");

    let bounds = bench.find(cx, "export").unwrap().bounds();
    assert!(f32::from(bounds.bottom()) <= 640.);
    assert_eq!(bench.find(cx, "export").unwrap().label(), Some("Xuất 4 ảnh"));
    let out = bench.folder("xuất");
    export(&bench, cx, &out);
    assert!(bench.find(cx, "stop-export").is_some());
    bench.wait(cx, "xuất xong", |view| view.notice("export").is_some_and(|n| n.kind == Kind::Error));
    let text = said(&bench, cx, "export");
    assert!(text.starts_with("Đã xuất 3 ảnh") && text.contains("Không xuất được IMG_4"), "{text}");
    assert_eq!(files(&out), ["IMG_1.jpg", "IMG_2.jpg", "IMG_3.jpg"]);

    // Dừng giữa chừng: ảnh đang ghi vẫn trọn vẹn.
    let half = bench.folder("dừng");
    export(&bench, cx, &half);
    bench.click(cx, "stop-export");
    bench.wait(cx, "dừng", |view| view.notice("export").is_some_and(|n| n.text.vi.contains("Đã dừng")));
    let made = files(&half);
    assert!(made.len() < 3, "{made:?}");
    for name in made {
        image::open(half.join(name)).unwrap();
    }

    bench.click(cx, "picking");
    assert_eq!(picked(cx), None);
    bench.click(cx, "photo-IMG_2");
    bench.wait(cx, "ảnh thứ hai", |view| view.is_ready());
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.params().film), "velvia");
    bench.press(cx, "cmd-z");
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.params().film), "none");
}

#[gpui_kit::test]
fn pastes_a_look(cx: &mut TestAppContext) {
    let bench =
        Setup::new().photo("IMG_1.JPG", 1).photo("IMG_2.JPG", 2).photo("IMG_3.JPG", 3).photo("IMG_4.JPG", 4).open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    let film = |cx: &mut TestAppContext| cx.read_entity(&bench.view, |view, _| view.params().film);
    let folder = bench.photos();
    let saved = |name: &str| {
        let edit = mau_phim_core::edits::load(&folder.join(name)).unwrap();
        edit.map_or(("none".into(), 0.), |edit| (edit.params.film, edit.params.exposure))
    };
    let all = |looks: [(&str, f32); 4]| {
        let names = ["IMG_1.JPG", "IMG_2.JPG", "IMG_3.JPG", "IMG_4.JPG"];
        names.iter().zip(looks).all(|(name, (film, exposure))| saved(name) == (film.to_string(), exposure))
    };

    // Chưa chép gì thì nói cách làm, không đổi ảnh.
    bench.press(cx, "cmd-v");
    assert!(said(&bench, cx, "paste").contains("⌘C"));
    assert_eq!(film(cx), "none");

    // Ảnh thứ hai đã có đề xuất của AI: áp và hoàn tác không được làm mất nó.
    let ai = mau_phim_core::edits::Suggestion {
        params: Default::default(),
        before: None,
        reason: "vì sao".into(),
        wish: String::new(),
        at: "1".into(),
    };
    let edit = mau_phim_core::edits::Edit { version: 1, params: Default::default(), ai: Some(ai.clone()) };
    mau_phim_core::edits::save(&folder.join("IMG_2.JPG"), &edit).unwrap();

    bench.press(cx, "2");
    bench.press(cx, "]");
    let bright = cx.read_entity(&bench.view, |view, _| view.params().exposure);
    bench.press(cx, "cmd-c");
    bench.press(cx, "right");
    bench.press(cx, "right");
    bench.wait(cx, "ảnh thứ ba", |view| view.is_ready());
    bench.press(cx, "4");
    // Dán vào ảnh đang mở và hai ảnh khác.
    bench.press(cx, "cmd-a");
    bench.act(cx, |window, cx| window.click_with_modifiers("photo-IMG_1", Modifiers::command(), cx));
    bench.press(cx, "cmd-v");
    bench.wait(cx, "dán xong", |view| view.notice("apply").is_some_and(|n| n.kind == Kind::Done));
    assert_eq!(said(&bench, cx, "apply"), "Đã áp cho 3 ảnh.");
    let look = ("velvia", bright);
    bench.wait(cx, "đã lưu", |_| all([look, look, look, look]));

    // Một lần hoàn tác trả lại cả ba, một lần làm lại áp lại cả ba.
    bench.press(cx, "cmd-z");
    assert_eq!(film(cx), "classic-chrome");
    bench.wait(cx, "đã trả lại", |_| all([look, ("none", 0.), ("classic-chrome", 0.), ("none", 0.)]));
    let kept = mau_phim_core::edits::load(&folder.join("IMG_2.JPG")).unwrap().unwrap();
    assert_eq!(kept.ai, Some(ai));
    bench.press(cx, "cmd-shift-z");
    bench.wait(cx, "áp lại", |_| all([look, look, look, look]));

    // Đã chỉnh tiếp thì ⌘Z chỉ bỏ bước vừa rồi của ảnh đang mở.
    bench.press(cx, "9");
    bench.press(cx, "cmd-z");
    assert_eq!(film(cx), "velvia");
    bench.wait(cx, "đã lưu", |_| all([look, look, look, look]));
}

#[gpui_kit::test]
fn applies_in_a_locked_folder(cx: &mut TestAppContext) {
    let bench = Setup::new().photo("IMG_1.JPG", 1).photo("IMG_2.JPG", 2).open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    let lock = |mode| fs::set_permissions(bench.photos(), fs::Permissions::from_mode(mode)).unwrap();
    lock(0o555);
    bench.press(cx, "2");
    bench.press(cx, "cmd-a");
    bench.click(cx, "apply");
    bench.wait(cx, "báo chưa lưu", |view| view.notice("apply").is_some_and(|n| n.kind == Kind::Error));
    // Chưa lưu được, nhưng màu vẫn có trong app để xem và xuất.
    bench.click(cx, "picking");
    bench.click(cx, "photo-IMG_2");
    bench.wait(cx, "ảnh thứ hai", |view| view.is_ready());
    let film = cx.read_entity(&bench.view, |view, _| view.params().film);
    lock(0o755);
    assert_eq!(film, "velvia");
}
