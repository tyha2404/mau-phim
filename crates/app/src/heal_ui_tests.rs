//! Spec 009: xoá vết nhỏ.

use gpui_kit::{
    AppContext as _, InputEvent as _, MouseButton, MouseDownEvent, MouseUpEvent, Pixels, Point, TestAppContext, point,
    px,
    test::{ClickOptions, TestEventExt as _, TestWindowExt as _},
};
use mau_phim_core::{
    crop::Crop,
    edits::Params,
    heal::{MOST, Spot},
};

use crate::{
    notices::Kind,
    test_support::{Bench, Setup},
};

fn spots(bench: &Bench, cx: &mut TestAppContext) -> Vec<Spot> {
    cx.read_entity(&bench.view, |view, _| view.params().spots)
}

/// Ảnh trời chuyển sắc có vài đốm đen, mở sẵn nhóm "Xoá vết".
fn open(cx: &mut TestAppContext) -> Bench {
    let setup = Setup::new();
    for (name, dots) in [("IMG_1.JPG", vec![(600, 400), (900, 500)]), ("IMG_2.JPG", vec![])] {
        let image = image::RgbImage::from_fn(1500, 1000, |x, y| {
            let dot = dots.iter().any(|(a, b)| x.abs_diff(*a).pow(2) + y.abs_diff(*b).pow(2) < 64);
            image::Rgb(if dot { [20; 3] } else { [90 + (y / 20) as u8, 140, 200 - (x / 50) as u8] })
        });
        image.save(setup.photos().join(name)).unwrap();
    }
    let bench = setup.open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    bench.scroll(cx, "panel", -400.);
    bench.click(cx, "heal");
    bench.scroll(cx, "panel", -3000.);
    bench
}

/// Chỗ trên màn hình của một điểm ảnh, khi ảnh chưa cắt.
fn place(bench: &Bench, cx: &mut TestAppContext, x: f32, y: f32) -> Point<Pixels> {
    bench.frame(cx);
    let image = cx.read_entity(&bench.view, |view, _| view.shown()).unwrap().image;
    image.origin + point(image.size.width * (x / 1500.), image.size.height * (y / 1000.))
}

fn click(bench: &Bench, cx: &mut TestAppContext, at: Point<Pixels>, count: usize) {
    let origin = bench.find(cx, "picture").unwrap().bounds().origin;
    let options = ClickOptions::new().with_count(count).with_offset(at - origin);
    bench.act(cx, |window, cx| window.click_with_options("picture", options, cx));
    bench.frame(cx);
}

#[gpui_kit::test]
fn heals_with_a_click(cx: &mut TestAppContext) {
    let bench = open(cx);
    let before = cx.read_entity(&bench.view, |view, _| view.picture_id());
    let at = place(&bench, cx, 600., 400.);
    click(&bench, cx, at, 1);
    bench.wait(cx, "ảnh đổi", |view| view.is_settled() && view.picture_id() != before);
    let first = spots(&bench, cx);
    assert_eq!(first.len(), 1);
    let away = (first[0].centre[0] - 600. / 1500.).hypot(first[0].centre[1] - 400. / 1500.);
    assert!(away < 0.002, "{first:?}");

    // Bấm đúp theo thói quen: chỉ xoá một vết, không phóng, không bỏ lại.
    let other = place(&bench, cx, 900., 500.);
    click(&bench, cx, other, 1);
    bench.wait(cx, "vết thứ hai", |view| view.params().spots.len() == 2);
    bench.act(cx, |window, cx| {
        let (button, position, click_count) = (MouseButton::Left, other, 2);
        let down = MouseDownEvent { button, position, click_count, ..MouseDownEvent::default() };
        window.dispatch_event(down.to_platform_input(), cx);
        let up = MouseUpEvent { button, position, click_count, ..MouseUpEvent::default() };
        window.dispatch_event(up.to_platform_input(), cx);
    });
    bench.frame(cx);
    assert_eq!(spots(&bench, cx).len(), 2);
    assert!(!cx.read_entity(&bench.view, |view, _| view.shown()).unwrap().zoomed);
    bench.press(cx, "cmd-z");
    assert_eq!(spots(&bench, cx), first);

    // Đang phóng: kéo thì dời ảnh, bấm thì xoá.
    bench.press(cx, "z");
    let from = cx.read_entity(&bench.view, |view, _| view.shown()).unwrap();
    let middle = from.view.center();
    bench.act(cx, |window, cx| window.pointer_down(middle, MouseButton::Left, cx));
    for step in [20., 60.] {
        let to = middle + point(px(step), px(0.));
        bench.act(cx, |window, cx| window.pointer_move(to, Some(MouseButton::Left), cx));
    }
    bench.act(cx, |window, cx| window.pointer_up(middle + point(px(60.), px(0.)), MouseButton::Left, cx));
    bench.frame(cx);
    assert_eq!(spots(&bench, cx), first);
    click(&bench, cx, middle, 1);
    bench.wait(cx, "xoá khi phóng", |view| view.params().spots.len() == 2);
    bench.press(cx, "z");

    // Gập nhóm thì bấm đúp lại là phóng to.
    bench.click(cx, "heal");
    let at = place(&bench, cx, 300., 300.);
    click(&bench, cx, at, 1);
    assert_eq!(spots(&bench, cx).len(), 2);
    click(&bench, cx, at, 2);
    assert!(cx.read_entity(&bench.view, |view, _| view.shown()).unwrap().zoomed);
}

#[gpui_kit::test]
fn healing_can_be_corrected(cx: &mut TestAppContext) {
    let bench = open(cx);
    bench.click(cx, "heal-large");
    let at = place(&bench, cx, 600., 400.);
    click(&bench, cx, at, 1);
    bench.wait(cx, "xoá", |view| view.params().spots.len() == 1);
    let first = spots(&bench, cx)[0];

    // Lấp bằng chỗ khác: cùng vết, khác chỗ lấy mẫu.
    bench.scroll(cx, "panel", -3000.);
    bench.click(cx, "heal-again");
    bench.wait(cx, "chỗ khác", |view| view.params().spots[0] != first);
    let second = spots(&bench, cx)[0];
    assert_eq!((second.centre, second.radius), (first.centre, first.radius));
    bench.click(cx, "heal-again");
    bench.wait(cx, "chỗ khác nữa", |view| ![first, second].contains(&view.params().spots[0]));

    // Cỡ mới chỉ dùng cho lần bấm sau. Bấm vào vòng thì lấy lại đúng vết đó.
    bench.click(cx, "heal-small");
    let other = place(&bench, cx, 900., 500.);
    click(&bench, cx, other, 1);
    bench.wait(cx, "vết thứ hai", |view| view.params().spots.len() == 2);
    let both = spots(&bench, cx);
    assert!(both[1].radius < both[0].radius / 2.);
    click(&bench, cx, at + point(px(4.), px(0.)), 1);
    assert_eq!(spots(&bench, cx), [both[1]]);

    // Ảnh khác không nhận vết theo kiểu chỉnh.
    bench.press(cx, "2");
    bench.press(cx, "cmd-c");
    bench.press(cx, "right");
    bench.wait(cx, "ảnh sau", |view| view.is_ready());
    bench.press(cx, "cmd-v");
    let pasted = cx.read_entity(&bench.view, |view, _| view.params());
    assert!(pasted.film == "velvia" && pasted.spots.is_empty());

    // Trên ảnh đã xoay và cắt, vết nằm đúng chỗ đã bấm.
    let crop = Crop { x: 0.1, y: 0.2, width: 0.7, height: 0.6, turns: 1, ..Crop::default() };
    cx.update_entity(&bench.view, |view, cx| view.change(Params { crop, ..view.params() }, cx));
    bench.wait(cx, "cắt", |view| view.is_settled());
    let image = cx.read_entity(&bench.view, |view, _| view.shown()).unwrap().image;
    click(&bench, cx, image.origin + point(image.size.width * 0.25, image.size.height * 0.5), 1);
    bench.wait(cx, "xoá", |view| view.params().spots.len() == 1);
    let shown = mau_phim_core::crop::Map::new(&crop, 1500, 1000).shown(spots(&bench, cx)[0].centre);
    assert!((shown[0] - 0.25).abs() < 0.01 && (shown[1] - 0.5).abs() < 0.01, "{shown:?}");

    // Đủ số vết thì app nói rõ.
    cx.update_entity(&bench.view, |view, cx| {
        let spots = vec![Spot { centre: [0.1, 0.1], radius: 0.005, from: [0.2, 0.1] }; MOST];
        view.change(Params { spots, ..view.params() }, cx);
    });
    bench.wait(cx, "đủ vết", |view| view.is_settled());
    click(&bench, cx, image.center(), 1);
    assert_eq!(spots(&bench, cx).len(), MOST);
    assert!(cx.read_entity(&bench.view, |view, _| view.notice("heal").is_some_and(|n| n.kind == Kind::Error)));
    bench.scroll(cx, "panel", -3000.);
    bench.click(cx, "heal-clear");
    assert!(spots(&bench, cx).is_empty());
}
