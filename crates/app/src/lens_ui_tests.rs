//! Spec 015: sửa ống kính.

use std::path::Path;

use gpui_kit::{AppContext as _, TestAppContext, point, px, test::ClickOptions, test::TestWindowExt as _};
use image::{Rgb, RgbImage};
use mau_phim_core::{edits, edits::Params};

use crate::{
    lens_view::Now,
    m3::{self, Shot},
    notices::Kind,
    settings::Settings,
    test_support::{Bench, Setup},
};

const OTHER: &str = "EF-M22mm f/2 STM";

fn put(setup: &Setup, name: &str, scene: fn([f64; 2]) -> [u8; 3], shot: Shot) {
    m3::write(&setup.photos().join(name), &m3::seen(m3::SMALL, shot.focal, scene), &shot);
}

/// Mở app ở mục Chi tiết.
fn open(setup: Setup, cx: &mut TestAppContext) -> Bench {
    let bench = setup.open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    bench.click(cx, "tool-detail");
    bench
}

fn params(bench: &Bench, cx: &mut TestAppContext) -> Params {
    cx.read_entity(&bench.view, |view, _| view.params())
}

/// Ảnh đang hiện trên màn hình.
fn picture(bench: &Bench, cx: &mut TestAppContext) -> RgbImage {
    bench.wait(cx, "dựng xong", |view| view.is_settled());
    let picture = cx.read_entity(&bench.view, |view, _| view.picture()).unwrap();
    let size = picture.size(0);
    let bytes = picture.as_bytes(0).unwrap();
    RgbImage::from_fn(size.width.0 as u32, size.height.0 as u32, |x, y| {
        let at = (y as usize * size.width.0 as usize + x as usize) * 4;
        Rgb([bytes[at + 2], bytes[at + 1], bytes[at]])
    })
}

fn wobble(bench: &Bench, cx: &mut TestAppContext) -> f64 {
    m3::wobble(&picture(bench, cx))
}

fn go(bench: &Bench, cx: &mut TestAppContext, key: &str, name: &str) {
    let name = name.to_owned();
    bench.press(cx, key);
    bench.wait(cx, "sang ảnh", |view| view.is_ready() && view.current_name().as_deref() == Some(&name));
}

fn help(bench: &Bench, cx: &mut TestAppContext) -> String {
    bench.find(cx, "lens-help").expect("câu giải thích").label().unwrap().into()
}

fn is_locked(bench: &Bench, cx: &mut TestAppContext) -> bool {
    bench.find(cx, "lens-fix").expect("nút sửa ống kính").disabled() == Some(true)
}

fn exported(bench: &Bench, cx: &mut TestAppContext, name: &str) -> RgbImage {
    let out = bench.folder("xuất");
    bench.click(cx, "export");
    let folder = out.clone();
    cx.simulate_path_prompt_response(move |_| Some(vec![folder]));
    bench.wait(cx, "bắt đầu xuất", |view| view.is_exporting());
    bench.wait(cx, "xuất xong", |view| view.notice("export").is_some_and(|n| n.kind == Kind::Done));
    image::open(out.join(name)).unwrap().into_rgb8()
}

#[gpui_kit::test]
fn one_button_straightens(cx: &mut TestAppContext) {
    let setup = Setup::new();
    put(&setup, "IMG_1.JPG", m3::grid, Shot::default());
    put(&setup, "IMG_2.JPG", m3::grid, Shot { focal: 45, ..Shot::default() });
    put(&setup, "IMG_3.JPG", m3::grid, Shot { lens: OTHER, ..Shot::default() });
    let dot = |[x, y]: [f64; 2]| if (x - 1.3).hypot(y - 0.6) < 0.03 { [10; 3] } else { [140; 3] };
    put(&setup, "IMG_4.JPG", dot, Shot::default());
    let bench = open(setup, cx);

    // Tắt sẵn, có tên lens và nói sẽ làm gì.
    assert!(!is_locked(&bench, cx) && !params(&bench, cx).lens);
    assert_eq!(bench.find(cx, "lens-fix").unwrap().label(), Some("Sửa ống kính"));
    let said = help(&bench, cx);
    assert!(said.contains(m3::LENS) && said.contains("Làm thẳng đường bị cong"), "{said}");
    let before = wobble(&bench, cx);
    assert!(before > 0.003);

    bench.click(cx, "lens-fix");
    assert!(params(&bench, cx).lens);
    assert!(wobble(&bench, cx) < 0.001);
    assert_eq!(picture(&bench, cx).dimensions(), m3::SMALL);
    let file = exported(&bench, cx, "IMG_1.jpg");
    assert!(m3::wobble(&file) < 0.001);
    bench.press(cx, "z");
    bench.wait(cx, "bản 100%", |view| view.shown().is_some_and(|shown| shown.zoomed) && view.is_settled());
    let full = picture(&bench, cx);
    let gap = full.iter().zip(file.iter()).map(|(a, b)| a.abs_diff(*b) as f64).sum::<f64>() / file.len() as f64;
    assert!(full.dimensions() == file.dimensions() && gap < 1.5, "{gap}");
    bench.press(cx, "z");

    // Xem ảnh gốc, hoàn tác, làm lại, đặt lại.
    let compare = |bench: &Bench, cx: &mut TestAppContext, on| {
        bench.act(cx, |_, cx| bench.view.update(cx, |view, cx| view.compare(on, cx)));
    };
    bench.wait(cx, "ảnh gốc", |view| view.has_original());
    compare(&bench, cx, true);
    assert!((wobble(&bench, cx) - before).abs() < 1e-4);
    compare(&bench, cx, false);
    bench.press(cx, "cmd-z");
    assert!(!params(&bench, cx).lens && wobble(&bench, cx) > 0.003);
    bench.press(cx, "cmd-shift-z");
    assert!(params(&bench, cx).lens && wobble(&bench, cx) < 0.001);
    bench.click(cx, "reset");
    assert!(!params(&bench, cx).lens);
    bench.click(cx, "lens-fix");

    // Chép sang ảnh ở tiêu cự khác, và sang ảnh của lens khác.
    bench.press(cx, "2");
    bench.press(cx, "cmd-c");
    go(&bench, cx, "right", "IMG_2");
    assert!(wobble(&bench, cx) > 0.001);
    bench.press(cx, "cmd-v");
    assert!(wobble(&bench, cx) < 0.001);
    go(&bench, cx, "right", "IMG_3");
    let plain = wobble(&bench, cx);
    bench.press(cx, "cmd-v");
    assert_eq!(params(&bench, cx).film, "velvia");
    assert!((wobble(&bench, cx) - plain).abs() < 3e-4 && is_locked(&bench, cx));

    // Bật rồi bấm xoá đúng chấm đen: vết được ghi theo ảnh gốc, nên tắt đi vẫn đúng chỗ.
    go(&bench, cx, "right", "IMG_4");
    bench.click(cx, "lens-fix");
    let find = |image: &RgbImage| {
        let dark: Vec<_> = image.enumerate_pixels().filter(|(_, _, p)| p.0[1] < 80).map(|(x, y, _)| (x, y)).collect();
        let sum = dark.iter().fold((0., 0.), |sum, at| (sum.0 + at.0 as f32, sum.1 + at.1 as f32));
        (!dark.is_empty()).then(|| (sum.0 / dark.len() as f32 + 0.5, sum.1 / dark.len() as f32 + 0.5))
    };
    let (x, y) = find(&picture(&bench, cx)).expect("chấm đen");
    bench.click(cx, "tool-spots");
    bench.frame(cx);
    let image = cx.read_entity(&bench.view, |view, _| view.shown()).unwrap().image;
    let origin = bench.find(cx, "picture").unwrap().bounds().origin;
    let at = image.origin + point(image.size.width * (x / 720.), image.size.height * (y / 480.));
    bench.act(cx, |window, cx| {
        window.click_with_options("picture", ClickOptions::new().with_offset(at - origin), cx);
    });
    bench.wait(cx, "xoá vết", |view| view.params().spots.len() == 1 && view.is_settled());
    let source = m3::seen(m3::SMALL, 15, dot);
    let (wx, wy) = find(&source).unwrap();
    let spot = params(&bench, cx).spots[0].centre;
    let away = (spot[0] * 720. - wx).hypot(spot[1] * 720. - wy);
    assert!(away < 1.5, "lệch {away} điểm ảnh");
    assert!((x - wx).abs() > 3., "ảnh thử phải xê dịch");
    assert_eq!(find(&picture(&bench, cx)), None);
    bench.click(cx, "tool-detail");
    bench.click(cx, "lens-fix");
    assert!(!params(&bench, cx).lens);
    assert_eq!(find(&picture(&bench, cx)), None);
    // Vùng mới thêm khi đang bật cũng tính theo ảnh gốc.
    bench.click(cx, "lens-fix");
    let map = cx.read_entity(&bench.view, |view, _| view.photo_map()).unwrap();
    let back = map.shown(spot);
    assert!((back[0] * 720. - x).hypot(back[1] * 480. - y) < 1.5);

    // Mở lại app thì còn.
    let saved = |path: &Path| edits::load(path).unwrap().is_some_and(|edit| edit.params.lens);
    let (one, folder) = (bench.photos().join("IMG_1.JPG"), bench.photos());
    bench.wait(cx, "lưu", |_| saved(&one));
    let again = Setup::new().open_with(cx, Settings { folder: Some(folder), ..Settings::default() });
    again.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    assert!(params(&again, cx).lens && wobble(&again, cx) < 0.001);
}

#[gpui_kit::test]
fn says_why_it_cannot(cx: &mut TestAppContext) {
    let setup = Setup::new().window(960., 640.).photo("IMG_1.JPG", 1);
    put(&setup, "IMG_2.JPG", m3::grid, Shot { lens: OTHER, ..Shot::default() });
    put(&setup, "IMG_3.JPG", m3::grid, Shot { done: Some([1, 1, 1]), ..Shot::default() });
    let small = image::imageops::crop_imm(&m3::seen(m3::SMALL, 15, m3::grid), 0, 0, 600, 400).to_image();
    m3::write(&setup.photos().join("IMG_4.JPG"), &small, &Shot::default());
    put(&setup, "IMG_5.JPG", m3::grid, Shot::default());
    let bench = open(setup, cx);

    let fits = |bench: &Bench, cx: &mut TestAppContext| {
        let panel = bench.find(cx, "panel").unwrap().bounds();
        for id in ["lens-fix", "lens-help"] {
            let part = bench.find(cx, id).unwrap().bounds();
            assert!(part.left() >= panel.left() && part.right() <= panel.right() - px(8.), "{id} bị cắt ngang");
            assert!(part.top() >= panel.top() && part.bottom() <= panel.bottom(), "{id} phải thấy ngay, không cuộn");
        }
    };
    let unknown = "Chưa có số đo cho ống kính này.";
    for (name, said) in [
        ("IMG_1", unknown),
        ("IMG_2", unknown),
        ("IMG_3", "Máy ảnh đã sửa ống kính cho ảnh này rồi."),
        ("IMG_4", "Ảnh này đã bị cắt hoặc đổi cỡ, nên không sửa ống kính được. Hãy dùng ảnh gốc từ máy."),
    ] {
        if name != "IMG_1" {
            go(&bench, cx, "right", name);
        }
        assert!(is_locked(&bench, cx), "{name}");
        assert_eq!(help(&bench, cx), said, "{name}");
        fits(&bench, cx);
        bench.click(cx, "lens-fix");
        assert!(!params(&bench, cx).lens, "{name}: nút khoá thì bấm không đổi gì");
    }
    go(&bench, cx, "right", "IMG_5");
    fits(&bench, cx);
    assert!(cx.read_entity(&bench.view, |view, _| view.lens_now()) == Now::Off);

    // Đang đọc ảnh thì chưa nói lens có hay không.
    bench.act_midway(cx, |window, cx| window.press("left", cx));
    assert!(is_locked(&bench, cx));
    assert!(bench.find(cx, "lens-help").is_none_or(|text| text.label() != Some(unknown)));
}

#[gpui_kit::test]
fn raw_and_jpeg_get_their_own_fix(cx: &mut TestAppContext) {
    let setup = Setup::new();
    let sample = concat!(env!("CARGO_MANIFEST_DIR"), "/../../samples/m3.CR2");
    m3::write_raw(Path::new(sample), &setup.photos().join("IMG_1.CR2"), &Shot::default());
    m3::write(&setup.photos().join("IMG_2.JPG"), &m3::wall(m3::SMALL), &Shot::default());
    let bench = open(setup, cx);
    let corner = |bench: &Bench, cx: &mut TestAppContext| m3::corner_and_middle(&picture(bench, cx)).0;

    let said = help(&bench, cx);
    for part in ["Làm thẳng", "Làm sáng bốn góc", "Bớt viền màu"] {
        assert!(said.contains(part), "{said}");
    }
    // Đo trên nền dịu: đường cong của máy ép vùng sáng, nên góc tối ít thấy hơn.
    bench.click(cx, "camera-colours");
    let dark = corner(&bench, cx);
    bench.click(cx, "lens-fix");
    let lit = corner(&bench, cx);
    assert!(lit > dark * 1.2, "{dark} {lit}");
    // Vẫn thích góc tối thì kéo thanh như trước.
    bench.scroll(cx, "panel", -600.);
    bench.click(cx, "group-detail");
    bench.scroll(cx, "panel", -600.);
    bench.drag(cx, "slider-vignette", &[0.5, 0.9]);
    assert!(params(&bench, cx).vignette > 50. && params(&bench, cx).lens);
    assert!(corner(&bench, cx) < lit * 0.8);
    bench.scroll(cx, "panel", 2000.);

    // JPEG: máy đã sửa góc, nên chỉ nắn và nói rõ điều đó.
    bench.click(cx, "photo-IMG_2");
    bench.wait(cx, "IMG_2", |view| view.is_ready() && view.current_name().as_deref() == Some("IMG_2"));
    let said = help(&bench, cx);
    assert!(said.contains("Phần khác giữ như máy ảnh đã làm") && !said.contains("bốn góc"), "{said}");
    let before = corner(&bench, cx);
    bench.click(cx, "lens-fix");
    assert!((corner(&bench, cx) / before - 1.).abs() < 0.04);
}
