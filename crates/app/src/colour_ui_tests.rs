//! Spec 004, story 2, 3 và 4: từng màu, đường cong, nét và nhiễu, biểu đồ.

use gpui_kit::{
    AppContext as _, Bounds, ElementId, MouseButton, Pixels, Point, TestAppContext, point,
    test::{ClickOptions, TestEventExt as _, TestWindowExt as _},
};
use mau_phim_core::{curves, edits, edits::Params};

use crate::{
    notices::Kind,
    test_support::{Bench, Setup},
};

fn params(bench: &Bench, cx: &mut TestAppContext) -> Params {
    cx.read_entity(&bench.view, |view, _| view.params())
}

fn settled(bench: &Bench, cx: &mut TestAppContext) {
    bench.wait(cx, "dựng xong", |view| view.is_settled());
}

/// Cuộn bảng tới khi thấy cả phần tử, như người dùng.
fn reach(bench: &Bench, cx: &mut TestAppContext, id: impl Into<ElementId>) -> Bounds<Pixels> {
    let id = id.into();
    for _ in 0..40 {
        let panel = bench.find(cx, "panel").unwrap().bounds();
        let found = bench.find(cx, id.clone()).unwrap_or_else(|| panic!("thiếu {id}")).bounds();
        if found.bottom() > panel.bottom() {
            bench.scroll(cx, "panel", -80.);
        } else if found.top() < panel.top() {
            bench.scroll(cx, "panel", 80.);
        } else {
            return found;
        }
    }
    panic!("không cuộn tới được {id}");
}

fn click(bench: &Bench, cx: &mut TestAppContext, id: &'static str) {
    reach(bench, cx, id);
    bench.click(cx, id);
}

fn slide(bench: &Bench, cx: &mut TestAppContext, id: &'static str, places: &[f32]) {
    reach(bench, cx, id);
    bench.drag(cx, id, places);
}

/// Mở mục Chi tiết rồi mở một nhóm trong đó.
fn open_group(bench: &Bench, cx: &mut TestAppContext, group: &'static str) {
    if bench.find(cx, group).is_none() {
        bench.click(cx, "tool-detail");
    }
    click(bench, cx, group);
}

/// Chỗ trên màn hình của một điểm (vào, ra) trên đường cong.
fn on_curve(bounds: Bounds<Pixels>, x: f32, y: f32) -> Point<Pixels> {
    bounds.origin + point(bounds.size.width * x, bounds.size.height * (1. - y))
}

fn drag(bench: &Bench, cx: &mut TestAppContext, from: Point<Pixels>, to: Point<Pixels>) {
    bench.act(cx, |window, cx| window.pointer_down(from, MouseButton::Left, cx));
    for at in [from + (to - from) / 2., to] {
        bench.act(cx, |window, cx| window.pointer_move(at, Some(MouseButton::Left), cx));
    }
    bench.act(cx, |window, cx| window.pointer_up(to, MouseButton::Left, cx));
}

#[gpui_kit::test]
fn mixes_colours_and_bends_the_curve(cx: &mut TestAppContext) {
    let bench = Setup::new().photo("IMG_1.JPG", 1).open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    // Người mới mở app thì chưa thấy các phần này.
    for id in ["group-mixer", "group-curve", "group-detail", "group-light"] {
        assert!(bench.find(cx, id).is_none(), "{id} phải nằm trong Chi tiết");
    }
    bench.click(cx, "tool-detail");
    assert!(bench.find(cx, "mix-blue").is_none() && bench.find(cx, "curve").is_none(), "các nhóm đang gập");

    // Chọn màu lam rồi kéo ba thanh của nó.
    open_group(&bench, cx, "group-mixer");
    for colour in ["red", "orange", "yellow", "green", "aqua", "blue", "purple", "pink"] {
        assert!(bench.find(cx, ElementId::from(gpui_kit::SharedString::from(format!("mix-{colour}")))).is_some());
    }
    click(&bench, cx, "mix-blue");
    let before = cx.read_entity(&bench.view, |view, _| view.picture_id());
    slide(&bench, cx, "slider-hue", &[0.5, 0.4]);
    slide(&bench, cx, "slider-depth", &[0.5, 0.9]);
    slide(&bench, cx, "slider-light", &[0.5, 0.3]);
    let [hue, depth, light] = params(&bench, cx).mixer[5];
    assert!(hue < 0. && depth > 70. && light < -30., "{hue} {depth} {light}");
    settled(&bench, cx);
    assert!(cx.read_entity(&bench.view, |view, _| view.picture_id()) != before);
    // Màu khác có ba thanh riêng, còn ở giữa.
    click(&bench, cx, "mix-red");
    slide(&bench, cx, "slider-depth", &[0.5, 0.6]);
    let now = params(&bench, cx).mixer;
    assert!(now[0][1] > 10. && now[5][1] == depth);
    bench.press(cx, "cmd-z");
    assert_eq!(params(&bench, cx).mixer[0], [0.; 3]);
    click(&bench, cx, "group-mixer");

    // Đường cong: bấm để thêm điểm, kéo điểm, cả lần kéo là một bước.
    open_group(&bench, cx, "group-curve");
    let area = reach(&bench, cx, "curve");
    drag(&bench, cx, on_curve(area, 0.5, 0.5), on_curve(area, 0.5, 0.7));
    let all = params(&bench, cx).curves.all;
    assert!(all.len() == 3 && (all[1][0] - 0.5).abs() < 0.03 && (all[1][1] - 0.7).abs() < 0.03, "{all:?}");
    drag(&bench, cx, on_curve(area, 0.5, 0.7), on_curve(area, 0.3, 0.6));
    let moved = params(&bench, cx).curves.all;
    assert!(moved.len() == 3 && (moved[1][0] - 0.3).abs() < 0.03, "{moved:?}");
    bench.press(cx, "cmd-z");
    assert_eq!(params(&bench, cx).curves.all, all);
    // Kéo qua điểm bên cạnh thì dừng trước nó.
    drag(&bench, cx, on_curve(area, 0.5, 0.7), on_curve(area, 1.2, 0.7));
    let stopped = params(&bench, cx).curves.all;
    assert!(stopped.len() == 3 && stopped[1][0] <= 1. - curves::APART * 0.99, "{stopped:?}");
    bench.press(cx, "cmd-z");

    // Kênh đỏ có đường riêng.
    click(&bench, cx, "channel-red");
    let area = reach(&bench, cx, "curve");
    drag(&bench, cx, on_curve(area, 0.25, 0.25), on_curve(area, 0.25, 0.4));
    let both = params(&bench, cx).curves;
    assert!(both.red.len() == 3 && both.all == all && both.green.is_empty() && both.blue.is_empty());
    // Bấm đúp vào điểm thì bỏ điểm; đường lại thẳng.
    let at = on_curve(area, 0.25, 0.4);
    let options = ClickOptions::new().with_count(2).with_offset(at - area.origin);
    bench.act(cx, |window, cx| window.click_with_options("curve", options, cx));
    assert!(params(&bench, cx).curves.red.is_empty());
    click(&bench, cx, "channel-all");
    click(&bench, cx, "straighten-curve");
    assert!(params(&bench, cx).curves.is_none());
    bench.press(cx, "cmd-z");

    // Đã lưu vào bản chỉnh.
    bench.wait(cx, "lưu", |view| view.saver.is_empty());
    let photo = bench.photos().join("IMG_1.JPG");
    bench.wait(cx, "file đã ghi", |_| edits::load(&photo).unwrap().is_some_and(|edit| edit.params.curves.all == all));
}

#[gpui_kit::test]
fn sharpens_and_cleans(cx: &mut TestAppContext) {
    let bench = Setup::new().photo("IMG_1.JPG", 1).window(960., 640.).open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    open_group(&bench, cx, "group-mixer");
    open_group(&bench, cx, "group-curve");
    open_group(&bench, cx, "group-light");
    open_group(&bench, cx, "group-detail");
    // Mở hết mọi nhóm ở cửa sổ nhỏ nhất vẫn tới được từng thanh và nút Xuất.
    for id in ["slider-noise", "slider-sharpness", "slider-clarity", "slider-vignette"] {
        slide(&bench, cx, id, &[0.5, 0.8]);
    }
    let export = bench.find(cx, "export").unwrap();
    assert!(export.visible() && f32::from(export.bounds().bottom()) <= 640.);
    let now = params(&bench, cx);
    assert!(now.noise > 70. && now.sharpness > 70. && now.clarity > 50. && now.vignette > 50.);
    settled(&bench, cx);

    let out = bench.folder("out");
    let chosen = out.clone();
    bench.press(cx, "cmd-e");
    cx.simulate_path_prompt_response(move |_| Some(vec![chosen]));
    bench.wait(cx, "xuất xong", |view| view.notice("export").is_some_and(|n| n.kind == Kind::Done));
    assert!(out.join("IMG_1.jpg").is_file());
    // "Đặt lại" đưa cả các thanh mới về đầu.
    bench.press(cx, "cmd-backspace");
    assert_eq!(params(&bench, cx), Params::default());
}

#[gpui_kit::test]
fn shows_lost_light(cx: &mut TestAppContext) {
    // Một phần ba sáng, một phần ba vừa, một phần ba tối.
    let setup = Setup::new();
    let photo = image::RgbImage::from_fn(300, 200, |x, _| image::Rgb([[250; 3], [120; 3], [9; 3]][x as usize / 100]));
    photo.save(setup.photos().join("IMG_1.JPG")).unwrap();
    let bench = setup.open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    open_group(&bench, cx, "group-light");
    reach(&bench, cx, "histogram");
    let light = |cx: &mut TestAppContext| cx.read_entity(&bench.view, |view, _| view.light().unwrap().clone());
    let plain = light(cx);
    assert!(!plain.has_marks());

    // Sáng hết cỡ thì có vùng cháy trắng, và biểu đồ dồn sang phải.
    bench.click(cx, "tool-colour");
    slide(&bench, cx, "slider-exposure", &[0.5, 1.]);
    bench.click(cx, "tool-detail");
    settled(&bench, cx);
    let bright = light(cx);
    assert!(bright.white > plain.white + 0.2, "{} {}", bright.white, plain.white);
    assert!(bright.middle() > plain.middle());
    assert!(bench.find(cx, "light-advice").unwrap().label().unwrap().contains("cháy trắng"));

    // J tô dấu lên ảnh đang xem, bấm lần nữa thì bỏ; nút làm cùng việc.
    bench.press(cx, "j");
    assert!(light(cx).has_marks());
    bench.press(cx, "j");
    assert!(!light(cx).has_marks());
    click(&bench, cx, "mark-light");
    assert!(light(cx).has_marks());
    // Phóng to vẫn có dấu.
    bench.press(cx, "z");
    settled(&bench, cx);
    assert!(light(cx).has_marks());
    bench.press(cx, "z");
    settled(&bench, cx);

    // Ảnh xuất không có dấu: chỗ cháy vẫn là trắng.
    let out = bench.folder("out");
    let chosen = out.clone();
    bench.press(cx, "cmd-e");
    cx.simulate_path_prompt_response(move |_| Some(vec![chosen]));
    bench.wait(cx, "xuất xong", |view| view.notice("export").is_some_and(|n| n.kind == Kind::Done));
    let made = image::open(out.join("IMG_1.jpg")).unwrap().into_rgb8();
    let white = made.pixels().filter(|p| p.0.iter().all(|v| *v >= 250)).count() as f32;
    let share = white / (made.width() * made.height()) as f32;
    assert!((share - bright.white).abs() < 0.05, "{share} {}", bright.white);

    // Tối hết cỡ thì tới lượt vùng đen.
    bench.click(cx, "tool-colour");
    slide(&bench, cx, "slider-exposure", &[0.5, 0.]);
    bench.click(cx, "tool-detail");
    settled(&bench, cx);
    assert!(light(cx).black > 0.05, "{}", light(cx).black);
    assert!(bench.find(cx, "light-advice").unwrap().label().unwrap().contains("đen"));
}
