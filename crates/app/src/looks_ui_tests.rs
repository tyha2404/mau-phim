//! Spec 004, story 5: lưu, dùng lại, sửa và chia sẻ kiểu chỉnh.

use std::fs;

use gpui_kit::{AppContext as _, ElementId, SharedString, TestAppContext, test::TestWindowExt as _};
use mau_phim_core::{edits, edits::Params};

use crate::{
    notices::Kind,
    settings::Settings,
    test_support::{Bench, Setup},
};

fn params(bench: &Bench, cx: &mut TestAppContext) -> Params {
    cx.read_entity(&bench.view, |view, _| view.params())
}

fn id(text: &str) -> ElementId {
    SharedString::from(text.to_owned()).into()
}

fn click(bench: &Bench, cx: &mut TestAppContext, text: &str) {
    for _ in 0..40 {
        let panel = bench.find(cx, "panel").unwrap().bounds();
        let found = bench.find(cx, id(text)).unwrap_or_else(|| panic!("thiếu {text}")).bounds();
        if found.bottom() > panel.bottom() {
            bench.scroll(cx, "panel", -80.);
        } else if found.top() < panel.top() {
            bench.scroll(cx, "panel", 80.);
        } else {
            return bench.click(cx, id(text));
        }
    }
    panic!("không cuộn tới được {text}");
}

fn type_name(bench: &Bench, cx: &mut TestAppContext, text: &str) {
    bench.press(cx, "cmd-a");
    bench.act(cx, |window, cx| window.input(text, cx));
}

fn names(bench: &Bench, cx: &mut TestAppContext) -> Vec<String> {
    let found = (0..9).map_while(|i| bench.find(cx, id(&format!("look-{i}"))));
    found.map(|look| look.label().unwrap().to_owned()).collect()
}

fn told(bench: &Bench, cx: &mut TestAppContext, part: &'static str) {
    bench.wait(cx, part, |view| view.notice("look").is_some_and(|notice| notice.text.vi.contains(part)));
}

#[gpui_kit::test]
fn keeps_my_looks(cx: &mut TestAppContext) {
    let bench = Setup::new().photo("IMG_1.JPG", 1).photo("IMG_2.JPG", 2).photo("IMG_3.JPG", 3).open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    click(&bench, cx, "group-looks");
    assert!(names(&bench, cx).is_empty());
    assert_eq!(bench.find(cx, "save-look").unwrap().disabled(), Some(true), "ảnh chưa chỉnh thì chưa có gì để lưu");

    // Chỉnh, cắt, rồi lưu. Lúc gõ tên thì phím không phải phím tắt.
    bench.press(cx, "2");
    bench.press(cx, "]");
    bench.press(cx, "cmd-]");
    let look = params(&bench, cx);
    click(&bench, cx, "save-look");
    type_name(&bench, cx, "Ấm 3");
    assert_eq!(params(&bench, cx), look, "gõ số trong ô tên không đổi màu phim");
    bench.press(cx, "enter");
    told(&bench, cx, "Đã lưu kiểu “Ấm 3”");
    assert_eq!(names(&bench, cx), ["Ấm 3"]);

    // Trùng tên thì báo ngay dưới ô, và kiểu cũ còn nguyên.
    click(&bench, cx, "save-look");
    type_name(&bench, cx, "ấm 3");
    bench.press(cx, "enter");
    assert!(bench.find(cx, "name-trouble").unwrap().label().unwrap().contains("Đã có"));
    click(&bench, cx, "cancel-name");
    assert_eq!(names(&bench, cx), ["Ấm 3"]);

    // Dùng cho ảnh khác: cùng màu, khung cắt của ảnh đó giữ nguyên. Hoàn tác là một bước.
    bench.press(cx, "right");
    bench.wait(cx, "ảnh thứ hai", |view| view.is_ready());
    click(&bench, cx, "look-0");
    let used = params(&bench, cx);
    assert!(used.film == look.film && used.exposure == look.exposure && used.crop.is_none());
    bench.press(cx, "cmd-z");
    assert_eq!(params(&bench, cx), Params::default());

    // Dùng cho nhiều ảnh, rồi trả lại tất cả bằng một lần hoàn tác.
    bench.press(cx, "cmd-a");
    click(&bench, cx, "look-0");
    bench.wait(cx, "áp xong", |view| view.notice("apply").is_some_and(|n| n.kind == Kind::Done));
    let film = |name: &str| edits::load(&bench.photos().join(name)).unwrap().map(|edit| edit.params.film);
    assert_eq!(film("IMG_3.JPG").as_deref(), Some("velvia"));
    bench.press(cx, "cmd-z");
    bench.wait(cx, "trả lại", |view| view.saver.is_empty() && film("IMG_3.JPG").as_deref() == Some("none"));
    bench.press(cx, "escape");

    // Đổi tên, thay bằng ảnh đang mở, xoá, rồi lấy lại.
    click(&bench, cx, "manage-0");
    click(&bench, cx, "rename-0");
    type_name(&bench, cx, "Chiều muộn");
    bench.press(cx, "enter");
    assert_eq!(names(&bench, cx), ["Chiều muộn"]);
    bench.press(cx, "5");
    let other = params(&bench, cx);
    click(&bench, cx, "overwrite-0");
    told(&bench, cx, "Đã thay");
    click(&bench, cx, "remove-0");
    told(&bench, cx, "Đã xoá");
    assert!(names(&bench, cx).is_empty());
    assert_eq!(params(&bench, cx), other, "ảnh đã chỉnh không đổi khi kiểu bị xoá");
    bench.click(cx, "restore-look");
    assert_eq!(names(&bench, cx), ["Chiều muộn"]);

    // Xuất ra file rồi nhập lại: trùng tên thì thêm số.
    let file = bench.folder("chia sẻ").join("Chiều muộn.mauphim");
    let chosen = file.clone();
    click(&bench, cx, "manage-0");
    click(&bench, cx, "send-0");
    cx.simulate_new_path_selection(move |_| Some(chosen));
    told(&bench, cx, "ra file");
    let bring = |bench: &Bench, cx: &mut TestAppContext, file: std::path::PathBuf| {
        click(bench, cx, "bring-look");
        cx.simulate_path_prompt_response(move |options| {
            assert!(options.files);
            Some(vec![file])
        });
    };
    bring(&bench, cx, file.clone());
    told(&bench, cx, "Đã nhập");
    assert_eq!(names(&bench, cx), ["Chiều muộn", "Chiều muộn 2"]);

    // File hỏng: báo rõ, các kiểu đang có còn nguyên.
    let broken = file.with_file_name("hỏng.mauphim");
    fs::write(&broken, "không phải kiểu").unwrap();
    bring(&bench, cx, broken);
    told(&bench, cx, "không phải kiểu chỉnh");
    assert_eq!(names(&bench, cx).len(), 2);

    // Mở lại app với thư mục khác: kiểu vẫn ở đó.
    let next = Setup::new().photo("KHÁC.JPG", 4);
    let settings = Settings { folder: Some(next.photos()), ..Settings::default() };
    let again = next.sharing(&bench).open_with(cx, settings);
    again.wait(cx, "mở lại", |view| view.is_ready());
    click(&again, cx, "group-looks");
    assert_eq!(names(&again, cx), ["Chiều muộn", "Chiều muộn 2"]);
    click(&again, cx, "look-1");
    assert_eq!(params(&again, cx).film, other.film);
}
