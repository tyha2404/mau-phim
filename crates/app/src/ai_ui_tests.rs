//! US1/AC4: AI kéo các thanh. `claude` ở đây luôn là chương trình giả.

use std::fs;

use gpui_kit::{AppContext as _, TestAppContext, test::TestWindowExt as _};

use crate::{
    settings::Settings,
    test_support::{Bench, Setup},
};

fn calls(bench: &Bench) -> Vec<String> {
    let log = fs::read_to_string(bench.photos().with_file_name("calls.jsonl")).unwrap_or_default();
    log.lines().map(String::from).collect()
}

fn wish(bench: &Bench, cx: &mut TestAppContext, text: &str) {
    bench.click(cx, "wish");
    bench.press(cx, "cmd-a");
    bench.act(cx, |window, cx| window.input(text, cx));
}

fn exposure(bench: &Bench, cx: &mut TestAppContext) -> f32 {
    cx.read_entity(&bench.view, |view, _| view.params().exposure)
}

fn film(bench: &Bench, cx: &mut TestAppContext) -> String {
    cx.read_entity(&bench.view, |view, _| view.params().film)
}

#[gpui_kit::test]
fn ai_moves_the_sliders(cx: &mut TestAppContext) {
    let bench = Setup::new().photo("IMG_1.JPG", 1).open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    bench.drag(cx, "slider-exposure", &[0.5, 0.4]);
    let mine = exposure(&bench, cx);
    assert!(mine < 0.0);

    // Lần đầu phải hỏi, và không đồng ý thì không gửi gì.
    wish(&bench, cx, "ấm, hoài cổ");
    bench.click(cx, "ask-ai");
    assert!(bench.find(cx, "consent").is_some());
    bench.click(cx, "decline");
    assert!(bench.find(cx, "consent").is_none());
    assert!(calls(&bench).is_empty());
    bench.click(cx, "ask-ai");
    bench.press(cx, "escape");
    assert!(bench.find(cx, "consent").is_none() && calls(&bench).is_empty());

    bench.click(cx, "ask-ai");
    bench.click(cx, "agree");
    bench.wait(cx, "AI trả lời", |view| view.reason().is_some());
    let reason = cx.read_entity(&bench.view, |view, _| view.reason());
    assert_eq!(reason.unwrap(), "Ảnh hơi tối và lạnh, nên thêm sáng và chút ấm.");
    assert_eq!((film(&bench, cx).as_str(), exposure(&bench, cx)), ("nostalgic-neg", 0.4));
    let marks = cx.read_entity(&bench.view, |view, _| view.marks());
    assert!(marks.iter().any(|(slider, was)| slider.id() == "exposure" && *was == mine));
    assert_eq!(marks.len(), 6);
    assert!(calls(&bench)[0].contains("hoài cổ") || calls(&bench)[0].contains("ho\\u00e0i"));

    // Sửa một thanh thì chỉ thanh đó hết là của AI; hoàn tác hai lần là về trước khi nhờ AI.
    bench.drag(cx, "slider-exposure", &[0.6, 0.7]);
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.marks().len()), 5);
    bench.press(cx, "cmd-z");
    bench.click(cx, "undo-ai");
    assert_eq!((film(&bench, cx).as_str(), exposure(&bench, cx)), ("none", mine));

    // Đã đồng ý thì không hỏi lại; lỗi thì nói cách xử lý và giữ nguyên thông số. Enter cũng là gửi.
    wish(&bench, cx, "thử-đăng-nhập");
    bench.press(cx, "enter");
    assert!(bench.find(cx, "consent").is_none());
    bench.wait(cx, "lỗi đăng nhập", |view| view.ai_problem().is_some());
    assert!(cx.read_entity(&bench.view, |view, _| view.ai_problem()).unwrap().contains("đăng nhập"));
    assert!(bench.find(cx, "copy-command").is_some());
    assert_eq!(exposure(&bench, cx), mine);

    // Vị trí cũ của thanh vẫn còn sau khi mở lại app.
    wish(&bench, cx, "ấm");
    bench.click(cx, "ask-ai");
    bench.wait(cx, "AI trả lời", |view| view.reason().is_some());
    let photo = bench.photos().join("IMG_1.JPG");
    let saved = || mau_phim_core::edits::load(&photo).unwrap().is_some_and(|edit| edit.params.film == "nostalgic-neg");
    bench.wait(cx, "đã lưu", |_| saved());
    let settings = Settings { folder: Some(bench.photos()), ..Settings::default() };
    let again = Setup::new().open_with(cx, settings);
    again.wait(cx, "mở lại", |view| view.is_ready());
    let marks = cx.read_entity(&again.view, |view, _| view.marks());
    assert!(marks.iter().any(|(slider, was)| slider.id() == "exposure" && *was == mine));
}

#[gpui_kit::test]
fn ai_moves_the_sliders_of_its_own_photo(cx: &mut TestAppContext) {
    let bench = Setup::new().photo("IMG_1.JPG", 1).photo("IMG_2.JPG", 2).open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    wish(&bench, cx, "thử-chậm");
    bench.click(cx, "ask-ai");
    bench.click(cx, "agree");
    assert_eq!(bench.find(cx, "ask-ai").unwrap().disabled(), Some(true));
    // Sang ảnh khác trong lúc chờ: câu trả lời vẫn về đúng ảnh của nó.
    bench.click(cx, "photo-IMG_2");
    bench.wait(cx, "ảnh thứ hai", |view| view.is_ready());
    assert_eq!(bench.find(cx, "ask-ai").unwrap().label(), Some("AI đang chỉnh IMG_1…"));
    bench.press(cx, "cmd-enter");
    bench.wait(cx, "AI trả lời", |view| !view.is_asking());
    assert_eq!((film(&bench, cx).as_str(), exposure(&bench, cx)), ("none", 0.0));
    // Một yêu cầu: lượt chỉnh và lượt xem lại.
    assert_eq!(calls(&bench).len(), 2);
    bench.click(cx, "photo-IMG_1");
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    assert_eq!((film(&bench, cx).as_str(), exposure(&bench, cx)), ("nostalgic-neg", 0.4));
}

#[gpui_kit::test]
fn ai_moves_the_sliders_only_with_claude(cx: &mut TestAppContext) {
    let bench = Setup::new().without_claude().photo("IMG_1.JPG", 1).open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    bench.click(cx, "ask-ai");
    bench.click(cx, "agree");
    bench.wait(cx, "hướng dẫn cài", |view| view.ai_problem().is_some());
    assert!(cx.read_entity(&bench.view, |view, _| view.ai_problem()).unwrap().contains("chưa có Claude Code"));
    bench.click(cx, "copy-command");
    let copied = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.unwrap(), "curl -fsSL https://claude.ai/install.sh | bash");
}

/// Chữ của từng lượt gọi AI.
fn texts(bench: &Bench) -> Vec<String> {
    let text =
        |line: &String| serde_json::from_str::<serde_json::Value>(line).unwrap()["text"].as_str().unwrap().into();
    calls(bench).iter().map(text).collect()
}

fn params(bench: &Bench, cx: &mut TestAppContext) -> mau_phim_core::edits::Params {
    cx.read_entity(&bench.view, |view, _| view.params())
}

#[gpui_kit::test]
fn ai_shows_its_work(cx: &mut TestAppContext) {
    let bench = Setup::new().photo("IMG_1.JPG", 1).open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    let untouched = params(&bench, cx);

    // Đang xem lại thì nói ra, và dừng được: ảnh giữ nguyên, câu trả lời đến muộn bị bỏ.
    wish(&bench, cx, "thử-đủ thử-xem-chậm");
    bench.click(cx, "ask-ai");
    bench.click(cx, "agree");
    let view = bench.view.clone();
    bench.wait(cx, "xem lại", |view| view.ai_step() == 2);
    assert_eq!(bench.find(cx, "ask-ai").unwrap().label(), Some("AI đang xem lại bản vừa chỉnh…"));
    bench.click(cx, "stop-ai");
    assert!(!cx.read_entity(&view, |view, _| view.is_asking()));
    assert!(bench.find(cx, "stop-ai").is_none());
    let stopped = std::time::Instant::now();
    bench.wait(cx, "tiến trình cũ đã tắt", |_| stopped.elapsed().as_millis() > 2500);
    assert_eq!(params(&bench, cx), untouched);

    // Mọi công cụ AI đặt đều lên ảnh, được đánh dấu, và một lần hoàn tác bỏ hết.
    wish(&bench, cx, "thử-đủ");
    bench.click(cx, "ask-ai");
    bench.wait(cx, "AI trả lời", |view| view.reason().is_some());
    let got = params(&bench, cx);
    assert_eq!((got.clarity, got.mixer[1][1], got.curves.all.len()), (20.0, -10.0, 3));
    let marks = cx.read_entity(&bench.view, |view, _| view.marks());
    assert!(marks.iter().any(|(slider, _)| slider.id() == "clarity"));
    let extras = bench.find(cx, "ai-extras").expect("phần không có thanh ở mục này").label().unwrap().to_owned();
    assert!(extras.contains("đường cong") && extras.contains("độ rõ"), "{extras}");
    bench.click(cx, "undo-ai");
    assert_eq!(params(&bench, cx), untouched);
}

#[gpui_kit::test]
fn ai_adjusts_what_is_there(cx: &mut TestAppContext) {
    let bench = Setup::new().photo("IMG_1.JPG", 1).open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    assert!(bench.find(cx, "more-warmer").is_none(), "AI chưa chỉnh thì chưa có gì để sửa tiếp");
    bench.click(cx, "ask-ai");
    bench.click(cx, "agree");
    bench.wait(cx, "AI trả lời", |view| view.reason().is_some());
    for id in ["more-brighter", "more-warmer", "more-natural", "more-film"] {
        assert!(bench.find(cx, id).is_some(), "{id}");
    }

    bench.drag(cx, "slider-exposure", &[0.6, 0.8]);
    let mine = params(&bench, cx);
    bench.click(cx, "more-warmer");
    bench.wait(cx, "ấm hơn", |view| !view.is_asking() && view.params().temperature == 35.0);
    let asked = &texts(&bench)[2];
    assert!(asked.contains("SỬA TIẾP") && asked.contains("Ấm hơn"), "{asked}");
    assert!(asked.contains(&format!("\"exposure\":{}", serde_json::json!(mine.exposure))), "{asked}");
    bench.click(cx, "undo-ai");
    assert_eq!(params(&bench, cx), mine);
}

#[gpui_kit::test]
fn asks_again_before_sending_more(cx: &mut TestAppContext) {
    let setup = Setup::new().photo("IMG_1.JPG", 1);
    let settings = Settings { folder: Some(setup.photos()), ai_consent: true, ..Settings::default() };
    let bench = setup.open_with(cx, settings);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    wish(&bench, cx, "kiểu Portra 400");
    bench.click(cx, "ask-ai");
    assert!(bench.find(cx, "consent").is_some(), "đã đồng ý kiểu cũ vẫn được hỏi lại một lần");
    assert!(calls(&bench).is_empty());
    bench.click(cx, "agree");
    bench.wait(cx, "AI trả lời", |view| view.reason().is_some());
    assert!(calls(&bench)[0].contains("\"WebSearch\""));
    bench.press(cx, "cmd-enter");
    assert!(bench.find(cx, "consent").is_none());
    bench.wait(cx, "lần sau", |view| !view.is_asking());
}

#[gpui_kit::test]
fn ways_to_adjust_fit_the_smallest_window(cx: &mut TestAppContext) {
    let setup = Setup::new().window(960., 640.).photo("IMG_1.JPG", 1);
    let settings =
        Settings { folder: Some(setup.photos()), ai_consent: true, ai_consent_review: true, ..Settings::default() };
    let bench = setup.open_with(cx, settings);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    wish(&bench, cx, "thử-đủ");
    bench.click(cx, "ask-ai");
    bench.wait(cx, "AI trả lời", |view| view.reason().is_some());
    for id in ["more-brighter", "more-warmer", "more-natural", "more-film"] {
        let found = bench.find(cx, id).expect(id);
        let corner = found.bounds().bottom_right();
        assert!(found.visible() && f32::from(corner.x) <= 960. && f32::from(corner.y) <= 640., "{id}: {corner:?}");
    }
}
