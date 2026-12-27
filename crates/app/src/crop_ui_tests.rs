//! Spec 004, story 1: cắt, xoay và làm thẳng.

use std::fs;

use gpui_kit::{
    AppContext as _, Bounds, MouseButton, Pixels, Point, TestAppContext, point, px, test::TestEventExt as _,
};
use mau_phim_core::{crop::Crop, edits};

use crate::{
    notices::Kind,
    test_support::{Bench, Setup},
};

fn crop(bench: &Bench, cx: &mut TestAppContext) -> Crop {
    cx.read_entity(&bench.view, |view, _| view.params().crop)
}

fn frame(bench: &Bench, cx: &mut TestAppContext) -> Bounds<Pixels> {
    cx.read_entity(&bench.view, |view, _| view.crop_frame()).expect("đang ở chế độ cắt")
}

fn is_cropping(bench: &Bench, cx: &mut TestAppContext) -> bool {
    cx.read_entity(&bench.view, |view, _| view.crop_frame().is_some())
}

fn drag(bench: &Bench, cx: &mut TestAppContext, from: Point<Pixels>, by: (f32, f32)) {
    let to = from + point(px(by.0), px(by.1));
    bench.act(cx, |window, cx| window.pointer_down(from, MouseButton::Left, cx));
    for at in [from + (to - from) / 2., to] {
        bench.act(cx, |window, cx| window.pointer_move(at, Some(MouseButton::Left), cx));
    }
    bench.act(cx, |window, cx| window.pointer_up(to, MouseButton::Left, cx));
}

fn settled(bench: &Bench, cx: &mut TestAppContext) {
    bench.wait(cx, "dựng xong", |view| view.is_settled());
}

fn close_to(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.02
}

#[gpui_kit::test]
fn crops_a_photo(cx: &mut TestAppContext) {
    let bench = Setup::new().large_photo("IMG_1.JPG", 1).open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());

    // Vào bằng nút: thấy cả ảnh, các tỉ lệ, và khung bằng cả ảnh.
    bench.click(cx, "start-crop");
    settled(&bench, cx);
    for id in ["ratio-free", "ratio-original", "ratio-1-1", "ratio-5-4", "ratio-3-2", "ratio-16-9", "slider-angle"] {
        assert!(bench.find(cx, id).is_some_and(|e| e.visible()), "thiếu {id}");
    }
    let whole = frame(&bench, cx);
    assert!(close_to(f32::from(whole.size.width / whole.size.height), 1.5));

    // Kéo góc dưới phải vào trong, rồi kéo cả khung ra quá mép.
    drag(
        &bench,
        cx,
        whole.bottom_right() - point(px(2.), px(2.)),
        (-f32::from(whole.size.width) / 2., -f32::from(whole.size.height) / 4.),
    );
    let part = frame(&bench, cx);
    assert!(close_to(f32::from(part.size.width / whole.size.width), 0.5));
    assert!(close_to(f32::from(part.size.height / whole.size.height), 0.75));
    drag(&bench, cx, part.center(), (600., 10.));
    let moved = frame(&bench, cx);
    assert!((moved.right() - whole.right()).abs() < px(2.) && moved.size.width == part.size.width, "{moved:?}");
    assert!((moved.top() - part.top() - px(10.)).abs() < px(1.), "chạm mép phải vẫn trượt xuống được");

    // Tỉ lệ vuông, và giữ vuông khi kéo cạnh.
    bench.click(cx, "ratio-1-1");
    let square = frame(&bench, cx);
    assert!(close_to(f32::from(square.size.width / square.size.height), 1.));
    drag(&bench, cx, point(square.left(), square.center().y), (60., 0.));
    let smaller = frame(&bench, cx);
    assert!(smaller.size.width < square.size.width - px(40.));
    assert!(close_to(f32::from(smaller.size.width / smaller.size.height), 1.));
    // 5:4 đổi được sang 4:5.
    bench.click(cx, "ratio-5-4");
    bench.click(cx, "turn-ratio");
    let upright = frame(&bench, cx);
    assert!(close_to(f32::from(upright.size.width / upright.size.height), 0.8));

    // Bỏ thì như chưa có gì; Enter thì nhận.
    bench.press(cx, "escape");
    assert!(!is_cropping(&bench, cx) && crop(&bench, cx).is_none());
    bench.press(cx, "c");
    settled(&bench, cx);
    bench.click(cx, "ratio-1-1");
    bench.drag(cx, "slider-angle", &[0.5, 0.6]);
    settled(&bench, cx);
    let tilted = frame(&bench, cx);
    assert!(tilted.size.width < whole.size.height - px(20.), "nghiêng thì khung tự thu lại");
    bench.press(cx, "enter");
    settled(&bench, cx);
    let kept = crop(&bench, cx);
    assert!(!is_cropping(&bench, cx) && kept.angle > 5. && kept.width < 0.67);
    let shown = cx.read_entity(&bench.view, |view, _| view.shown().unwrap().image.size);
    assert!(close_to(f32::from(shown.width / shown.height), 1.), "ảnh hiện phần đã cắt: {shown:?}");

    // File xuất đúng phần đã thấy.
    let (width, height) = kept.size(3000, 2000);
    let out = bench.folder("out");
    let chosen = out.clone();
    bench.press(cx, "cmd-e");
    cx.simulate_path_prompt_response(move |_| Some(vec![chosen]));
    bench.wait(cx, "xuất xong", |view| view.notice("export").is_some_and(|n| n.kind == Kind::Done));
    let made = image::open(out.join("IMG_1.jpg")).unwrap();
    assert_eq!((made.width() as usize, made.height() as usize), (width, height));

    // Mở lại thì phần bị cắt vẫn còn, và lấy lại được cả ảnh. Hoàn tác là một bước.
    bench.press(cx, "c");
    settled(&bench, cx);
    assert!(frame(&bench, cx).size.width < whole.size.width);
    bench.click(cx, "uncrop");
    bench.click(cx, "finish-crop");
    assert!(crop(&bench, cx).is_none());
    bench.press(cx, "cmd-z");
    assert_eq!(crop(&bench, cx), kept);
    bench.press(cx, "cmd-z");
    assert!(crop(&bench, cx).is_none());
}

#[gpui_kit::test]
fn the_frame_belongs_to_its_photo(cx: &mut TestAppContext) {
    let bench = Setup::new().photo("IMG_1.JPG", 1).photo("IMG_2.JPG", 2).open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());

    // Xoay thẳng bằng phím tắt.
    bench.press(cx, "cmd-]");
    settled(&bench, cx);
    assert_eq!(crop(&bench, cx).turns, 1);
    let shown = cx.read_entity(&bench.view, |view, _| view.shown().unwrap().image.size);
    assert!(shown.height > shown.width);
    bench.press(cx, "cmd-[");
    assert!(crop(&bench, cx).is_none());

    // Đang phóng to thì vào cắt là thu về; phím số và mũi tên không còn là của ảnh.
    bench.press(cx, "z");
    bench.press(cx, "c");
    settled(&bench, cx);
    assert!(cx.read_entity(&bench.view, |view, _| !view.is_zoomed()));
    bench.press(cx, "3");
    bench.press(cx, "right");
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.params().film), "none");
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.current_name()).as_deref(), Some("IMG_1"));

    // Đổi ảnh khi đang cắt: khung đang chọn được giữ.
    bench.click(cx, "ratio-1-1");
    bench.click(cx, "photo-IMG_2");
    bench.wait(cx, "ảnh thứ hai", |view| view.current_name().as_deref() == Some("IMG_2") && view.is_ready());
    assert!(!is_cropping(&bench, cx) && crop(&bench, cx).is_none());
    bench.press(cx, "2");
    bench.press(cx, "cmd-c");
    bench.press(cx, "left");
    bench.wait(cx, "ảnh đầu tiên", |view| view.current_name().as_deref() == Some("IMG_1") && view.is_ready());
    let square = crop(&bench, cx);
    assert!(close_to(square.width, 2. / 3.) && square.height == 1.);

    // Dán, nhờ AI, rồi áp cho cả bộ: khung của từng ảnh đứng yên.
    bench.press(cx, "cmd-v");
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.params().film), "velvia");
    assert_eq!(crop(&bench, cx), square);
    bench.press(cx, "cmd-enter");
    bench.click(cx, "agree");
    bench.wait(cx, "AI trả lời", |view| view.reason().is_some());
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.params().film), "nostalgic-neg");
    assert_eq!(crop(&bench, cx), square);
    bench.press(cx, "cmd-a");
    bench.click(cx, "apply");
    bench.wait(cx, "áp xong", |view| view.notice("apply").is_some_and(|n| n.kind == Kind::Done));
    let saved = |name: &str| edits::load(&bench.photos().join(name)).unwrap().unwrap().params;
    let other = saved("IMG_2.JPG");
    assert!(other.film == "nostalgic-neg" && other.crop.is_none());
    bench.wait(cx, "lưu", |view| view.saver.is_empty());
    assert_eq!(saved("IMG_1.JPG").crop, square);
    assert!(fs::metadata(bench.photos().join("IMG_1.JPG")).unwrap().len() > 0);
}
