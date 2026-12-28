//! US4: phóng to 100% để soi nét.

use gpui_kit::{
    AppContext as _, Bounds, InputEvent as _, Modifiers, PinchEvent, Pixels, PlatformInput, Point, ScrollDelta,
    ScrollEvent, TestAppContext, point, px,
    test::{ClickOptions, TestEventExt as _, TestWindowExt as _},
};

use crate::{
    test_support::{Bench, Setup},
    zoom::Shown,
};

/// Cửa sổ test có màn hình Retina: hai điểm vật lý trên một điểm.
const SCALE: f32 = 2.;

fn shown(bench: &Bench, cx: &mut TestAppContext) -> Shown {
    bench.frame(cx);
    cx.read_entity(&bench.view, |view, _| view.shown()).expect("ảnh đang hiện")
}

fn double_click(bench: &Bench, cx: &mut TestAppContext, at: Point<Pixels>) {
    let origin = bench.find(cx, "picture").unwrap().bounds().origin;
    let options = ClickOptions::new().with_count(2).with_offset(at - origin);
    bench.act(cx, |window, cx| window.click_with_options("picture", options, cx));
}

/// Điểm trên màn hình ứng với một chỗ trên ảnh, tính theo phần của ảnh.
fn spot(image: Bounds<Pixels>, x: f32, y: f32) -> Point<Pixels> {
    image.origin + point(image.size.width * x, image.size.height * y)
}

fn close_to(a: Point<Pixels>, b: Point<Pixels>) -> bool {
    f32::from((a.x - b.x).abs()) <= 1. && f32::from((a.y - b.y).abs()) <= 1.
}

fn open_large(cx: &mut TestAppContext) -> Bench {
    let bench = Setup::new().large_photo("IMG_1.JPG", 1).large_photo("IMG_2.JPG", 2).open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    bench
}

#[gpui_kit::test]
fn zooms_to_the_spot(cx: &mut TestAppContext) {
    let bench = open_large(cx);
    let fit = shown(&bench, cx);
    assert!(fit.image.size.width <= fit.view.size.width && !fit.zoomed);

    let at = spot(fit.image, 0.4, 0.5);
    double_click(&bench, cx, at);
    let zoomed = shown(&bench, cx);
    assert!(zoomed.zoomed);
    // Mỗi điểm ảnh của file là một điểm vật lý của màn hình.
    assert_eq!(f32::from(zoomed.image.size.width) * SCALE, 3000.);
    assert_eq!(f32::from(zoomed.image.origin.x * SCALE).fract(), 0., "lệch nửa điểm thì ảnh bị nhoè");
    assert!(close_to(spot(zoomed.image, 0.4, 0.5), zoomed.view.center()), "{zoomed:?}");
    bench.wait(cx, "bản đủ nét", |view| view.is_sharp());
    let size = cx.read_entity(&bench.view, |view, _| view.picture().unwrap().size(0));
    assert_eq!((size.width.0, size.height.0), (3000, 2000));

    double_click(&bench, cx, zoomed.view.center());
    assert_eq!(shown(&bench, cx), fit);
    bench.wait(cx, "bỏ bản cỡ đầy đủ", |view| !view.has_full());

    bench.press(cx, "z");
    let middle = shown(&bench, cx);
    assert!(close_to(spot(middle.image, 0.5, 0.5), middle.view.center()));
    bench.press(cx, "z");
    assert_eq!(shown(&bench, cx), fit);
}

#[gpui_kit::test]
fn panning_stops_at_the_edge(cx: &mut TestAppContext) {
    let bench = open_large(cx);
    bench.press(cx, "z");
    let start = shown(&bench, cx);
    let middle = start.view.center();
    let drag = |cx: &mut TestAppContext, x: f32, y: f32| {
        bench.act(cx, |window, cx| window.drag(middle, middle + point(px(x), px(y)), cx));
    };
    drag(cx, 40., 30.);
    assert!(close_to(shown(&bench, cx).image.origin, start.image.origin + point(px(40.), px(30.))));

    // Kéo quá tay nhiều lần thì dừng ở mép, và kéo ngược lại là đi ngay.
    for _ in 0..5 {
        drag(cx, 300., 300.);
    }
    let corner = shown(&bench, cx);
    assert_eq!(corner.image.origin, corner.view.origin);
    drag(cx, -20., 0.);
    assert!(close_to(shown(&bench, cx).image.origin, corner.image.origin - point(px(20.), px(0.))));

    // Cuộn hai ngón tay.
    let scroll = |cx: &mut TestAppContext, x: f32, y: f32| {
        bench.act(cx, |window, cx| window.scroll("picture", ScrollDelta::Pixels(point(px(x), px(y))), cx));
    };
    scroll(cx, 0., -50.);
    assert!(close_to(shown(&bench, cx).image.origin, corner.image.origin - point(px(20.), px(50.))));
    scroll(cx, -9000., -9000.);
    let end = shown(&bench, cx);
    assert!(close_to(end.image.bottom_right(), end.view.bottom_right()));

    // Thả chuột rồi thì di chuột không kéo ảnh nữa.
    bench.act(cx, |window, cx| window.pointer_move(middle, None, cx));
    assert_eq!(shown(&bench, cx), end);

    // Ảnh nhỏ hơn khung: nằm giữa, đúng kích thước thật, không kéo được.
    let small = Setup::new().photo("IMG_1.JPG", 1).open(cx);
    small.wait(cx, "ảnh nhỏ", |view| view.is_ready());
    let fit = shown(&small, cx);
    assert_eq!(f32::from(fit.image.size.width) * SCALE, 300.);
    small.press(cx, "z");
    let zoomed = shown(&small, cx);
    assert_eq!(zoomed.image.size, fit.image.size);
    assert!(close_to(zoomed.image.center(), zoomed.view.center()));
    small.act(cx, |window, cx| window.drag(middle, middle + point(px(80.), px(80.)), cx));
    assert_eq!(shown(&small, cx), zoomed);
}

#[gpui_kit::test]
fn zoom_keeps_its_place(cx: &mut TestAppContext) {
    let bench = open_large(cx);
    let at = spot(shown(&bench, cx).image, 0.45, 0.55);
    double_click(&bench, cx, at);
    bench.wait(cx, "bản đủ nét", |view| view.is_sharp());
    let place = shown(&bench, cx);
    let id = |cx: &mut TestAppContext| cx.read_entity(&bench.view, |view, _| view.picture_id());
    let width =
        |cx: &mut TestAppContext| cx.read_entity(&bench.view, |view, _| view.picture().unwrap().size(0).width.0);

    let plain = id(cx);
    bench.click(cx, "film-velvia");
    bench.wait(cx, "màu mới", |view| view.is_settled() && view.picture_id() != plain);
    assert_eq!((shown(&bench, cx), width(cx)), (place, 3000));
    let velvia = id(cx);
    bench.drag(cx, "slider-exposure", &[0.5, 0.6, 0.7]);
    bench.wait(cx, "sáng lên", |view| view.is_settled() && view.picture_id() != velvia);
    assert_eq!((shown(&bench, cx), width(cx)), (place, 3000));

    // Ảnh gốc cũng ở cỡ thật, đúng chỗ đó.
    let edited = id(cx);
    bench.act(cx, |window, cx| window.key_down("\\", false, cx));
    bench.wait(cx, "ảnh gốc đủ nét", |view| view.is_sharp());
    assert_eq!((shown(&bench, cx), width(cx)), (place, 3000));
    assert_ne!(id(cx), edited);
    bench.act(cx, |window, cx| window.key_up("\\", cx));
    assert_eq!(id(cx), edited);

    // Thu về thì thấy cả ảnh với màu mới, không phải màu lúc trước khi phóng.
    bench.press(cx, "z");
    bench.wait(cx, "vừa khung", |view| view.is_settled() && !view.has_full());
    assert!(width(cx) <= 1600);
    assert_ne!(id(cx), plain);

    bench.press(cx, "z");
    assert!(shown(&bench, cx).zoomed);
    bench.click(cx, "photo-IMG_2");
    bench.wait(cx, "ảnh thứ hai", |view| view.is_ready());
    assert!(!shown(&bench, cx).zoomed, "ảnh mới hiện vừa khung");
    assert!(!cx.read_entity(&bench.view, |view, _| view.has_full()));
}

#[gpui_kit::test]
fn zooms_smoothly_at_the_pointer(cx: &mut TestAppContext) {
    let bench = open_large(cx);
    let fit = shown(&bench, cx);
    let level = |shown: &Shown| f32::from(shown.image.size.width) * SCALE / 3000.;
    let send = |cx: &mut TestAppContext, event: PlatformInput| {
        bench.act(cx, |window, cx| {
            window.dispatch_event(event, cx);
        });
    };
    let pinch = |cx: &mut TestAppContext, position: Point<Pixels>, delta: f32| {
        send(cx, PinchEvent { position, delta, ..PinchEvent::default() }.to_platform_input());
    };
    let scroll = |cx: &mut TestAppContext, position: Point<Pixels>, delta: ScrollDelta, platform: bool| {
        let modifiers = Modifiers { platform, ..Modifiers::default() };
        send(cx, ScrollEvent { position, delta, modifiers, ..ScrollEvent::default() }.to_platform_input());
    };

    // Chụm: to dần, chỗ dưới con trỏ đứng yên. Nhiều sự kiện trong một khung hình vẫn cộng đủ.
    // Ở giữa chiều dọc: khi ảnh còn thấp hơn khung thì nó luôn được canh giữa.
    let part = (0.6, 0.5);
    let at = spot(fit.image, part.0, part.1);
    for _ in 0..4 {
        pinch(cx, at, 0.15);
    }
    let near = shown(&bench, cx);
    assert!(near.zoomed && (level(&near) / level(&fit) - 1.15f32.powi(4)).abs() < 0.02, "{near:?}");
    assert!(close_to(spot(near.image, part.0, part.1), at), "{near:?}");

    // Bánh xe chuột cũng vậy, và dừng ở 400%.
    scroll(cx, at, ScrollDelta::Lines(point(0., 1.)), false);
    let wheel = shown(&bench, cx);
    assert!(level(&wheel) > level(&near) && close_to(spot(wheel.image, part.0, part.1), at));
    for _ in 0..40 {
        scroll(cx, at, ScrollDelta::Lines(point(0., 3.)), false);
    }
    let most = shown(&bench, cx);
    assert!((level(&most) - 4.).abs() < 0.01, "{}", level(&most));
    bench.wait(cx, "bản đủ nét", |view| view.is_sharp());

    // Hai ngón trên trackpad là dời ảnh; thêm ⌘ mới là phóng.
    scroll(cx, at, ScrollDelta::Pixels(point(px(0.), px(-30.))), false);
    let moved = shown(&bench, cx);
    assert_eq!(moved.image.size, most.image.size);
    assert!(close_to(moved.image.origin, most.image.origin - point(px(0.), px(30.))));
    scroll(cx, at, ScrollDelta::Pixels(point(px(0.), px(-30.))), true);
    assert!(level(&shown(&bench, cx)) < 4.);

    // Thu hết cỡ là vừa khung, và thôi giữ bản cỡ đầy đủ.
    for _ in 0..40 {
        scroll(cx, at, ScrollDelta::Lines(point(0., -3.)), false);
    }
    assert_eq!(shown(&bench, cx), fit);
    bench.wait(cx, "bỏ bản cỡ đầy đủ", |view| !view.has_full());
    // Đang vừa khung thì cuộn hay thu nhỏ thêm không làm gì.
    scroll(cx, at, ScrollDelta::Pixels(point(px(0.), px(-30.))), false);
    pinch(cx, at, -0.2);
    assert_eq!(shown(&bench, cx), fit);

    // Bấm Z ở mức bất kỳ là về vừa khung.
    pinch(cx, at, 0.3);
    assert!(shown(&bench, cx).zoomed);
    bench.press(cx, "z");
    assert_eq!(shown(&bench, cx), fit);

    // Đang cắt thì không phóng.
    bench.press(cx, "c");
    let cropping = shown(&bench, cx);
    pinch(cx, at, 0.5);
    assert_eq!(shown(&bench, cx), cropping);
}
