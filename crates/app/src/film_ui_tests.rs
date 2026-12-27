//! US1: mở thư mục, chọn màu phim, xuất.

use std::fs;

use gpui_kit::{AppContext as _, TestAppContext};

use crate::test_support::Setup;

#[gpui_kit::test]
fn picks_a_film_and_exports(cx: &mut TestAppContext) {
    let bench = Setup::new().photo("IMG_0001.JPG", 1).photo("IMG_0002.jpg", 2).open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());

    for name in ["IMG_0001", "IMG_0002"] {
        assert!(bench.find(cx, format!("photo-{name}")).is_some_and(|e| e.visible()), "thiếu {name}");
    }
    assert_eq!(bench.find(cx, "photo-IMG_0001").unwrap().selected(), Some(true));
    for film in ["none", "provia", "velvia", "classic-chrome", "acros"] {
        assert!(bench.find(cx, format!("film-{film}")).is_some(), "thiếu màu {film}");
    }
    let plain = cx.read_entity(&bench.view, |view, _| view.picture_id());
    assert!(plain.is_some());

    bench.click(cx, "film-classic-chrome");
    bench.wait(cx, "màu mới", |view| view.picture_id() != plain && view.is_settled());
    assert_eq!(bench.find(cx, "film-classic-chrome").unwrap().checked(), Some(true));
    assert_eq!(bench.find(cx, "film-none").unwrap().checked(), Some(false));
    let edited = cx.read_entity(&bench.view, |view, _| view.picture_id());

    // Giữ nút thì thấy ảnh gốc, thả ra thì về ảnh đã chỉnh.
    bench.wait(cx, "ảnh gốc", |view| view.has_original());
    bench.hold(cx, "compare");
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.picture_id()), plain);
    bench.release(cx, "compare");
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.picture_id()), edited);

    let out = bench.folder("xuất");
    bench.click(cx, "export");
    assert!(cx.did_prompt_for_paths());
    let chosen = out.clone();
    cx.simulate_path_prompt_response(move |_| Some(vec![chosen]));
    bench.wait(cx, "xuất xong", |view| view.notice("export").is_some_and(|n| n.kind == crate::notices::Kind::Done));
    let text = cx.read_entity(&bench.view, |view, _| view.notice("export").unwrap().text.to_string());
    assert_eq!(text, "Đã xuất IMG_0001.jpg");
    let files: Vec<_> = fs::read_dir(&out).unwrap().map(|f| f.unwrap().file_name()).collect();
    assert_eq!(files, ["IMG_0001.jpg"]);
    assert_eq!(fs::read(out.join("IMG_0001.jpg")).unwrap()[..2], [0xff, 0xd8]);
}
