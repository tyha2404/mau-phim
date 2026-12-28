//! Spec 003: dùng app bằng tiếng Anh, và đổi ngôn ngữ.

use gpui_kit::{Action, AppContext as _, TestAppContext, test::TestWindowExt as _};
use mau_phim_core::lang::{self, Lang};

use crate::{
    commands::SetLanguage,
    notices::Kind,
    settings::{Language, Settings},
    test_support::{Bench, Setup},
};

fn label(bench: &Bench, cx: &mut TestAppContext, id: &'static str) -> String {
    let found = bench.find(cx, id).unwrap_or_else(|| panic!("thiếu {id}"));
    found.label().unwrap_or_default().to_string()
}

fn said(bench: &Bench, cx: &mut TestAppContext, key: &'static str) -> String {
    cx.read_entity(&bench.view, |view, _| view.notice(key).unwrap_or_else(|| panic!("thiếu {key}")).text.to_string())
}

fn menus(cx: &mut TestAppContext) -> Vec<String> {
    cx.update(|cx| cx.get_menus()).unwrap_or_default().iter().map(|menu| menu.name.to_string()).collect()
}

fn choose(bench: &Bench, cx: &mut TestAppContext, language: Language) {
    bench.act(cx, |window, cx| window.dispatch_action(SetLanguage(language).boxed_clone(), cx));
}

#[gpui_kit::test]
fn whole_edit_in_english(cx: &mut TestAppContext) {
    lang::set_system(Lang::En);
    let bench = Setup::new().photo("IMG_1.JPG", 1).photo("IMG_2.JPG", 2).open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    assert_eq!(menus(cx), ["Màu Phim", "Photo", "Edit", "AI and export"]);
    assert_eq!(label(&bench, cx, "ask-ai"), "Edit with AI");
    assert_eq!(label(&bench, cx, "film-none"), "No film");
    assert_eq!(
        bench.find(cx, "film-velvia").unwrap().description().unwrap(),
        "Vivid with strong contrast, good for landscapes"
    );
    assert_eq!(label(&bench, cx, "slider-exposure"), "Brightness");
    assert_eq!(
        bench.find(cx, "slider-exposure").unwrap().description().unwrap(),
        "Makes the whole photo lighter or darker."
    );

    // AI: hỏi, trả lời và lý do.
    bench.click(cx, "ask-ai");
    assert_eq!(label(&bench, cx, "consent"), "Send the photo to AI?");
    assert_eq!(label(&bench, cx, "agree"), "Agree and edit");
    bench.click(cx, "agree");
    bench.wait(cx, "AI trả lời", |view| view.reason().is_some());
    let reason = cx.read_entity(&bench.view, |view, _| view.reason().unwrap());
    assert!(reason.contains("a little dark"), "{reason}");

    // Xuất được, rồi xuất lỗi.
    bench.press(cx, "cmd-a");
    assert_eq!(label(&bench, cx, "export"), "Export 2 photos");
    bench.press(cx, "cmd-e");
    let out = bench.folder("out");
    cx.simulate_path_prompt_response(move |_| Some(vec![out]));
    bench.wait(cx, "xuất xong", |view| view.notice("export").is_some_and(|n| n.kind == Kind::Done));
    assert_eq!(said(&bench, cx, "export"), "Exported 2 photos.");
    assert_eq!(label(&bench, cx, "reveal"), "Show in Finder");
    bench.press(cx, "cmd-e");
    let gone = bench.photos().join("IMG_1.JPG");
    cx.simulate_path_prompt_response(move |_| Some(vec![gone]));
    bench.wait(cx, "xuất lỗi", |view| view.notice("export").is_some_and(|n| n.kind == Kind::Error));
    let text = said(&bench, cx, "export");
    assert!(text.starts_with("Could not export IMG_1, IMG_2. "), "{text}");
}

#[gpui_kit::test]
fn switches_language(cx: &mut TestAppContext) {
    let bench = Setup::new().photo("IMG_1.JPG", 1).file("IMG_2.JPG", "không phải ảnh").open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    assert_eq!(label(&bench, cx, "ask-ai"), "AI chỉnh ảnh");
    bench.click(cx, "film-velvia");
    bench.press(cx, "cmd-c");
    let before = cx.read_entity(&bench.view, |view, _| (view.params(), view.current_name()));

    // Đổi ngay, kể cả menu và thông báo đang hiện; ảnh và bản chỉnh đứng yên.
    choose(&bench, cx, Language::En);
    assert_eq!(label(&bench, cx, "ask-ai"), "Edit with AI");
    assert_eq!(menus(cx)[1], "Photo");
    assert!(label(&bench, cx, "notice-paste").starts_with("Copied the look of IMG_1."));
    assert_eq!(cx.read_entity(&bench.view, |view, _| (view.params(), view.current_name())), before);

    // Mở lại thì vẫn là tiếng Anh, dù máy đặt tiếng Việt.
    let file = bench.settings_file();
    bench.wait(cx, "ghi cài đặt", |_| Settings::load(&file).language == Language::En);
    let saved = Settings::load(&file);
    let again = Setup::new().open_with(cx, saved.clone());
    again.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    assert_eq!(label(&again, cx, "ask-ai"), "Edit with AI");

    // Đổi khi AI đang chỉnh: việc chạy tiếp, và câu báo sau đó theo ngôn ngữ mới.
    choose(&again, cx, Language::Vi);
    again.act(cx, |window, cx| window.press("cmd-enter", cx));
    again.click(cx, "agree");
    assert_eq!(label(&again, cx, "ask-ai"), "AI đang xem ảnh…");
    choose(&again, cx, Language::En);
    assert_eq!(label(&again, cx, "ask-ai"), "AI is looking at the photo…");
    again.press(cx, "right");
    again.wait(cx, "AI xong", |view| view.notice("ai").is_some());
    assert_eq!(said(&again, cx, "ai"), "AI has edited IMG_1.");

    // Theo máy.
    // Ảnh này hỏng nên không có nút AI; nút xuất thì luôn có.
    choose(&again, cx, Language::System);
    assert_eq!(label(&again, cx, "export"), "Xuất ảnh");
    let system = Setup::new().open_with(cx, Settings { language: Language::System, ..saved });
    system.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    assert_eq!(label(&system, cx, "ask-ai"), "AI chỉnh ảnh");
}

#[gpui_kit::test]
fn english_fits_the_smallest_window(cx: &mut TestAppContext) {
    lang::set_system(Lang::En);
    let bench = Setup::new().window(960., 640.).photo("IMG_1.JPG", 1).photo("IMG_2.JPG", 2).open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    bench.click(cx, "film-velvia");
    assert_eq!(label(&bench, cx, "compare-button"), "Hold to see original");
    let inside = |bench: &Bench, cx: &mut TestAppContext, id: &'static str| {
        let bounds = bench.find(cx, id).unwrap_or_else(|| panic!("thiếu {id}")).bounds();
        assert!(bounds.left() >= gpui_kit::px(0.) && bounds.right() <= gpui_kit::px(960.), "{id}: {bounds:?}");
        assert!(bounds.bottom() <= gpui_kit::px(640.), "{id}: {bounds:?}");
    };
    for id in ["undo", "reset", "compare-button", "export", "ask-ai", "picking", "show-shortcuts"] {
        inside(&bench, cx, id);
    }
    bench.press(cx, "cmd-a");
    for id in ["apply", "export"] {
        inside(&bench, cx, id);
    }
    bench.press(cx, "cmd-/");
    inside(&bench, cx, "shortcuts");
}

#[gpui_kit::test]
fn language_is_one_click_away(cx: &mut TestAppContext) {
    // Lần đầu mở app, chưa có thư mục nào.
    let first = Setup::new().open_with(cx, Settings::default());
    first.frame(cx);
    first.click(cx, "language-en");
    assert_eq!(label(&first, cx, "choose-folder"), "Choose photo folder");
    first.click(cx, "language-vi");
    assert_eq!(label(&first, cx, "choose-folder"), "Chọn thư mục ảnh");

    for (width, height) in [(1440., 900.), (960., 640.)] {
        let bench = Setup::new().window(width, height).photo("IMG_1.JPG", 1).photo("IMG_2.JPG", 2).open(cx);
        bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
        let mut right = 0.;
        // Tên của mỗi ngôn ngữ luôn viết bằng chính nó, để ai cũng tìm được đường về.
        for (id, name) in [("language-vi", "Tiếng Việt"), ("language-en", "English")] {
            assert_eq!(label(&bench, cx, id), name);
            let bounds = bench.find(cx, id).unwrap().bounds();
            assert!(f32::from(bounds.left()) >= right && f32::from(bounds.bottom()) <= height, "{id}: {bounds:?}");
            right = f32::from(bounds.right());
        }
        assert!(right <= crate::strip::widths(width >= 1280.).0);
        bench.click(cx, "language-en");
        assert_eq!(label(&bench, cx, "ask-ai"), "Edit with AI");
        assert_eq!(menus(cx)[1], "Photo");
        let file = bench.settings_file();
        bench.wait(cx, "ghi cài đặt", |_| Settings::load(&file).language == Language::En);
        bench.click(cx, "language-vi");
        assert_eq!(label(&bench, cx, "ask-ai"), "AI chỉnh ảnh");
    }
}
