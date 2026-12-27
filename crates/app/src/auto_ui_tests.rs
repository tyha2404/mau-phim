//! Spec 008: tự chỉnh và tự làm thẳng.

use gpui_kit::{AppContext as _, TestAppContext};
use mau_phim_core::{crop::Crop, edits::Params};

use crate::test_support::{Bench, Setup};

fn params(bench: &Bench, cx: &mut TestAppContext) -> Params {
    cx.read_entity(&bench.view, |view, _| view.params())
}

fn said(bench: &Bench, cx: &mut TestAppContext) -> Option<String> {
    cx.read_entity(&bench.view, |view, _| view.notice("auto").map(|notice| notice.text.to_string()))
}

/// Ghi một ảnh do test vẽ vào thư mục ảnh.
fn draw(setup: Setup, name: &str, shown: impl Fn(f32, f32) -> u8) -> Setup {
    let image = image::RgbImage::from_fn(900, 600, |x, y| image::Rgb([shown(x as f32, y as f32); 3]));
    image.save(setup.photos().join(name)).unwrap();
    setup
}

#[gpui_kit::test]
fn balances_a_photo(cx: &mut TestAppContext) {
    let setup = draw(Setup::new(), "IMG_1.JPG", |x, _| (x / 900. * 90.) as u8);
    let setup = draw(setup, "IMG_2.JPG", |x, _| (8. + x / 900. * 226.) as u8);
    let bench = setup.open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    bench.click(cx, "film-velvia");
    cx.update_entity(&bench.view, |view, cx| {
        let crop = Crop { width: 0.9, ..Crop::default() };
        view.change(Params { crop, clarity: 20., ..view.params() }, cx);
    });
    let before = params(&bench, cx);

    bench.click(cx, "auto-fix");
    bench.wait(cx, "tự chỉnh", |view| view.params() != before && !view.fixing);
    let fixed = params(&bench, cx);
    assert!(fixed.exposure > 0.5, "{fixed:?}");
    // Phim, khung và các thanh khác vẫn vậy.
    let kept =
        Params { exposure: 0., contrast: 0., highlights: 0., shadows: 0., temperature: 0., tint: 0., ..fixed.clone() };
    assert_eq!(kept, before);

    // Bấm lại không đổi gì nữa, và một lần ⌘Z là về như cũ.
    bench.press(cx, "a");
    bench.wait(cx, "đã cân", |view| view.notice("auto").is_some());
    assert_eq!(params(&bench, cx), fixed);
    bench.press(cx, "cmd-z");
    assert_eq!(params(&bench, cx), before);

    // Đổi ảnh khi đang tính thì không áp nhầm sang ảnh mới.
    let second = bench.photos().join("IMG_2.JPG");
    cx.update_entity(&bench.view, |view, cx| {
        view.auto_fix(cx);
        view.open_photo(second, cx);
        assert!(view.fixing);
    });
    bench.wait(cx, "ảnh sau", |view| view.is_ready() && !view.fixing);
    assert_eq!(params(&bench, cx), Params::default());
    bench.press(cx, "a");
    bench.wait(cx, "ảnh đã cân", |view| !view.fixing);
    assert!(said(&bench, cx).unwrap().contains("đã cân"));
    assert_eq!(params(&bench, cx), Params::default());
}

#[gpui_kit::test]
fn levels_a_photo(cx: &mut TestAppContext) {
    let slope = 3.0f32.to_radians().tan();
    let setup = Setup::new().window(960., 640.);
    let setup = draw(setup, "IMG_1.JPG", |x, y| if y > 280. + (x - 450.) * slope { 70 } else { 210 });
    let setup = draw(setup, "IMG_2.JPG", |_, _| 128);
    let bench = setup.open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    bench.press(cx, "c");
    bench.scroll(cx, "panel", -400.);
    bench.click(cx, "auto-level");
    bench.wait(cx, "làm thẳng", |view| !view.fixing && view.cropping.as_ref().is_some_and(|c| c.crop.angle != 0.));
    bench.press(cx, "enter");
    let crop = params(&bench, cx).crop;
    assert!((crop.angle.abs() - 3.).abs() < 0.5, "{crop:?}");
    assert!(crop.width < 1. && crop.is_inside(900, 600), "{crop:?}");
    assert_eq!(said(&bench, cx), None);

    bench.press(cx, "right");
    bench.wait(cx, "ảnh sau", |view| view.is_ready());
    bench.press(cx, "c");
    bench.scroll(cx, "panel", -400.);
    bench.click(cx, "auto-level");
    bench.wait(cx, "không thấy đường nào", |view| view.notice("auto").is_some());
    assert!(said(&bench, cx).unwrap().contains("Làm thẳng"));
    bench.press(cx, "enter");
    assert_eq!(params(&bench, cx), Params::default());
}
