//! Spec 007: xuất theo việc sẽ làm với ảnh.

use std::path::{Path, PathBuf};

use gpui_kit::{AppContext as _, TestAppContext};

use crate::{
    notices::Kind,
    settings::Settings,
    test_support::{Bench, Setup},
};

/// Xuất vào một thư mục mới, và trả về đường dẫn của ảnh `name` trong đó.
fn export(bench: &Bench, cx: &mut TestAppContext, to: &str, name: &str) -> PathBuf {
    let out = bench.folder(to);
    bench.click(cx, "export");
    let folder = out.clone();
    cx.simulate_path_prompt_response(move |_| Some(vec![folder]));
    bench.wait(cx, "bắt đầu xuất", |view| view.is_exporting());
    bench.wait(cx, "xuất xong", |view| view.notice("export").is_some_and(|n| n.kind == Kind::Done));
    out.join(name)
}

fn size(file: &Path) -> (u32, u32) {
    image::image_dimensions(file).unwrap()
}

fn label(bench: &Bench, cx: &mut TestAppContext) -> String {
    bench.find(cx, "export").unwrap().label().unwrap().into()
}

fn show_output(bench: &Bench, cx: &mut TestAppContext) {
    bench.scroll(cx, "panel", -3000.);
    bench.click(cx, "output");
    bench.scroll(cx, "panel", -3000.);
}

#[gpui_kit::test]
fn exports_at_a_size(cx: &mut TestAppContext) {
    let setup = Setup::new().window(960., 640.).large_photo("IMG_1.JPG", 1).photo("IMG_2.JPG", 2);
    let bench = setup.open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    assert_eq!(label(&bench, cx), "Xuất ảnh");
    assert_eq!(size(&export(&bench, cx, "đủ", "IMG_1.jpg")), (3000, 2000));

    show_output(&bench, cx);
    bench.click(cx, "size-share");
    assert_eq!(label(&bench, cx), "Xuất ảnh để đăng mạng");
    assert_eq!(size(&export(&bench, cx, "mạng", "IMG_1.jpg")), (2048, 1365));

    // Cả bộ cùng một cỡ; ảnh vốn nhỏ thì giữ nguyên.
    bench.click(cx, "size-send");
    bench.press(cx, "cmd-a");
    assert_eq!(label(&bench, cx), "Xuất 2 ảnh để gửi nhanh");
    let first = export(&bench, cx, "gửi", "IMG_1.jpg");
    assert_eq!(size(&first), (1280, 853));
    let small = image::image_dimensions(bench.photos().join("IMG_2.JPG")).unwrap();
    assert_eq!(size(&first.with_file_name("IMG_2.jpg")), small);

    // Mở lại app thì còn.
    bench
        .wait(cx, "lưu cài đặt", |_| Settings::load(&bench.settings_file()).output.size.long_edge() == Some(1280));
    let saved = Settings::load(&bench.settings_file());
    let again = Setup::new().open_with(cx, Settings { folder: Some(bench.photos()), ..saved });
    again.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    assert_eq!(label(&again, cx), "Xuất ảnh để gửi nhanh");
}

#[gpui_kit::test]
fn exports_without_shooting_info(cx: &mut TestAppContext) {
    let bench = Setup::new().shot("IMG_1.JPG", 125, 4, 200, 35).open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    let has_info = |file: &Path| {
        let bytes = std::fs::read(file).unwrap();
        bytes.windows(4).any(|part| part == b"Exif")
    };
    let original = bench.photos().join("IMG_1.JPG");
    let before = std::fs::read(&original).unwrap();
    assert!(has_info(&export(&bench, cx, "kèm", "IMG_1.jpg")));

    show_output(&bench, cx);
    bench.click(cx, "info-drop");
    assert!(!has_info(&export(&bench, cx, "bỏ", "IMG_1.jpg")));
    bench.click(cx, "info-keep");
    assert!(has_info(&export(&bench, cx, "lại", "IMG_1.jpg")));
    assert_eq!(std::fs::read(&original).unwrap(), before);
}
