//! Spec 012: năm mục, thanh trên ảnh, xuất ảnh ở một chỗ, dải ảnh gọn.

use gpui_kit::{AppContext as _, MouseButton, TestAppContext, px, test::TestEventExt as _};
use mau_phim_core::edits::Params;

use crate::{
    settings::Settings,
    test_support::{Bench, Setup},
};

const TOOLS: [&str; 5] = ["tool-colour", "tool-detail", "tool-areas", "tool-spots", "tool-crop"];
/// Một thứ chỉ có trong mỗi mục.
const INSIDE: [&str; 5] = ["slider-exposure", "slider-contrast", "area-sky", "heal-small", "ratio-free"];

fn two_photos(cx: &mut TestAppContext, width: f32, height: f32) -> Bench {
    let bench = Setup::new().window(width, height).photo("IMG_1.JPG", 1).photo("IMG_2.JPG", 2).open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    bench
}

fn params(bench: &Bench, cx: &mut TestAppContext) -> Params {
    cx.read_entity(&bench.view, |view, _| view.params())
}

fn has(bench: &Bench, cx: &mut TestAppContext, id: &'static str) -> bool {
    bench.find(cx, id).is_some()
}

/// Mục đang mở, theo nút được tô sáng; phải có đúng một.
fn open_tool(bench: &Bench, cx: &mut TestAppContext) -> usize {
    let lit: Vec<_> = (0..5)
        .filter(|i| bench.find(cx, TOOLS[*i]).unwrap_or_else(|| panic!("thiếu {}", TOOLS[*i])).selected() == Some(true))
        .collect();
    assert_eq!(lit.len(), 1, "{lit:?}");
    let shown: Vec<_> = (0..5).filter(|i| has(bench, cx, INSIDE[*i])).collect();
    assert_eq!(shown, lit, "bảng chỉ hiện phần của mục đang mở");
    lit[0]
}

fn noted(bench: &Bench, cx: &mut TestAppContext, tool: usize) -> bool {
    bench.find(cx, TOOLS[tool]).unwrap().description().is_some_and(|text| text.contains("đã chỉnh"))
}

#[gpui_kit::test]
fn one_tool_at_a_time(cx: &mut TestAppContext) {
    for (width, height) in [(1440., 900.), (960., 640.)] {
        let bench = two_photos(cx, width, height);
        assert_eq!(open_tool(&bench, cx), 0);
        assert!(has(&bench, cx, "ask-ai") && has(&bench, cx, "auto-fix") && has(&bench, cx, "save-look"));
        for (i, tool) in TOOLS.into_iter().enumerate() {
            let tab = bench.find(cx, tool).unwrap().bounds();
            assert!(f32::from(tab.right()) <= width && f32::from(tab.size.height) >= 44., "{tool}: {tab:?}");
            bench.click(cx, tool);
            assert_eq!(open_tool(&bench, cx), i);
        }
        for (i, key) in ["cmd-1", "cmd-2", "cmd-3", "cmd-4", "cmd-5"].into_iter().enumerate() {
            bench.press(cx, key);
            assert_eq!(open_tool(&bench, cx), i, "{key}");
        }
        bench.press(cx, "cmd-2");
        for id in ["group-mixer", "group-curve", "group-detail", "group-light"] {
            assert!(has(&bench, cx, id), "{id}");
        }

        // Khay phim chỉ có ở Màu; phím số vẫn chạy, và chấm cho biết chỗ đã chỉnh.
        let taller = |cx: &mut TestAppContext| {
            bench.frame(cx);
            cx.read_entity(&bench.view, |view, _| view.shown()).unwrap().view.size.height
        };
        let more = taller(cx);
        assert!(!has(&bench, cx, "film-velvia") && !noted(&bench, cx, 0));
        bench.press(cx, "2");
        assert_eq!(params(&bench, cx).film, "velvia");
        assert!(noted(&bench, cx, 0) && !noted(&bench, cx, 1));
        bench.press(cx, "cmd-1");
        assert!(has(&bench, cx, "film-velvia") && taller(cx) < more);
        bench.press(cx, "cmd-3");
        bench.click(cx, "area-sky");
        assert!(noted(&bench, cx, 2));

        // Bấm vào ảnh là việc của mục đang mở.
        let click = |cx: &mut TestAppContext| {
            let at = cx.read_entity(&bench.view, |view, _| view.shown()).unwrap().image.center();
            bench.act(cx, |window, cx| window.pointer_down(at, MouseButton::Left, cx));
            bench.act(cx, |window, cx| window.pointer_up(at, MouseButton::Left, cx));
        };
        click(cx);
        assert!(params(&bench, cx).spots.is_empty() && cx.read_entity(&bench.view, |v, _| v.area_knobs()).is_some());
        bench.press(cx, "cmd-4");
        assert!(cx.read_entity(&bench.view, |view, _| view.area_knobs()).is_none());
        click(cx);
        bench.wait(cx, "xoá vết", |view| view.params().spots.len() == 1);
        bench.press(cx, "cmd-2");
        click(cx);
        bench.wait(cx, "yên", |view| view.is_settled());
        assert_eq!(params(&bench, cx).spots.len(), 1);

        // Đang cắt dở mà sang mục khác: khung được giữ, và lấy lại được.
        bench.press(cx, "cmd-5");
        bench.click(cx, "ratio-1-1");
        bench.click(cx, "tool-spots");
        assert_eq!(open_tool(&bench, cx), 3);
        assert!(!params(&bench, cx).crop.is_none() && noted(&bench, cx, 4));
        bench.press(cx, "cmd-z");
        assert!(params(&bench, cx).crop.is_none());

        // Sang ảnh khác thì ở nguyên mục; đang cắt thì về Màu.
        bench.press(cx, "right");
        bench.wait(cx, "ảnh sau", |view| view.is_ready());
        assert_eq!(open_tool(&bench, cx), 3);
        bench.press(cx, "c");
        assert_eq!(open_tool(&bench, cx), 4);
        bench.click(cx, "photo-IMG_1");
        bench.wait(cx, "ảnh trước", |view| view.is_ready());
        assert_eq!(open_tool(&bench, cx), 0);
    }
}

#[gpui_kit::test]
fn tools_wait_for_a_photo(cx: &mut TestAppContext) {
    let bench = Setup::new().file("IMG_1.JPG", "không phải ảnh").photo("IMG_2.JPG", 2).open(cx);
    bench.wait(cx, "ảnh hỏng", |view| view.problem().is_some());
    for tool in TOOLS {
        assert_eq!(bench.find(cx, tool).unwrap_or_else(|| panic!("thiếu {tool}")).disabled(), Some(true), "{tool}");
    }
    assert!(INSIDE.iter().all(|id| bench.find(cx, *id).is_none()), "không hiện thanh kéo giả");
    assert!(has(&bench, cx, "no-tools"));
    bench.press(cx, "cmd-5");
    assert!(!has(&bench, cx, "ratio-free"));
    bench.press(cx, "right");
    bench.wait(cx, "ảnh sau", |view| view.is_ready());
    assert_eq!(open_tool(&bench, cx), 0);
}

#[gpui_kit::test]
fn ai_does_not_switch_tools(cx: &mut TestAppContext) {
    let setup = Setup::new().photo("IMG_1.JPG", 1);
    let settings =
        Settings { folder: Some(setup.photos()), ai_consent: true, ai_consent_review: true, ..Settings::default() };
    let bench = setup.open_with(cx, settings);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    bench.click(cx, "tool-spots");
    bench.press(cx, "cmd-enter");
    bench.wait(cx, "AI xong", |view| !view.is_asking() && view.reason().is_some());
    assert_eq!(open_tool(&bench, cx), 3);
    assert!(noted(&bench, cx, 0));
    let text = cx.read_entity(&bench.view, |view, _| view.notice("ai").map(|notice| notice.text.vi.to_string()));
    assert!(text.expect("phải báo khi không thấy mục Màu").contains("Màu"));
}

#[gpui_kit::test]
fn tools_over_the_photo(cx: &mut TestAppContext) {
    for (width, height) in [(1440., 900.), (960., 640.)] {
        let setup = Setup::new().window(width, height).large_photo("IMG_1.JPG", 1).photo("IMG_2.JPG", 2);
        let bench = setup.open(cx);
        bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
        bench.wait(cx, "ảnh gốc", |view| view.has_original());
        let off = |cx: &mut TestAppContext, id: &'static str| bench.find(cx, id).unwrap().disabled() == Some(true);
        assert!(off(cx, "undo") && off(cx, "redo") && off(cx, "zoom-out") && !off(cx, "zoom-in"));
        let mut right = 0.;
        for id in ["keep", "reject", "compare-photos", "zoom-out", "zoom-level", "zoom-in", "compare", "undo", "redo"] {
            let found = bench.find(cx, id).unwrap_or_else(|| panic!("thiếu {id}"));
            let bounds = found.bounds();
            assert!(f32::from(bounds.left()) >= right, "{id} đè lên nút trước: {bounds:?}");
            right = f32::from(bounds.right());
        }
        assert!(right <= f32::from(bench.find(cx, "panel").unwrap().bounds().left()));

        // Từ mục nào cũng hoàn tác, làm lại và xem ảnh gốc được.
        bench.press(cx, "cmd-2");
        bench.press(cx, "2");
        bench.click(cx, "undo");
        assert_eq!(params(&bench, cx).film, "none");
        assert!(off(cx, "undo"));
        bench.click(cx, "redo");
        assert_eq!(params(&bench, cx).film, "velvia");
        assert!(off(cx, "redo"));
        bench.hold(cx, "compare");
        assert!(cx.read_entity(&bench.view, |view, _| view.is_comparing()));
        bench.release(cx, "compare");
        assert!(!cx.read_entity(&bench.view, |view, _| view.is_comparing()));

        // Phóng quanh giữa khung; nút ở giữa nói mức và đổi qua lại vừa khung, 100%.
        let level = |cx: &mut TestAppContext| bench.find(cx, "zoom-level").unwrap().value().map(str::to_owned);
        assert_eq!(level(cx).as_deref(), Some("Vừa"));
        bench.click(cx, "zoom-in");
        let near = cx.read_entity(&bench.view, |view, _| view.shown()).unwrap();
        assert!(near.zoomed && (near.image.center().y - near.view.center().y).abs() < px(1.));
        assert!(level(cx).unwrap().ends_with('%') && !off(cx, "zoom-out"));
        bench.click(cx, "zoom-out");
        assert_eq!(level(cx).as_deref(), Some("Vừa"));
        bench.click(cx, "zoom-level");
        assert_eq!(level(cx).as_deref(), Some("100%"));
        for _ in 0..12 {
            if !off(cx, "zoom-in") {
                bench.click(cx, "zoom-in");
            }
        }
        assert_eq!((level(cx).as_deref(), off(cx, "zoom-in")), (Some("400%"), true));
        bench.click(cx, "zoom-level");
        assert_eq!(level(cx).as_deref(), Some("Vừa"));
    }
}

#[gpui_kit::test]
fn exports_from_one_place(cx: &mut TestAppContext) {
    let bench = two_photos(cx, 960., 640.);
    for tool in &TOOLS[..4] {
        bench.click(cx, *tool);
        for id in ["output", "reset", "export"] {
            let bounds = bench.find(cx, id).unwrap_or_else(|| panic!("thiếu {id}")).bounds();
            assert!(f32::from(bounds.bottom()) <= 640., "{id}: {bounds:?}");
        }
    }
    let summary = |cx: &mut TestAppContext| bench.find(cx, "output").unwrap().description().unwrap().to_owned();
    assert_eq!(summary(cx), "Đầy đủ, kèm thông tin chụp");
    assert!(!has(&bench, cx, "size-share"));
    bench.click(cx, "output");
    bench.click(cx, "size-share");
    bench.click(cx, "info-drop");
    assert_eq!(summary(cx), "Đăng mạng, không kèm thông tin chụp");
    assert!(f32::from(bench.find(cx, "export").unwrap().bounds().bottom()) <= 640.);
    bench.click(cx, "output");
    assert!(!has(&bench, cx, "size-share"));
    assert_eq!(bench.find(cx, "export").unwrap().label(), Some("Xuất ảnh để đăng mạng"));

    // Chọn nhiều ảnh thì vẫn có áp kiểu và xuất cả bộ.
    bench.press(cx, "cmd-a");
    assert_eq!(bench.find(cx, "apply").unwrap().label(), Some("Áp kiểu này cho 1 ảnh"));
    assert_eq!(bench.find(cx, "export").unwrap().label(), Some("Xuất 2 ảnh để đăng mạng"));

    // Đang cắt thì đáy bảng là Bỏ và Xong.
    bench.press(cx, "escape");
    bench.click(cx, "tool-crop");
    assert!(!has(&bench, cx, "export") && has(&bench, cx, "finish-crop"));
}

#[gpui_kit::test]
fn everything_fits(cx: &mut TestAppContext) {
    let mut setup = Setup::new().window(960., 640.);
    for n in 1..=6 {
        setup = setup.photo(&format!("IMG_{n}.JPG"), n);
    }
    let bench = setup.open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    let foot = bench.find(cx, "picking").unwrap().bounds().top();
    let whole = (1..=6).filter_map(|n| bench.find(cx, format!("photo-IMG_{n}")));
    assert!(whole.filter(|photo| photo.bounds().bottom() <= foot).count() >= 3, "phải thấy trọn ba ảnh");
    for id in ["folder", "picking", "show-shortcuts", "language-vi", "language-en"] {
        let bounds = bench.find(cx, id).unwrap_or_else(|| panic!("thiếu {id}")).bounds();
        assert!(f32::from(bounds.right()) <= 132. && f32::from(bounds.bottom()) <= 640., "{id}: {bounds:?}");
    }

    // Khay phim một hàng: chọn màu ở xa thì nó cuộn vào tầm nhìn.
    let panel = bench.find(cx, "panel").unwrap().bounds().left();
    for (key, film) in [("9", "film-acros"), ("0", "film-none")] {
        bench.press(cx, key);
        bench.frame(cx);
        let bounds = bench.find(cx, film).unwrap_or_else(|| panic!("thiếu {film}")).bounds();
        assert!(bounds.left() >= px(132.) && bounds.right() <= panel, "{film}: {bounds:?}");
    }
    let rows: Vec<_> = ["film-none", "film-provia"].map(|id| bench.find(cx, id).unwrap().bounds().top()).into();
    assert_eq!(rows[0], rows[1]);

    // Ở cửa sổ mở sẵn, mục Màu có hai kiểu đã lưu vẫn không phải cuộn.
    let bench = two_photos(cx, 1440., 900.);
    for name in ["Một", "Hai"] {
        bench.press(cx, "]");
        bench.click(cx, "save-look");
        bench.act(cx, |window, cx| gpui_kit::test::TestWindowExt::input(window, name, cx));
        bench.press(cx, "enter");
        bench.wait(cx, "đã lưu", |view| view.notice("look").is_some_and(|n| n.text.vi.contains(name)));
        bench.click(cx, "close-look");
    }
    let (panel, save) = (bench.find(cx, "panel").unwrap().bounds(), bench.find(cx, "save-look").unwrap().bounds());
    assert!(has(&bench, cx, "look-1") && save.bottom() <= panel.bottom(), "{save:?} ngoài {panel:?}");
}

#[gpui_kit::test]
fn title_bar_has_no_words(cx: &mut TestAppContext) {
    assert!(crate::window_options(Default::default()).titlebar.unwrap().appears_transparent);
    let first = Setup::new().open_with(cx, crate::settings::Settings::default());
    first.frame(cx);
    for (bench, below) in [(first, "language-vi"), (two_photos(cx, 960., 640.), "folder")] {
        let bar = bench.find(cx, "title-bar").expect("thiếu thanh tiêu đề").bounds();
        assert_eq!(f32::from(bar.top()), 0.);
        // Thanh cao đủ cho ba nút của macOS, không có chữ, và không đè lên nút nào.
        let texts = cx.update_window(bench.window, |_, window, _| gpui_kit::base::test_support::texts(window)).unwrap();
        let words: Vec<_> = texts.iter().filter(|text| text.bounds().top() < bar.bottom()).map(|t| t.text()).collect();
        assert!(words.is_empty(), "{words:?}");
        assert!(bench.find(cx, below).unwrap().bounds().top() >= bar.bottom());
    }
}

#[gpui_kit::test]
fn naming_a_look_is_in_view_at_the_smallest_window(cx: &mut TestAppContext) {
    let bench = two_photos(cx, 960., 640.);
    bench.press(cx, "]");
    // Người dùng cuộn xuống để thấy nút lưu.
    bench.act(cx, |_, cx| bench.view.read(cx).panel_scroll.scroll_to_bottom());
    bench.frame(cx);
    bench.click(cx, "save-look");
    bench.frame(cx);
    bench.frame(cx);
    let panel = bench.find(cx, "panel").unwrap().bounds();
    for id in ["look-name", "keep-name"] {
        let bounds = bench.find(cx, id).unwrap_or_else(|| panic!("thiếu {id}")).bounds();
        assert!(bounds.top() >= panel.top() && bounds.bottom() <= panel.bottom(), "{id}: {bounds:?} ngoài {panel:?}");
    }
}
