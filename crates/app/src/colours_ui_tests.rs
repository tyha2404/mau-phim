//! Spec 016: màu RAW như máy ảnh.

use std::fs;

use gpui_kit::{AppContext as _, TestAppContext, test::TestWindowExt as _};
use image::{Rgb, RgbImage};
use mau_phim_core::{edits, edits::Params};

use crate::{
    notices::Kind,
    test_support::{Bench, Setup},
};

fn sample(name: &str) -> String {
    format!("{}/../../samples/{name}", env!("CARGO_MANIFEST_DIR"))
}

fn open(setup: Setup, cx: &mut TestAppContext) -> Bench {
    let bench = setup.open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    bench.click(cx, "tool-detail");
    bench
}

fn params(bench: &Bench, cx: &mut TestAppContext) -> Params {
    cx.read_entity(&bench.view, |view, _| view.params())
}

/// Độ đậm trung bình của ảnh đang hiện: chênh giữa kênh sáng nhất và tối nhất.
fn depth(bench: &Bench, cx: &mut TestAppContext) -> f32 {
    bench.wait(cx, "dựng xong", |view| view.is_settled());
    let picture = cx.read_entity(&bench.view, |view, _| view.picture()).unwrap();
    let bytes = picture.as_bytes(0).unwrap();
    let pixels = bytes.as_chunks::<4>().0;
    pixels.iter().map(|p| depth_of([p[2], p[1], p[0]])).sum::<f32>() / pixels.len() as f32
}

fn depth_of(p: [u8; 3]) -> f32 {
    (p.iter().max().unwrap() - p.iter().min().unwrap()) as f32
}

fn depth_in(image: &RgbImage) -> f32 {
    image.pixels().map(|Rgb(p)| depth_of(*p)).sum::<f32>() / (image.width() * image.height()) as f32
}

fn is_near(a: f32, b: f32) -> bool {
    (a / b - 1.).abs() < 0.08
}

#[gpui_kit::test]
fn raw_opens_with_camera_colours(cx: &mut TestAppContext) {
    let bench = open(Setup::new().raw("IMG_1.CR2"), cx);
    let small = image::open(sample("m3.jpg")).unwrap().thumbnail(1600, 1600).into_rgb8();
    let camera = depth_in(&small);
    let shown = depth(&bench, cx);
    assert!(is_near(shown, camera), "{shown} {camera}");
    let said: String = bench.find(cx, "colours-help").expect("câu giải thích").label().unwrap().into();
    assert!(!params(&bench, cx).soft && said.contains("gần giống ảnh JPEG"), "{said}");

    // Phóng 100% và xuất: cùng màu đó.
    bench.press(cx, "z");
    bench.wait(cx, "bản 100%", |view| view.shown().is_some_and(|shown| shown.zoomed) && view.is_settled());
    let full = depth(&bench, cx);
    bench.press(cx, "z");
    let out = bench.folder("xuất");
    bench.click(cx, "export");
    let folder = out.clone();
    cx.simulate_path_prompt_response(move |_| Some(vec![folder]));
    bench.wait(cx, "xuất xong", |view| view.notice("export").is_some_and(|n| n.kind == Kind::Done));
    let file = depth_in(&image::open(out.join("IMG_1.jpg")).unwrap().into_rgb8());
    assert!(is_near(full, file), "{full} {file}");

    // Kéo thanh vẫn chạy trên nền này.
    bench.press(cx, "cmd-0");
    bench.click(cx, "tool-colour");
    bench.drag(cx, "slider-exposure", &[0.5, 0.3]);
    assert!(params(&bench, cx).exposure < 0. && !params(&bench, cx).soft);
}

#[gpui_kit::test]
fn the_base_can_be_chosen(cx: &mut TestAppContext) {
    let setup = Setup::new().raw("IMG_1.CR2").photo("IMG_2.JPG", 1).raw("IMG_3.CR2").window(960., 640.);
    // IMG_3 đã được chỉnh bằng bản cũ.
    let old = setup.photos().join("IMG_3.CR2");
    fs::create_dir_all(edits::file_for(&old).parent().unwrap()).unwrap();
    fs::write(edits::file_for(&old), r#"{"version": 1, "params": {"contrast": 10}}"#).unwrap();
    let first = setup.photos().join("IMG_1.CR2");
    let bench = open(setup, cx);

    let button = bench.find(cx, "camera-colours").expect("nút");
    assert!(button.label() == Some("Màu như máy ảnh") && button.disabled() != Some(true));
    assert!(bench.find(cx, "colours-help").unwrap().label().unwrap().contains("gần giống ảnh JPEG"));
    let deep = depth(&bench, cx);
    bench.click(cx, "camera-colours");
    assert!(params(&bench, cx).soft);
    let soft = depth(&bench, cx);
    assert!(soft < deep * 0.9, "{deep} {soft}");
    // Ảnh gốc để so sánh có cùng nền, nên chỉ đổi nền thì không có gì để so.
    assert!(!cx.read_entity(&bench.view, |view, _| view.has_look()));

    bench.press(cx, "cmd-z");
    assert!(!params(&bench, cx).soft && is_near(depth(&bench, cx), deep));
    bench.press(cx, "cmd-shift-z");
    assert!(params(&bench, cx).soft && is_near(depth(&bench, cx), soft));
    bench.wait(cx, "đã lưu", |_| edits::load(&first).unwrap().is_some_and(|edit| edit.params.soft));

    // JPEG không có nút này.
    bench.click(cx, "photo-IMG_2");
    bench.wait(cx, "IMG_2", |view| view.is_ready() && view.current_name().as_deref() == Some("IMG_2"));
    assert!(bench.find(cx, "camera-colours").is_none() && bench.find(cx, "lens-fix").is_some());

    // Ảnh chỉnh bằng bản cũ: nút tắt, và đang đọc thì khoá.
    bench.act_midway(cx, |window, cx| window.press("right", cx));
    assert_eq!(bench.find(cx, "camera-colours").unwrap().disabled(), Some(true));
    bench.wait(cx, "IMG_3", |view| view.is_ready() && view.current_name().as_deref() == Some("IMG_3"));
    assert!(params(&bench, cx).soft && is_near(depth(&bench, cx), soft * 1.05));
    bench.wait(cx, "ảnh gốc", |view| view.has_original());
    bench.act(cx, |_, cx| bench.view.update(cx, |view, cx| view.compare(true, cx)));
    assert!(is_near(depth(&bench, cx), soft));
}
