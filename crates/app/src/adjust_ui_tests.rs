//! US1: chỉnh tay, hoàn tác, tự lưu và đóng app.

use std::{fs, os::unix::fs::PermissionsExt as _, path::Path};

use gpui_kit::{AppContext as _, TestAppContext, VisualTestContext};
use mau_phim_core::edits::{self, Params};

use crate::{
    notices::Kind,
    settings::Settings,
    test_support::{Bench, Setup},
};

fn params(bench: &Bench, cx: &mut TestAppContext) -> Params {
    cx.read_entity(&bench.view, |view, _| view.params())
}

fn saved(folder: &Path, name: &str) -> Option<Params> {
    edits::load(&folder.join(name)).unwrap().map(|edit| edit.params)
}

#[gpui_kit::test]
fn edits_are_still_there(cx: &mut TestAppContext) {
    let bench = Setup::new().window(960., 640.).photo("IMG_1.JPG", 1).photo("IMG_2.JPG", 2).open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    let plain = cx.read_entity(&bench.view, |view, _| view.picture_id());

    // Người mới chỉ thấy ba thanh; phần nâng cao đang gập và mỗi thanh có một câu giải thích.
    bench.scroll(cx, "panel", -340.);
    for id in ["strength", "exposure", "temperature"] {
        assert!(bench.find(cx, format!("slider-{id}")).unwrap().visible(), "{id}");
    }
    assert!(bench.find(cx, "slider-contrast").is_none());
    bench.click(cx, "advanced");
    for id in ["contrast", "highlights", "shadows", "tint", "saturation", "grain"] {
        let slider = bench.find(cx, format!("slider-{id}")).unwrap();
        assert!(slider.description().unwrap().split(' ').count() > 3);
    }
    bench.click(cx, "advanced");
    bench.scroll(cx, "panel", 100.);

    // Kéo qua nhiều chỗ vẫn là một bước.
    bench.drag(cx, "slider-exposure", &[0.5, 0.55, 0.6, 2. / 3.]);
    let bright = params(&bench, cx).exposure;
    assert!((bright - 1.0).abs() < 0.11, "{bright}");
    bench.wait(cx, "ảnh sáng lên", |view| view.is_settled() && view.picture_id() != plain);
    bench.click(cx, "film-velvia");
    // Đổi ảnh ngay sau khi chỉnh thì bản chỉnh vẫn phải được lưu.
    bench.click(cx, "photo-IMG_2");
    bench.wait(cx, "ảnh thứ hai", |view| view.is_ready());
    assert_eq!(params(&bench, cx), Params::default());
    let folder = bench.photos();
    bench.wait(cx, "đã lưu", |_| saved(&folder, "IMG_1.JPG").is_some_and(|p| p.film == "velvia"));
    assert_eq!(saved(&folder, "IMG_1.JPG").unwrap().exposure, bright);
    assert!(saved(&folder, "IMG_2.JPG").is_none());

    // Mở lại app: còn nguyên.
    let again = Setup::new().open_with(cx, Settings { folder: Some(folder), ..Settings::default() });
    again.wait(cx, "mở lại", |view| view.is_ready());
    assert_eq!((params(&again, cx).film.as_str(), params(&again, cx).exposure), ("velvia", bright));

    again.click(cx, "reset");
    assert_eq!(params(&again, cx), Params::default());
    again.press(cx, "cmd-z");
    assert_eq!(params(&again, cx).exposure, bright);
    again.press(cx, "cmd-shift-z");
    assert_eq!(params(&again, cx), Params::default());
    again.click(cx, "undo");
    assert_eq!(params(&again, cx).exposure, bright);

    // Bấm đúp vào một thanh là về mặc định; phím mũi tên trên thanh chỉ đổi thanh đó.
    again.act(cx, |window, cx| gpui_kit::test::TestWindowExt::double_click(window, "slider-exposure", cx));
    assert_eq!(params(&again, cx).exposure, 0.0);
    again.press(cx, "right");
    assert_eq!(params(&again, cx).exposure, 0.05);
    assert_eq!(cx.read_entity(&again.view, |view, _| view.current_name()), Some("IMG_1".into()));
}

fn close(bench: &Bench, cx: &mut TestAppContext) {
    let mut window = VisualTestContext::from_window(bench.window, cx);
    window.simulate_close();
}

#[gpui_kit::test]
fn closing_keeps_the_last_edit(cx: &mut TestAppContext) {
    let bench = Setup::new().photo("IMG_1.JPG", 1).photo("IMG_2.JPG", 2).open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    let folder = bench.photos();
    // Thư mục bị khoá ghi: báo ngay, nêu tên ảnh, và chưa cho đóng.
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o555)).unwrap();
    bench.click(cx, "film-velvia");
    close(&bench, cx);
    bench.wait(cx, "báo chưa lưu", |view| view.notice("save").is_some_and(|n| n.kind == Kind::Error));
    let text = cx.read_entity(&bench.view, |view, _| view.notice("save").unwrap().text.to_string());
    assert!(text.contains("IMG_1") && text.contains("Chưa lưu được"), "{text}");
    assert_eq!(cx.windows().len(), 1);
    // Sang ảnh khác thì vẫn nêu đúng ảnh chưa lưu.
    bench.click(cx, "photo-IMG_2");
    bench.wait(cx, "ảnh thứ hai", |view| view.is_ready());
    let text = cx.read_entity(&bench.view, |view, _| view.notice("save").unwrap().text.to_string());
    assert!(text.contains("IMG_1"), "{text}");

    // Mở khoá rồi lưu lại thì hết báo lỗi.
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();
    bench.click(cx, "save-again");
    bench.wait(cx, "lưu lại", |view| view.notice("save").is_none());
    assert_eq!(saved(&folder, "IMG_1.JPG").unwrap().film, "velvia");

    bench.click(cx, "photo-IMG_1");
    bench.wait(cx, "về ảnh đầu", |view| view.is_ready());
    // Đóng ngay sau khi chỉnh: lần chỉnh cuối vẫn được ghi, rồi cửa sổ mới đóng.
    bench.click(cx, "film-acros");
    close(&bench, cx);
    let start = std::time::Instant::now();
    while !cx.windows().is_empty() {
        assert!(start.elapsed().as_secs() < 10, "cửa sổ không đóng");
        cx.run_until_parked();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_eq!(saved(&folder, "IMG_1.JPG").unwrap().film, "acros");
}
