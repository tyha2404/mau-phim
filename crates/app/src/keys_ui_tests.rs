//! US2: làm mọi việc bằng bàn phím.

use std::{collections::HashSet, fs};

use gpui_kit::{
    AppContext as _, ElementInputHandler, TestAppContext,
    test::{TestEventExt as _, TestInput, TestWindowExt as _},
};

use mau_phim_core::marks::Mark;

use crate::{
    commands,
    test_support::{Bench, Setup},
};

fn calls(bench: &Bench) -> usize {
    fs::read_to_string(bench.photos().with_file_name("calls.jsonl")).unwrap_or_default().lines().count()
}

fn film(bench: &Bench, cx: &mut TestAppContext) -> String {
    cx.read_entity(&bench.view, |view, _| view.params().film)
}

fn exposure(bench: &Bench, cx: &mut TestAppContext) -> f32 {
    cx.read_entity(&bench.view, |view, _| view.params().exposure)
}

fn photo(bench: &Bench, cx: &mut TestAppContext) -> String {
    cx.read_entity(&bench.view, |view, _| view.current_name()).unwrap()
}

fn picked(bench: &Bench, cx: &mut TestAppContext) -> Option<usize> {
    cx.read_entity(&bench.view, |view, _| view.picked_count())
}

fn three_photos(cx: &mut TestAppContext) -> Bench {
    let bench = Setup::new().photo("IMG_1.JPG", 1).photo("IMG_2.JPG", 2).photo("IMG_3.JPG", 3).open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    bench
}

#[gpui_kit::test]
fn every_shortcut_works(cx: &mut TestAppContext) {
    let bench = three_photos(cx);
    let mut pressed = HashSet::new();
    let mut press = |cx: &mut TestAppContext, key: &'static str| {
        pressed.insert(key);
        bench.press(cx, key);
    };

    for (key, name) in [("right", "IMG_2"), ("left", "IMG_1"), ("down", "IMG_3"), ("up", "IMG_1")] {
        press(cx, key);
        bench.wait(cx, name, |view| view.is_ready());
        assert_eq!(photo(&bench, cx), name, "{key}");
    }

    use crate::tools::Tool::*;
    for (key, tool) in [("cmd-2", Detail), ("cmd-3", Areas), ("cmd-4", Spots), ("cmd-5", Crop), ("cmd-1", Colour)] {
        press(cx, key);
        assert_eq!(cx.read_entity(&bench.view, |view, _| view.tool()), tool, "{key}");
    }

    let films: Vec<_> = crate::films::for_maker(Default::default()).map(|(id, _, _)| id).collect();
    for (at, key) in ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"].into_iter().enumerate().rev() {
        press(cx, key);
        assert_eq!(film(&bench, cx), films[at]);
    }
    press(cx, "2");

    press(cx, "]");
    press(cx, "]");
    let bright = exposure(&bench, cx);
    assert!(bright > 0.1);
    press(cx, "[");
    assert!(exposure(&bench, cx) < bright);
    let warmth = |cx: &mut TestAppContext| cx.read_entity(&bench.view, |view, _| view.params().temperature);
    press(cx, "'");
    assert!(warmth(cx) > 0.);
    press(cx, ";");
    press(cx, ";");
    assert!(warmth(cx) < 0.);

    bench.wait(cx, "ảnh gốc", |view| view.has_original());
    bench.act(cx, |window, cx| window.key_down("\\", false, cx));
    assert!(cx.read_entity(&bench.view, |view, _| view.comparing));
    bench.act(cx, |window, cx| window.key_up("\\", cx));
    assert!(!cx.read_entity(&bench.view, |view, _| view.comparing));

    press(cx, "z");
    assert!(cx.read_entity(&bench.view, |view, _| view.shown()).unwrap().zoomed);
    press(cx, "z");
    assert!(!cx.read_entity(&bench.view, |view, _| view.shown()).unwrap().zoomed);

    press(cx, "cmd-backspace");
    assert_eq!(film(&bench, cx), "none");
    press(cx, "cmd-z");
    assert_eq!(film(&bench, cx), "velvia");
    press(cx, "cmd-shift-z");
    assert_eq!(film(&bench, cx), "none");
    press(cx, "cmd-z");

    // Chép sang ảnh khác khi không chọn ảnh nào: dán vào ảnh đang mở.
    press(cx, "cmd-c");
    press(cx, "right");
    bench.wait(cx, "ảnh thứ hai", |view| view.is_ready());
    press(cx, "cmd-v");
    assert_eq!(film(&bench, cx), "velvia");

    press(cx, "a");
    bench.wait(cx, "tự chỉnh", |view| !view.fixing);
    bench.press(cx, "cmd-z");
    press(cx, "j");
    assert!(cx.read_entity(&bench.view, |view, _| view.marking));
    press(cx, "j");
    press(cx, "c");
    assert!(cx.read_entity(&bench.view, |view, _| view.cropping.is_some()));
    bench.press(cx, "escape");
    assert!(cx.read_entity(&bench.view, |view, _| view.cropping.is_none()));
    for (key, turns) in [("cmd-]", 1), ("cmd-[", 0)] {
        press(cx, key);
        assert_eq!(cx.read_entity(&bench.view, |view, _| view.params().crop.turns), turns);
    }

    for (key, mark) in [("p", Mark::Keep), ("x", Mark::Reject)] {
        press(cx, key);
        assert_eq!(cx.read_entity(&bench.view, |view, _| view.mark_of(view.current.as_ref().unwrap())), Some(mark));
    }
    for (key, mark) in [("shift-p", Mark::Keep), ("shift-x", Mark::Reject)] {
        press(cx, key);
        bench.wait(cx, "ảnh kế", |view| view.is_ready());
        assert_eq!(photo(&bench, cx), "IMG_3", "{key}");
        let marked = bench.photos().join("IMG_2.JPG");
        assert_eq!(cx.read_entity(&bench.view, |view, _| view.mark_of(&marked)), Some(mark), "{key}");
        bench.press(cx, "left");
        bench.wait(cx, "về ảnh cũ", |view| view.is_ready());
    }
    press(cx, "d");
    assert!(cx.read_entity(&bench.view, |view, _| view.versus_path()).is_some());
    bench.press(cx, "escape");

    press(cx, "space");
    assert_eq!(picked(&bench, cx), Some(1));
    press(cx, "space");
    assert_eq!(picked(&bench, cx), None);
    press(cx, "cmd-a");
    assert_eq!(picked(&bench, cx), Some(3));
    press(cx, "escape");
    assert_eq!(picked(&bench, cx), None);

    // Delete chỉ hỏi; huỷ thì không ảnh nào đi.
    for key in ["backspace", "delete"] {
        press(cx, key);
        assert!(bench.find(cx, "bin-dialog").is_some(), "{key}");
        bench.press(cx, "escape");
    }

    press(cx, "cmd-enter");
    bench.click(cx, "agree");
    bench.wait(cx, "AI trả lời", |view| view.reason().is_some());

    press(cx, "cmd-e");
    let out = bench.folder("xuất");
    cx.simulate_path_prompt_response(move |options| {
        assert!(options.directories);
        Some(vec![out])
    });
    bench.wait(cx, "xuất xong", |view| view.notice("export").is_some_and(|n| n.text.vi.contains("Đã xuất IMG_2")));

    press(cx, "cmd-/");
    assert!(bench.find(cx, "shortcuts").is_some());
    bench.press(cx, "escape");

    press(cx, "cmd-o");
    assert!(cx.did_prompt_for_paths());
    cx.simulate_path_prompt_response(|_| None);
    bench.frame(cx);

    pressed.insert("cmd-q");
    // Không còn gì chờ ghi thì cửa sổ đóng ngay, nên không vẽ lại được.
    cx.update_window(bench.window, |_, window, cx| window.key_down("cmd-q", false, cx)).ok();
    let start = std::time::Instant::now();
    while !cx.windows().is_empty() {
        assert!(start.elapsed().as_secs() < 10, "app không thoát");
        cx.run_until_parked();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }

    // Thêm một phím vào bảng lệnh thì phải thử nó ở đây.
    for command in commands::all() {
        for (key, _) in command.keys {
            // Cửa sổ test không ẩn hay thu nhỏ được.
            assert!(pressed.contains(key) || ["cmd-h", "cmd-m"].contains(&key), "chưa thử {key}");
        }
    }
}

#[gpui_kit::test]
fn typing_is_not_a_shortcut(cx: &mut TestAppContext) {
    let bench = three_photos(cx);
    bench.press(cx, "2");
    bench.click(cx, "wish");
    bench.act(cx, |window, cx| window.input("1 [ ; mau", cx));
    for key in ["space", "right", "left", "3", "'", "]"] {
        bench.press(cx, key);
    }
    let text = |cx: &mut TestAppContext| cx.read_entity(&bench.view, |view, cx| view.wish_text(cx));
    assert!(text(cx).starts_with("1 [ ; mau"), "{}", text(cx));
    assert_eq!((photo(&bench, cx).as_str(), film(&bench, cx).as_str()), ("IMG_1", "velvia"));
    assert_eq!((exposure(&bench, cx), picked(&bench, cx)), (0., None));

    // ⌘Z ⌘A ⌘C ⌘V là của ô chữ, kể cả khi ô chữ không còn gì để làm.
    let written = text(cx);
    bench.press(cx, "cmd-c");
    bench.press(cx, "cmd-a");
    bench.press(cx, "cmd-c");
    assert_eq!(cx.read_from_clipboard().and_then(|item| item.text()).as_ref(), Some(&written));
    bench.press(cx, "backspace");
    assert_eq!(text(cx), "");
    bench.press(cx, "cmd-v");
    assert_eq!(text(cx), written);
    for _ in 0..40 {
        bench.press(cx, "cmd-z");
    }
    assert_eq!(film(&bench, cx), "velvia");
    assert_eq!(picked(&bench, cx), None);
    assert!(!cx.read_entity(&bench.view, |view, _| view.has_copied()), "⌘C trong ô chữ không chép kiểu chỉnh");

    // Đang ghép dấu bằng Telex: Enter là nhận chữ, chưa phải gửi.
    let wish = cx.read_entity(&bench.view, |view, _| view.wish());
    bench.act(cx, |window, cx| {
        let bounds = window.find("wish").bounds();
        let mut input = TestInput::new(ElementInputHandler::new(bounds, wish.clone()), window);
        input.compose_text(None, "aa", None, cx);
        input.compose_text(None, "ấ", None, cx);
        assert!(input.marked_text_range(cx).is_some());
    });
    bench.press(cx, "enter");
    assert!(bench.find(cx, "consent").is_none(), "Enter lúc đang ghép chữ không gửi");
    bench.act(cx, |window, cx| {
        let bounds = window.find("wish").bounds();
        TestInput::new(ElementInputHandler::new(bounds, wish.clone()), window).commit_text("ấm", cx);
    });
    assert!(text(cx).contains("ấm"), "{}", text(cx));

    // Bấm ra ảnh thì phím lại là phím tắt.
    bench.click(cx, "picture");
    bench.press(cx, "1");
    assert_eq!(film(&bench, cx), "provia");
}

#[gpui_kit::test]
fn dialogs_block_shortcuts(cx: &mut TestAppContext) {
    let bench = three_photos(cx);
    let same = |cx: &mut TestAppContext| {
        for key in
            ["right", "3", "]", "z", "space", "cmd-a", "cmd-z", "cmd-c", "cmd-v", "cmd-e", "cmd-o", "cmd-backspace"]
        {
            bench.press(cx, key);
        }
        // Menu gửi thẳng lệnh chứ không qua phím.
        for command in commands::all() {
            for (_, action) in command.keys {
                if !["Thoát", "Ẩn MauPhim", "Thu nhỏ cửa sổ"].contains(&command.name) {
                    bench.act(cx, |window, cx| window.dispatch_action(action, cx));
                }
            }
        }
        assert_eq!((photo(&bench, cx).as_str(), film(&bench, cx).as_str()), ("IMG_1", "velvia"));
        assert_eq!((exposure(&bench, cx), picked(&bench, cx)), (0., None));
        assert!(!cx.did_prompt_for_paths());
    };
    bench.press(cx, "2");
    bench.press(cx, "cmd-enter");
    assert!(bench.find(cx, "consent").is_some());
    same(cx);
    assert!(bench.find(cx, "consent").is_some() && bench.find(cx, "shortcuts").is_none());
    bench.press(cx, "escape");

    bench.press(cx, "cmd-/");
    assert!(bench.find(cx, "shortcuts").is_some());
    same(cx);
    assert!(bench.find(cx, "shortcuts").is_some() && bench.find(cx, "consent").is_none());
    bench.press(cx, "escape");
    bench.press(cx, "3");
    assert_eq!(film(&bench, cx), "astia");
}

#[gpui_kit::test]
fn clicking_outside_closes_dialogs(cx: &mut TestAppContext) {
    let bench = three_photos(cx);
    let outside = |cx: &mut TestAppContext| {
        bench.act(cx, |window, cx| {
            let at = gpui_kit::point(gpui_kit::px(8.), gpui_kit::px(200.));
            window.pointer_down(at, gpui_kit::MouseButton::Left, cx);
            window.pointer_up(at, gpui_kit::MouseButton::Left, cx);
        });
    };
    // Bấm ra ngoài giống Esc: đóng, và không gửi, không xoá gì.
    for (key, dialog) in [("cmd-/", "shortcuts"), ("cmd-enter", "consent"), ("backspace", "bin-dialog")] {
        bench.press(cx, key);
        bench.click(cx, dialog);
        assert!(bench.find(cx, dialog).is_some(), "bấm trong {dialog} thì không đóng");
        outside(cx);
        assert!(bench.find(cx, dialog).is_none(), "{dialog} còn mở");
    }
    assert_eq!((calls(&bench), photo(&bench, cx).as_str()), (0, "IMG_1"));
    assert!(bench.photos().join("IMG_1.JPG").exists());
}

#[gpui_kit::test]
fn held_keys_run_once(cx: &mut TestAppContext) {
    let bench = three_photos(cx);
    let hold = |cx: &mut TestAppContext, key: &str| {
        for held in [false, true, true, true] {
            bench.act(cx, |window, cx| window.key_down(key, held, cx));
        }
    };
    hold(cx, "cmd-e");
    let out = bench.folder("xuất");
    let chosen = out.clone();
    cx.simulate_path_prompt_response(move |_| Some(vec![chosen]));
    bench.frame(cx);
    assert!(!cx.did_prompt_for_paths(), "chỉ hỏi nơi lưu một lần");
    bench.wait(cx, "xuất xong", |view| view.notice("export").is_some_and(|n| n.text.vi.contains("Đã xuất")));
    assert_eq!(fs::read_dir(&out).unwrap().count(), 1);

    // Huỷ rồi thì mở lại được.
    hold(cx, "cmd-o");
    cx.simulate_path_prompt_response(|_| None);
    bench.frame(cx);
    assert!(!cx.did_prompt_for_paths());
    bench.press(cx, "cmd-o");
    assert!(cx.did_prompt_for_paths());
    cx.simulate_path_prompt_response(|_| None);
    bench.frame(cx);

    bench.press(cx, "cmd-enter");
    bench.click(cx, "agree");
    bench.wait(cx, "AI trả lời", |view| !view.is_asking());
    assert_eq!(calls(&bench), 2);
    hold(cx, "cmd-enter");
    bench.wait(cx, "AI trả lời", |view| !view.is_asking());
    // Giữ phím vẫn chỉ là một yêu cầu nữa: thêm một lượt chỉnh và một lượt xem lại.
    assert_eq!(calls(&bench), 4);
}

#[gpui_kit::test]
fn lists_the_shortcuts(cx: &mut TestAppContext) {
    for (width, height) in [(960., 640.), (1440., 900.)] {
        let bench = Setup::new().window(width, height).photo("IMG_1.JPG", 1).open(cx);
        bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
        bench.press(cx, "cmd-/");
        let list = bench.find(cx, "shortcuts").unwrap().bounds();
        assert!(f32::from(list.top()) >= 0. && f32::from(list.bottom()) <= height, "{list:?}");
        for command in commands::all() {
            let row = bench.find(cx, format!("shortcut-{}", command.name)).expect(command.name);
            assert_eq!(row.label(), Some(format!("{}: {}", command.name, command.shown).as_str()));
            assert!(row.visible() && row.bounds().bottom() <= list.bottom(), "{} bị khuất", command.name);
        }
        for group in commands::Group::ALL {
            assert!(bench.find(cx, format!("group-{}", group.name())).is_some());
        }
        bench.press(cx, "escape");
        assert!(bench.find(cx, "shortcuts").is_none());
        // Chưa nhớ phím ⌘/ thì có nút.
        bench.click(cx, "show-shortcuts");
        bench.click(cx, "close-shortcuts");
        assert!(bench.find(cx, "shortcuts").is_none());
    }
}
