//! US1/AC5: chỉnh và xuất cả bộ ảnh.

use std::{fs, path::Path};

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
    bench.wait(cx, "dừng", |view| view.notice("export").is_some_and(|n| n.text.contains("Đã dừng")));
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
