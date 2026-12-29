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

fn has_word(bench: &crate::test_support::Bench, cx: &mut TestAppContext, wanted: &str) -> bool {
    let Some(heading) = bench.find(cx, "film-heading") else { return false };
    heading.label().is_some_and(|s| s.contains(wanted)) || heading.description().is_some_and(|s| s.contains(wanted))
}

#[gpui_kit::test]
fn browses_camera_makers_and_picks_films(cx: &mut TestAppContext) {
    let bench = Setup::new().window(1440., 900.).photo("IMG_1.JPG", 1).open(cx);
    bench.wait(cx, "ảnh và 10 mẫu đầu", |view| view.is_ready() && view.samples.len() == 10);

    let makers = ["maker-fujifilm", "maker-ricoh", "maker-leica", "maker-nikon", "maker-sony", "maker-canon"];
    for (i, id) in makers.into_iter().enumerate() {
        let el = bench.find(cx, id).unwrap_or_else(|| panic!("thiếu nút hãng {id}"));
        assert_eq!(el.selected(), Some(i == 0), "{id}");
    }
    assert!(bench.find(cx, "film-provia").is_some() && bench.find(cx, "film-acros").is_some());
    assert!(bench.find(cx, "film-ricoh-positive").is_none());
    let photo_height_before = cx.read_entity(&bench.view, |view, _| view.shown()).unwrap().view.size.height;

    // Đổi sang Ricoh GR: chỉ hiện Không phim + 5 màu của Ricoh GR, tự dựng mẫu mà không làm ảnh giật chiều cao.
    bench.click(cx, "maker-ricoh");
    assert_eq!(bench.find(cx, "maker-ricoh").unwrap().selected(), Some(true));
    assert_eq!(bench.find(cx, "maker-fujifilm").unwrap().selected(), Some(false));
    assert!(bench.find(cx, "film-provia").is_none());
    for id in ["none", "ricoh-positive", "ricoh-negative", "ricoh-bleach", "ricoh-cross", "ricoh-bw"] {
        assert!(bench.find(cx, format!("film-{id}")).is_some(), "thiếu ô {id}");
    }
    bench.wait(cx, "đủ ảnh mẫu Ricoh", |view| view.samples.contains_key("ricoh-bw"));
    assert!(bench.find(cx, "picture-ricoh-bw").is_some());
    bench.frame(cx);
    let photo_height_after = cx.read_entity(&bench.view, |view, _| view.shown()).unwrap().view.size.height;
    assert_eq!(photo_height_before, photo_height_after, "đổi hãng không được làm giật khung ảnh");

    // Chọn bằng chuột, phím 1…5, phím 6…9 không tác dụng (EC1), phím 0 bỏ phim.
    bench.click(cx, "film-ricoh-positive");
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.params().film), "ricoh-positive");
    assert_eq!(bench.find(cx, "film-ricoh-positive").unwrap().checked(), Some(true));
    assert!(has_word(&bench, cx, "Ricoh GR · Positive Film"));
    assert!(has_word(&bench, cx, "chất ảnh đường phố"));

    for unused in ["6", "7", "8", "9"] {
        bench.press(cx, unused);
        assert_eq!(cx.read_entity(&bench.view, |view, _| view.params().film), "ricoh-positive", "phím {unused}");
    }
    bench.press(cx, "0");
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.params().film), "none");
    bench.press(cx, "3");
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.params().film), "ricoh-bleach");
    assert!(has_word(&bench, cx, "Ricoh GR · Bleach Bypass"));

    // Xem thử hãng khác khi chưa chọn màu mới: giữ màu đang áp và đánh dấu hãng đang dùng (US1/AC4).
    bench.click(cx, "maker-leica");
    assert_eq!(bench.find(cx, "maker-leica").unwrap().selected(), Some(true));
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.params().film), "ricoh-bleach");
    assert!(has_word(&bench, cx, "Ricoh GR · Bleach Bypass"));
    assert_eq!(bench.find(cx, "maker-ricoh").unwrap().description(), Some("đang dùng"));

    // Đang ở mục khác mục Màu, phím số vẫn chọn trong hãng đang mở trên khay (EC6, EC1).
    bench.press(cx, "cmd-2");
    assert!(bench.find(cx, "maker-leica").is_none());
    bench.press(cx, "1");
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.params().film), "leica-classic");
    bench.press(cx, "8");
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.params().film), "leica-classic");
    bench.press(cx, "cmd-1");
    assert_eq!(bench.find(cx, "film-leica-classic").unwrap().checked(), Some(true));
    assert!(has_word(&bench, cx, "Leica · Classic"));

    // Chọn từ thanh menu macOS (ChooseFilm) cũng áp đúng màu và tự mở đúng hãng (FR-007).
    let sony_fl = mau_phim_core::film::FILMS.iter().position(|f| f.id == "sony-fl").unwrap();
    bench.act(cx, |window, cx| {
        use gpui_kit::Action as _;
        window.dispatch_action(crate::commands::ChooseFilm(sony_fl).boxed_clone(), cx);
    });
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.params().film), "sony-fl");
    assert_eq!(bench.find(cx, "maker-sony").unwrap().selected(), Some(true));
    assert!(has_word(&bench, cx, "Sony · FL"));

    // Đổi ngôn ngữ sang tiếng Anh và cửa sổ nhỏ nhất 960×640 (EC5).
    let small = Setup::new().window(960., 640.).photo("IMG_1.JPG", 1).open(cx);
    small.wait(cx, "cửa sổ 960×640", |view| view.is_ready());
    let panel_left = f32::from(small.find(cx, "panel").unwrap().bounds().left());
    for id in makers {
        let b = small.find(cx, id).unwrap().bounds();
        assert!(f32::from(b.left()) >= 132. && f32::from(b.right()) <= panel_left && f32::from(b.bottom()) <= 640.);
    }
    let export_b = small.find(cx, "export").unwrap().bounds();
    assert!(f32::from(export_b.bottom()) <= 640.);
    // Chọn màu thứ 9 (Acros), sang hãng khác rồi quay về Fujifilm: ô đang chọn vẫn tự cuộn vào tầm nhìn.
    small.press(cx, "9");
    small.click(cx, "maker-ricoh");
    small.click(cx, "maker-fujifilm");
    small.frame(cx);
    let acros_b = small.find(cx, "film-acros").unwrap().bounds();
    assert!(f32::from(acros_b.left()) >= 132. && f32::from(acros_b.right()) <= panel_left, "{acros_b:?}");

    small.click(cx, "maker-leica");
    small.press(cx, "1");
    small.click(cx, "language-en");
    assert!(has_word(&small, cx, "Leica · Classic"));
    assert!(has_word(&small, cx, "Subtle warmth, balanced contrast"));
    assert_eq!(small.find(cx, "maker-leica").unwrap().description(), Some("in use"));
}

#[gpui_kit::test]
fn camera_makers_render_distinct_colour_and_mono_looks(cx: &mut TestAppContext) {
    let bench = Setup::new().photo("IMG_1.JPG", 1).open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    let plain = cx.read_entity(&bench.view, |view, _| view.picture_id());

    // Chọn màu có sắc của Ricoh GR, kéo Cường độ về 0% rồi lên 100% và giữ xem ảnh gốc (US1/AC5, US2/AC3).
    bench.click(cx, "maker-ricoh");
    bench.click(cx, "film-ricoh-bleach");
    bench.wait(cx, "màu Bleach Bypass", |view| view.picture_id() != plain && view.is_settled());
    let bleach_pic = cx.read_entity(&bench.view, |view, _| view.picture_id());

    bench.wait(cx, "ảnh gốc đã dựng", |view| view.has_original());
    bench.hold(cx, "compare");
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.picture_id()), plain);
    bench.release(cx, "compare");
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.picture_id()), bleach_pic);

    bench.drag(cx, "slider-strength", &[0.8, 0.0]);
    bench.wait(cx, "cường độ 0%", |view| view.params().strength == 0.0 && view.is_settled());
    bench.drag(cx, "slider-strength", &[0.0, 1.0]);
    bench.wait(cx, "cường độ 100%", |view| view.params().strength == 100.0 && view.is_settled());

    // Chọn Leica · Monochrome và xuất JPEG: toàn bộ điểm ảnh phải thuần xám (US2/AC2).
    bench.click(cx, "maker-leica");
    bench.press(cx, "5");
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.params().film), "leica-monochrome");
    bench.wait(cx, "Leica Monochrome", |view| view.is_settled());
    let out_mono = bench.folder("xuat_mono");
    bench.click(cx, "export");
    let chosen = out_mono.clone();
    cx.simulate_path_prompt_response(move |_| Some(vec![chosen]));
    bench.wait(cx, "xuất mono xong", |view| {
        view.notice("export").is_some_and(|n| n.kind == crate::notices::Kind::Done)
    });
    let mono_img = image::open(out_mono.join("IMG_1.jpg")).unwrap().into_rgb8();
    assert!(
        mono_img.pixels().all(|p| p.0[0].abs_diff(p.0[1]) <= 2 && p.0[1].abs_diff(p.0[2]) <= 2),
        "ảnh đen trắng Leica không được còn màu"
    );
    let levels: std::collections::HashSet<u8> = mono_img.pixels().map(|p| p.0[0]).collect();
    assert!(levels.len() > 50, "phải giàu sắc độ xám: {}", levels.len());

    // Chọn Canon · Autumn Hues và xuất JPEG: ảnh xuất có màu khác hẳn bản đen trắng (US2/AC1, US2/AC3).
    bench.click(cx, "maker-canon");
    bench.click(cx, "film-canon-autumn");
    bench.wait(cx, "Canon Autumn Hues", |view| view.is_settled());
    let out_colour = bench.folder("xuat_mau");
    bench.click(cx, "export");
    let chosen = out_colour.clone();
    cx.simulate_path_prompt_response(move |_| Some(vec![chosen]));
    bench.wait(cx, "xuất màu xong", |view| {
        view.notice("export").is_some_and(|n| n.kind == crate::notices::Kind::Done)
            && out_colour.join("IMG_1.jpg").is_file()
    });
    let colour_img = image::open(out_colour.join("IMG_1.jpg")).unwrap().into_rgb8();
    assert!(colour_img.pixels().any(|p| p.0[0].abs_diff(p.0[2]) > 30), "ảnh màu Canon phải có sắc độ rõ");
}

#[gpui_kit::test]
fn ai_and_saved_looks_follow_the_film_maker(cx: &mut TestAppContext) {
    let bench = Setup::new().photo("IMG_1.JPG", 1).photo("IMG_2.JPG", 2).photo("IMG_3.JPG", 3).open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());

    // Nhờ AI gợi ý phong cách đường phố: AI trả về Ricoh GR · Positive Film và khay tự nhảy sang Ricoh GR (US3/AC1).
    bench.click(cx, "wish");
    bench.act(cx, |window, cx| gpui_kit::test::TestWindowExt::input(window, "đường phố ricoh", cx));
    bench.click(cx, "ask-ai");
    bench.click(cx, "agree");
    bench.wait(cx, "AI trả lời", |view| view.reason().is_some());
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.params().film), "ricoh-positive");
    assert_eq!(bench.find(cx, "maker-ricoh").unwrap().selected(), Some(true));
    assert_eq!(bench.find(cx, "film-ricoh-positive").unwrap().checked(), Some(true));
    assert!(has_word(&bench, cx, "Ricoh GR · Positive Film"));

    // Sang ảnh 2 chưa chỉnh: khay giữ nguyên hãng đang xem (Ricoh GR) để tiện làm tiếp loạt ảnh (EC4).
    bench.click(cx, "photo-IMG_2");
    bench.wait(cx, "ảnh thứ hai", |view| view.is_ready());
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.params().film), "none");
    assert_eq!(bench.find(cx, "maker-ricoh").unwrap().selected(), Some(true));

    // Chọn Leica · Classic trên ảnh 2, lưu vào "Kiểu của tôi" và chép kiểu (US3/AC2).
    bench.click(cx, "maker-leica");
    bench.click(cx, "film-leica-classic");
    bench.press(cx, "cmd-c");
    bench.click(cx, "save-look");
    bench.act(cx, |window, cx| gpui_kit::test::TestWindowExt::input(window, "Phố Leica", cx));
    bench.press(cx, "enter");
    bench.wait(cx, "đã lưu kiểu", |view| view.notice("look").is_some());

    // Quay lại ảnh 1 (đang dùng Ricoh GR): khay tự chuyển về Ricoh GR (EC4).
    bench.click(cx, "photo-IMG_1");
    bench.wait(cx, "về ảnh đầu", |view| view.is_ready());
    assert_eq!(bench.find(cx, "maker-ricoh").unwrap().selected(), Some(true));

    // Sang ảnh 3 chưa chỉnh (khay đang ở Ricoh GR), dán kiểu Leica → khay nhảy sang Leica; hoàn tác rồi áp "Kiểu của tôi" → khay vẫn mở đúng Leica (US3/AC2, EC2).
    bench.click(cx, "photo-IMG_3");
    bench.wait(cx, "ảnh thứ ba", |view| view.is_ready());
    assert_eq!(bench.find(cx, "maker-ricoh").unwrap().selected(), Some(true));
    bench.press(cx, "cmd-v");
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.params().film), "leica-classic");
    assert_eq!(bench.find(cx, "maker-leica").unwrap().selected(), Some(true));

    bench.press(cx, "cmd-z");
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.params().film), "none");
    bench.click(cx, "maker-fujifilm");
    assert_eq!(bench.find(cx, "maker-fujifilm").unwrap().selected(), Some(true));
    bench.click(cx, "look-0");
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.params().film), "leica-classic");
    assert_eq!(bench.find(cx, "maker-leica").unwrap().selected(), Some(true));
}

/// Màu phim nhận được trùng với màu đang áp thì khay vẫn phải mở đúng hãng (US3/AC1, US3/AC2).
#[gpui_kit::test]
fn tray_returns_to_the_maker_of_the_same_film(cx: &mut TestAppContext) {
    let bench = Setup::new().photo("IMG_1.JPG", 1).open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    let open_maker = |cx: &mut TestAppContext| cx.read_entity(&bench.view, |view, _| view.maker.id());

    bench.click(cx, "maker-ricoh");
    bench.click(cx, "film-ricoh-positive");
    bench.press(cx, "cmd-c");
    bench.click(cx, "save-look");
    bench.act(cx, |window, cx| gpui_kit::test::TestWindowExt::input(window, "Phố", cx));
    bench.press(cx, "enter");
    bench.wait(cx, "đã lưu kiểu", |view| view.notice("look").is_some());

    // Chỉ chỉnh sáng tối thì khay đứng yên ở hãng đang xem thử (US1/AC4).
    bench.click(cx, "maker-leica");
    bench.press(cx, "]");
    assert_eq!(open_maker(cx), "leica", "chỉnh thanh không được đổi hãng đang xem");

    let mut lost = Vec::new();
    bench.press(cx, "cmd-v");
    if open_maker(cx) != "ricoh" {
        lost.push("dán kiểu");
    }
    bench.click(cx, "maker-leica");
    bench.click(cx, "look-0");
    if open_maker(cx) != "ricoh" {
        lost.push("kiểu đã lưu");
    }
    bench.click(cx, "maker-leica");
    bench.click(cx, "wish");
    bench.act(cx, |window, cx| gpui_kit::test::TestWindowExt::input(window, "đường phố ricoh", cx));
    bench.click(cx, "ask-ai");
    bench.click(cx, "agree");
    bench.wait(cx, "AI trả lời", |view| view.reason().is_some());
    if open_maker(cx) != "ricoh" {
        lost.push("AI");
    }
    assert_eq!(cx.read_entity(&bench.view, |view, _| view.params().film), "ricoh-positive");
    assert!(lost.is_empty(), "khay không về hãng của màu đang dùng sau: {lost:?}");
}
