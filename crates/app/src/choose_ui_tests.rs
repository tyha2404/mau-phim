//! Spec 005: giữ, loại, lọc, so hai ảnh, và thông tin chụp.

use std::{fs, os::unix::fs::PermissionsExt as _, path::Path};

use gpui_kit::{AppContext as _, TestAppContext};
use mau_phim_core::marks::{self, Mark};

use crate::{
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

fn mark(bench: &Bench, cx: &mut TestAppContext, name: &str) -> Option<Mark> {
    let path = bench.photos().join(format!("{name}.JPG"));
    cx.read_entity(&bench.view, |view, _| view.mark_of(&path))
}

fn go(bench: &Bench, cx: &mut TestAppContext, key: &str, name: &str) {
    bench.press(cx, key);
    bench.wait(cx, name, |view| view.is_ready());
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.current_name()).as_deref(), Some(name), "{key}");
}

fn names(folder: &Path) -> Vec<String> {
    let files = fs::read_dir(folder).unwrap().map(|file| file.unwrap().file_name().into_string().unwrap());
    let mut names: Vec<_> = files.filter(|name| !name.starts_with('.')).collect();
    names.sort();
    names
}

fn label(bench: &Bench, cx: &mut TestAppContext, id: &'static str) -> String {
    bench.find(cx, id).unwrap().label().unwrap().to_owned()
}

#[gpui_kit::test]
fn marks_photos(cx: &mut TestAppContext) {
    let bench = open(photos(4), cx);
    let before: Vec<_> = names(&bench.photos()).iter().map(|n| fs::read(bench.photos().join(n)).unwrap()).collect();

    // Bằng phím, bằng nút; bấm lần nữa là bỏ, bấm nút kia là đổi.
    bench.press(cx, "p");
    assert_eq!(mark(&bench, cx, "IMG_1"), Some(Mark::Keep));
    bench.press(cx, "p");
    assert_eq!(mark(&bench, cx, "IMG_1"), None);
    bench.click(cx, "keep");
    bench.click(cx, "reject");
    assert_eq!(mark(&bench, cx, "IMG_1"), Some(Mark::Reject));
    bench.click(cx, "keep");
    // Bấm nút xong thì phím vẫn chạy.
    go(&bench, cx, "right", "IMG_2");
    bench.press(cx, "x");

    // Nhiều ảnh đã chọn nhận cùng một dấu.
    bench.click(cx, "picking");
    bench.click(cx, "photo-IMG_3");
    bench.click(cx, "photo-IMG_4");
    bench.press(cx, "p");
    let all = ["IMG_1", "IMG_2", "IMG_3", "IMG_4"].map(|name| mark(&bench, cx, name));
    assert_eq!(all, [Some(Mark::Keep); 4]);
    bench.press(cx, "escape");
    bench.press(cx, "x");

    // Đang gõ chữ hoặc đang cắt thì không đánh dấu gì.
    bench.click(cx, "wish");
    bench.press(cx, "p");
    assert_eq!(mark(&bench, cx, "IMG_2"), Some(Mark::Reject));
    bench.act(cx, |window, cx| bench.view.update(cx, |view, cx| view.focus_photo(window, cx)));
    bench.press(cx, "c");
    bench.press(cx, "p");
    bench.press(cx, "escape");
    assert_eq!(mark(&bench, cx, "IMG_2"), Some(Mark::Reject));

    // Ảnh không đổi, và mở lại app vẫn còn dấu.
    bench.wait(cx, "ghi dấu", |view| view.marks_are_saved());
    let after: Vec<_> = names(&bench.photos()).iter().map(|n| fs::read(bench.photos().join(n)).unwrap()).collect();
    assert!(before == after);
    let again = Setup::new().photo("IMG_2.JPG", 2);
    fs::create_dir(again.photos().join(".mauphim")).unwrap();
    fs::copy(marks::file_for(&bench.photos()), marks::file_for(&again.photos())).unwrap();
    let again = open(again, cx);
    assert_eq!(mark(&again, cx, "IMG_2"), Some(Mark::Reject));

    // Thư mục khoá ghi: dấu vẫn dùng được, và app nói rõ.
    let locked = open(photos(2), cx);
    fs::set_permissions(locked.photos(), fs::Permissions::from_mode(0o555)).unwrap();
    locked.press(cx, "p");
    locked.wait(cx, "báo chưa lưu được", |view| view.notice("marks").is_some_and(|n| n.kind == Kind::Error));
    let text = cx.read_entity(&locked.view, |view, _| view.notice("marks").unwrap().text.to_string());
    assert!(text.contains("tới khi đóng app"), "{text}");
    assert_eq!(mark(&locked, cx, "IMG_1"), Some(Mark::Keep));
    fs::set_permissions(locked.photos(), fs::Permissions::from_mode(0o755)).unwrap();
}

#[gpui_kit::test]
fn shows_only_the_kept_ones(cx: &mut TestAppContext) {
    let bench = open(photos(5), cx);
    bench.click(cx, "show-kept");
    assert!(bench.find(cx, "nothing-shown").is_some(), "nói cách đánh dấu");
    assert!(cx.read_entity(&bench.view, |view, _| view.is_ready()), "ảnh đang mở vẫn ở đó");
    bench.click(cx, "show-all-again");

    go(&bench, cx, "right", "IMG_2");
    bench.press(cx, "p");
    go(&bench, cx, "right", "IMG_3");
    bench.press(cx, "x");
    go(&bench, cx, "right", "IMG_4");
    bench.press(cx, "p");
    assert_eq!(label(&bench, cx, "show-all"), "Tất cả ảnh: 5");
    assert_eq!(label(&bench, cx, "show-kept"), "Đã giữ: 2");
    assert_eq!(label(&bench, cx, "show-rejected"), "Đã loại: 1");

    // Ảnh đang mở không có trong bộ lọc thì mở ảnh đầu tiên của nó.
    go(&bench, cx, "right", "IMG_5");
    bench.click(cx, "show-kept");
    bench.wait(cx, "ảnh đầu của bộ lọc", |view| view.is_ready());
    assert!(bench.find(cx, "photo-IMG_1").is_none() && bench.find(cx, "photo-IMG_3").is_none());
    go(&bench, cx, "right", "IMG_4");
    go(&bench, cx, "left", "IMG_2");

    // Chọn tất cả rồi xuất: chỉ các ảnh đang thấy.
    bench.press(cx, "cmd-a");
    let out = bench.folder("xuất");
    bench.click(cx, "export");
    let to = out.clone();
    cx.simulate_path_prompt_response(move |_| Some(vec![to]));
    bench.wait(cx, "xuất xong", |view| view.notice("export").is_some_and(|n| n.kind == Kind::Done));
    assert_eq!(names(&out).len(), 2);
    bench.press(cx, "escape");

    // Bỏ dấu ảnh đang mở: nó vẫn mở, và mũi tên đi tiếp từ đúng chỗ đó.
    bench.click(cx, "show-all");
    go(&bench, cx, "left", "IMG_1");
    bench.press(cx, "p");
    bench.click(cx, "show-kept");
    go(&bench, cx, "right", "IMG_2");
    bench.press(cx, "p");
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.current_name()).as_deref(), Some("IMG_2"));
    go(&bench, cx, "right", "IMG_4");
    go(&bench, cx, "left", "IMG_1");
    bench.press(cx, "x");
    go(&bench, cx, "right", "IMG_4");

    // Ảnh đã chọn mà ra khỏi bộ lọc thì không còn được chọn ngầm.
    bench.press(cx, "cmd-a");
    bench.press(cx, "x");
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.picked_count()), None);
}

#[gpui_kit::test]
fn compares_two_photos(cx: &mut TestAppContext) {
    let bench = open(photos(4).file("IMG_5.JPG", "không phải ảnh"), cx);
    let pair = |cx: &mut TestAppContext, left: &str, right: &str| {
        let wanted = Some((left.to_owned(), right.to_owned()));
        bench.wait(cx, &format!("{left} và {right}"), |view| view.versus_names() == wanted && view.is_ready());
    };
    bench.click(cx, "compare-photos");
    pair(cx, "IMG_1", "IMG_2");
    assert!(bench.find(cx, "export").is_none() && bench.find(cx, "film-velvia").is_none(), "nhường chỗ cho ảnh");

    // Mũi tên đổi ảnh bên phải; ảnh bên trái đứng yên và không bị chỉnh ngầm.
    bench.press(cx, "right");
    pair(cx, "IMG_1", "IMG_3");
    bench.press(cx, "2");
    bench.press(cx, "]");
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.params()), Default::default());

    // Dấu: phím cho ảnh bên phải, nút cho đúng ảnh của nó.
    bench.press(cx, "x");
    assert_eq!((mark(&bench, cx, "IMG_1"), mark(&bench, cx, "IMG_3")), (None, Some(Mark::Reject)));
    bench.click(cx, "reject-left");
    bench.click(cx, "keep-right");
    assert_eq!((mark(&bench, cx, "IMG_1"), mark(&bench, cx, "IMG_3")), (Some(Mark::Reject), Some(Mark::Keep)));

    // Ảnh bên phải đẹp hơn.
    bench.press(cx, "enter");
    pair(cx, "IMG_3", "IMG_4");
    bench.press(cx, "left");
    pair(cx, "IMG_3", "IMG_2");
    bench.click(cx, "photo-IMG_1");
    pair(cx, "IMG_3", "IMG_1");

    // Ảnh hỏng thì nói rõ, và không thay được ảnh bên trái.
    bench.click(cx, "photo-IMG_5");
    bench.wait(cx, "ảnh hỏng", |view| view.versus_is_broken());
    bench.press(cx, "enter");
    bench.press(cx, "escape");
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.current_name()).as_deref(), Some("IMG_3"));
    assert!(bench.find(cx, "versus-left").is_none() && bench.find(cx, "export").is_some());

    // D mở và đóng. Chọn đúng một ảnh khác thì so với ảnh đó.
    bench.press(cx, "cmd-a");
    bench.press(cx, "escape");
    bench.press(cx, "space");
    bench.click(cx, "photo-IMG_1");
    bench.press(cx, "d");
    pair(cx, "IMG_3", "IMG_1");
    bench.press(cx, "d");
    assert!(bench.find(cx, "versus-left").is_none());
    bench.press(cx, "escape");

    // Bộ lọc chỉ có ảnh đang mở: không có gì để so, và app nói vậy.
    bench.click(cx, "show-kept");
    bench.press(cx, "d");
    assert!(bench.find(cx, "versus-left").is_none());
    let text = cx.read_entity(&bench.view, |view, _| view.notice("versus").unwrap().text.to_string());
    assert!(text.contains("hai ảnh"), "{text}");
}

#[gpui_kit::test]
fn says_how_it_was_shot(cx: &mut TestAppContext) {
    let setup =
        Setup::new().shot("IMG_1.JPG", 30, 4, 6400, 50).shot("IMG_2.JPG", 500, 8, 100, 50).photo("IMG_3.JPG", 3);
    let bench = open(setup, cx);
    let shot = |cx: &mut TestAppContext| {
        let info = cx.read_entity(&bench.view, |view, _| view.info.as_ref().unwrap().shot);
        (crate::shot::facts(&info), bench.find(cx, "shot").is_some(), bench.find(cx, "shot-advice").is_some())
    };
    bench.click(cx, "tool-detail");
    assert_eq!(shot(cx), (Some("1/30 giây · f/4 · ISO 6400 · 50 mm".into()), true, true));
    go(&bench, cx, "right", "IMG_2");
    assert_eq!(shot(cx), (Some("1/500 giây · f/8 · ISO 100 · 50 mm".into()), true, false));
    // Không có thông tin thì không để dòng trống.
    go(&bench, cx, "right", "IMG_3");
    assert_eq!(shot(cx), (None, false, false));
}
