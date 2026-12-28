//! Spec 006: chỉnh từng vùng.

use gpui_kit::{AppContext as _, MouseButton, Pixels, Point, TestAppContext, point, px, test::TestEventExt as _};
use mau_phim_core::{
    areas::{Area, Shape},
    edits::Params,
};

use crate::{
    sliders::Fold,
    test_support::{Bench, Setup},
};

fn open(setup: Setup, cx: &mut TestAppContext) -> Bench {
    let bench = setup.open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    show_areas(&bench, cx);
    bench
}

/// Nhóm này nằm dưới các thanh cơ bản, nên cuộn tới nó trước.
fn show_areas(bench: &Bench, cx: &mut TestAppContext) {
    bench.click(cx, "areas");
    bench.scroll(cx, "panel", -400.);
}

fn params(bench: &Bench, cx: &mut TestAppContext) -> Params {
    cx.read_entity(&bench.view, |view, _| view.params())
}

fn areas(bench: &Bench, cx: &mut TestAppContext) -> Vec<Area> {
    params(bench, cx).areas
}

fn knobs(bench: &Bench, cx: &mut TestAppContext) -> Option<Vec<Point<Pixels>>> {
    bench.frame(cx);
    cx.read_entity(&bench.view, |view, _| view.area_knobs())
}

fn drag(bench: &Bench, cx: &mut TestAppContext, from: Point<Pixels>, by: (f32, f32)) {
    let to = from + point(px(by.0), px(by.1));
    bench.act(cx, |window, cx| window.pointer_down(from, MouseButton::Left, cx));
    for at in [from + (to - from) / 2., to] {
        bench.act(cx, |window, cx| window.pointer_move(at, Some(MouseButton::Left), cx));
    }
    bench.act(cx, |window, cx| window.pointer_up(to, MouseButton::Left, cx));
}

fn round(area: Area) -> ([f32; 2], f32) {
    match area.shape {
        Shape::Round { centre, radius, .. } => (centre, radius),
        other => panic!("{other:?}"),
    }
}

#[gpui_kit::test]
fn changes_one_part(cx: &mut TestAppContext) {
    let bench = open(Setup::new().large_photo("IMG_1.JPG", 1), cx);
    let before = cx.read_entity(&bench.view, |view, _| view.picture_id());
    bench.click(cx, "area-sky");
    bench.wait(cx, "ảnh đổi", |view| view.is_settled() && view.picture_id() != before);
    let made = areas(&bench, cx);
    assert_eq!(made.len(), 1);
    assert!(made[0].exposure < 0. && matches!(made[0].shape, Shape::Fade { from, to } if from[1] < to[1]));

    // Thanh của vùng chỉ đổi vùng, cả bằng chuột lẫn bằng phím.
    bench.scroll(cx, "panel", -2000.);
    bench.drag(cx, "slider-area-exposure", &[0.5, 0.25]);
    let now = params(&bench, cx);
    assert!((now.areas[0].exposure + 1.5).abs() < 0.1, "{}", now.areas[0].exposure);
    assert_eq!(Params { areas: Vec::new(), ..now }, Params::default());
    bench.press(cx, "right");
    bench.drag(cx, "slider-area-saturation", &[0.5, 0.0]);
    assert_eq!(areas(&bench, cx)[0].saturation, -100.);
    bench.press(cx, "cmd-z");
    assert_eq!(areas(&bench, cx)[0].saturation, 20.);

    // Hai việc kia.
    for (id, inside) in [("area-spot", true), ("area-around", false)] {
        bench.scroll(cx, "panel", -2000.);
        bench.scroll(cx, "panel", 420.);
        cx.update_entity(&bench.view, |view, cx| view.reset(cx));
        bench.frame(cx);
        bench.click(cx, id);
        let made = areas(&bench, cx)[0];
        assert_eq!((made.exposure > 0., matches!(made.shape, Shape::Round { outside: false, .. })), (inside, inside));
    }
}

#[gpui_kit::test]
fn drags_an_area(cx: &mut TestAppContext) {
    let bench = open(Setup::new().large_photo("IMG_1.JPG", 1), cx);
    bench.click(cx, "area-spot");
    let (start, wide) = round(areas(&bench, cx)[0]);
    let dots = knobs(&bench, cx).unwrap();

    // Dời, rồi đổi cỡ. Mỗi lần kéo là một bước.
    drag(&bench, cx, dots[0], (60., -30.));
    let (moved, same) = round(areas(&bench, cx)[0]);
    assert!(moved[0] > start[0] + 0.02 && moved[1] < start[1] - 0.01 && same == wide, "{moved:?}");
    let ring = knobs(&bench, cx).unwrap()[1];
    drag(&bench, cx, ring, (40., 0.));
    let (still, wider) = round(areas(&bench, cx)[0]);
    assert!(still == moved && wider > wide + 0.02, "{wider}");
    bench.press(cx, "cmd-z");
    assert_eq!(round(areas(&bench, cx)[0]), (moved, wide));
    bench.press(cx, "cmd-z");
    assert_eq!(round(areas(&bench, cx)[0]), (start, wide));

    // Kéo quá mép thì tâm dừng ở mép ảnh, và kéo ngoài vòng không làm gì.
    drag(&bench, cx, dots[0], (-1200., 0.));
    assert!(round(areas(&bench, cx)[0]).0[0].abs() < 0.002);
    bench.press(cx, "cmd-z");
    let image = cx.read_entity(&bench.view, |view, _| view.zoom.shown.get().unwrap().image);
    drag(&bench, cx, image.origin + point(px(20.), px(20.)), (50., 50.));
    assert_eq!(round(areas(&bench, cx)[0]).0, start);

    // Đang phóng, đang cắt, đang gập nhóm: không hiện hình, kéo ảnh không dời vùng.
    bench.press(cx, "z");
    assert!(knobs(&bench, cx).is_none());
    drag(&bench, cx, dots[0], (50., 50.));
    bench.press(cx, "z");
    bench.press(cx, "c");
    assert!(knobs(&bench, cx).is_none());
    bench.press(cx, "escape");
    cx.update_entity(&bench.view, |view, cx| view.flip_fold(Fold::Areas, cx));
    assert!(knobs(&bench, cx).is_none());
    drag(&bench, cx, dots[0], (50., 50.));
    cx.update_entity(&bench.view, |view, cx| view.flip_fold(Fold::Areas, cx));
    assert_eq!(round(areas(&bench, cx)[0]).0, start);

    // Dải chuyển: từng đầu, rồi cả dải. Đảo thì hai phía đổi chỗ.
    cx.update_entity(&bench.view, |view, cx| view.reset(cx));
    bench.frame(cx);
    bench.scroll(cx, "panel", 3000.);
    bench.scroll(cx, "panel", -400.);
    bench.click(cx, "area-sky");
    let ends = |cx: &mut TestAppContext| match areas(&bench, cx)[0].shape {
        Shape::Fade { from, to } => (from, to),
        other => panic!("{other:?}"),
    };
    let (from, to) = ends(cx);
    let dots = knobs(&bench, cx).unwrap();
    drag(&bench, cx, dots[1], (80., 0.));
    let (same, turned) = ends(cx);
    assert!(same == from && turned[0] > to[0] + 0.02, "{turned:?}");
    bench.press(cx, "cmd-z");
    drag(&bench, cx, dots[0] + (dots[1] - dots[0]) / 2., (0., 40.));
    let (a, b) = ends(cx);
    assert!(a[1] > from[1] + 0.01 && ((b[1] - a[1]) - (to[1] - from[1])).abs() < 0.002);
    bench.scroll(cx, "panel", -2000.);
    bench.click(cx, "area-invert");
    let close = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).abs() < 0.001 && (a[1] - b[1]).abs() < 0.001;
    let (c, d) = ends(cx);
    assert!(close(c, b) && close(d, a));
}

#[gpui_kit::test]
fn keeps_several_areas(cx: &mut TestAppContext) {
    let setup = Setup::new().photo("IMG_1.JPG", 1).photo("IMG_2.JPG", 2);
    let bench = open(setup, cx);
    bench.click(cx, "area-sky");
    bench.click(cx, "area-spot");
    bench.scroll(cx, "panel", -100.);
    let two = areas(&bench, cx);

    // Chọn vùng nào thì hình và thanh là của vùng đó.
    bench.click(cx, "area-1");
    bench.scroll(cx, "panel", -2000.);
    bench.drag(cx, "slider-area-temperature", &[0.5, 1.0]);
    let now = areas(&bench, cx);
    assert_eq!((now[0].temperature, now[1]), (100., two[1]));
    bench.click(cx, "area-delete");
    assert_eq!(areas(&bench, cx), [two[1]]);
    bench.press(cx, "cmd-z");
    assert_eq!(areas(&bench, cx), now);

    // Mỗi ảnh giữ vùng của mình: dán kiểu và nhờ AI không đụng tới.
    bench.press(cx, "2");
    bench.press(cx, "cmd-c");
    bench.press(cx, "right");
    bench.wait(cx, "ảnh sau", |view| view.is_ready());
    bench.press(cx, "cmd-v");
    let pasted = params(&bench, cx);
    assert!(pasted.film == "velvia" && pasted.areas.is_empty());
    bench.press(cx, "left");
    bench.wait(cx, "ảnh trước", |view| view.is_ready());
    bench.press(cx, "cmd-enter");
    bench.click(cx, "agree");
    bench.wait(cx, "AI trả lời", |view| view.reason().is_some());
    assert_eq!(areas(&bench, cx), now);

    // Đủ số vùng thì nút thêm tắt và app nói vì sao.
    cx.update_entity(&bench.view, |view, cx| {
        let six = vec![now[0]; mau_phim_core::areas::MOST];
        view.change(Params { areas: six, ..view.params() }, cx);
    });
    bench.frame(cx);
    bench.scroll(cx, "panel", 3000.);
    bench.scroll(cx, "panel", -500.);
    bench.click(cx, "area-sky");
    assert_eq!(areas(&bench, cx).len(), mau_phim_core::areas::MOST);
}

#[gpui_kit::test]
fn an_area_follows_the_clicked_colour(cx: &mut TestAppContext) {
    let setup = Setup::new();
    for name in ["IMG_1.JPG", "IMG_2.JPG"] {
        // Trái là trời, phải là cây.
        let image = image::RgbImage::from_fn(1500, 1000, |x, _| {
            image::Rgb(if x < 900 { [90, 140, 215] } else { [50, 90, 40] })
        });
        image.save(setup.photos().join(name)).unwrap();
    }
    let bench = open(setup, cx);
    bench.click(cx, "area-sky");
    let sampling = |cx: &mut TestAppContext| cx.read_entity(&bench.view, |view, _| view.is_sampling());
    let pick = |cx: &mut TestAppContext, x: f32| {
        bench.scroll(cx, "panel", -3000.);
        bench.click(cx, "area-sample");
        assert!(sampling(cx) && knobs(&bench, cx).is_none(), "hình vùng nhường chỗ cho cú bấm");
        let image = cx.read_entity(&bench.view, |view, _| view.shown()).unwrap();
        let at = point(image.image.origin.x + image.image.size.width * x, image.view.center().y);
        bench.act(cx, |window, cx| window.pointer_down(at, MouseButton::Left, cx));
        bench.act(cx, |window, cx| window.pointer_up(at, MouseButton::Left, cx));
    };
    pick(cx, 0.2);
    bench.wait(cx, "chọn trời", |view| view.is_settled() && view.params().areas[0].only.is_some());
    let first = areas(&bench, cx)[0];
    let [r, _, b] = first.only.unwrap().colour;
    assert!(b > r && !sampling(cx) && knobs(&bench, cx).is_some());

    // Kéo thanh chỉ đổi mức gần giống.
    bench.scroll(cx, "panel", -3000.);
    bench.drag(cx, "slider-area-spread", &[0.4, 0.8]);
    let wide = areas(&bench, cx)[0];
    assert!((wide.only.unwrap().spread - 80.).abs() < 3. && wide.exposure == first.exposure);

    // Chọn màu khác khi đang phóng thì giữ mức đó.
    bench.press(cx, "z");
    let shown = cx.read_entity(&bench.view, |view, _| view.shown()).unwrap();
    assert!(shown.zoomed);
    let right = f32::from(shown.view.right() - shown.image.origin.x) / f32::from(shown.image.size.width) - 0.02;
    let right = right.min(0.9);
    pick(cx, right);
    bench.wait(cx, "chọn cây", |view| view.params().areas[0].only != wide.only);
    let tree = areas(&bench, cx)[0].only.unwrap();
    assert!(tree.colour[1] > tree.colour[2] && tree.spread == wide.only.unwrap().spread, "{tree:?}");
    bench.press(cx, "z");

    // Bỏ màu thì vùng như trước khi chọn.
    bench.scroll(cx, "panel", -3000.);
    bench.click(cx, "area-all");
    assert_eq!(areas(&bench, cx)[0], Area { only: None, ..first });

    // Đổi ý: nút Thôi, Esc, gập nhóm, sang ảnh khác.
    for way in ["area-sample-stop", "escape", "areas", "right"] {
        bench.scroll(cx, "panel", -3000.);
        bench.click(cx, "area-sample");
        assert!(sampling(cx), "{way}");
        match way {
            "escape" | "right" => bench.press(cx, way),
            "areas" => {
                cx.update_entity(&bench.view, |view, cx| view.flip_fold(Fold::Areas, cx));
                bench.frame(cx);
                cx.update_entity(&bench.view, |view, cx| view.flip_fold(Fold::Areas, cx));
                bench.frame(cx);
            }
            _ => bench.click(cx, way),
        }
        assert!(!sampling(cx), "{way}");
    }
}
