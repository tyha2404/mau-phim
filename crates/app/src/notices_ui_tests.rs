//! US3: biết ngay việc nào xong, việc nào lỗi.

use std::{
    fs,
    os::unix::fs::PermissionsExt as _,
    path::{Path, PathBuf},
};

use gpui_kit::{AppContext as _, TestAppContext, VisualTestContext, test::TestWindowExt as _};

use crate::{
    notices::{Act, Kind},
    test_support::{Bench, Setup},
};

fn export_to(bench: &Bench, cx: &mut TestAppContext, out: &Path) {
    bench.press(cx, "cmd-e");
    let out = out.to_owned();
    cx.simulate_path_prompt_response(move |_| Some(vec![out]));
    bench.frame(cx);
}

fn said(bench: &Bench, cx: &mut TestAppContext, key: &'static str) -> String {
    cx.read_entity(&bench.view, |view, _| view.notice(key).unwrap_or_else(|| panic!("thiếu {key}")).text.to_string())
}

fn is(kind: Kind, key: &'static str) -> impl Fn(&crate::workspace::Workspace) -> bool {
    move |view| view.notice(key).is_some_and(|notice| notice.kind == kind)
}

fn film(bench: &Bench, cx: &mut TestAppContext) -> String {
    cx.read_entity(&bench.view, |view, _| view.params().film)
}

fn revealed(bench: &Bench, cx: &mut TestAppContext) -> Option<PathBuf> {
    cx.read_entity(&bench.view, |view, _| {
        view.notice("export")?.acts.iter().find_map(|act| match act {
            Act::Reveal(path) => Some(path.clone()),
            _ => None,
        })
    })
}

#[gpui_kit::test]
fn tells_how_the_export_went(cx: &mut TestAppContext) {
    let bench = Setup::new()
        .photo("IMG_1.JPG", 1)
        .photo("IMG_2.JPG", 2)
        .file("IMG_3.JPG", "không phải ảnh")
        .photo("IMG_4.JPG", 4)
        .open(cx);
    cx.update(|cx| cx.set_app_identity("test", "MauPhim"));
    bench.act(cx, |window, _| window.activate_window());
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());

    // Một ảnh: nói tên file, và mở được đúng file đó trong Finder.
    let one = bench.folder("một");
    export_to(&bench, cx, &one);
    bench.wait(cx, "xuất xong", is(Kind::Done, "export"));
    assert_eq!(said(&bench, cx, "export"), "Đã xuất IMG_1.jpg");
    assert_eq!(bench.find(cx, "reveal").unwrap().label(), Some("Hiện trong Finder"));
    assert_eq!(revealed(&bench, cx), Some(one.join("IMG_1.jpg")));
    // Thông báo nằm trên vùng ảnh, trên khay màu.
    let (notice, films) = (bench.find(cx, "notice-export").unwrap(), bench.find(cx, "film-none").unwrap());
    assert!(notice.visible() && notice.bounds().bottom() <= films.bounds().top());
    assert!(cx.shown_system_notifications().is_empty(), "đang ở trong app thì không báo qua macOS");

    // Cả bộ có một ảnh hỏng, trong lúc người dùng ở app khác.
    bench.press(cx, "cmd-a");
    let all = bench.folder("bộ");
    export_to(&bench, cx, &all);
    VisualTestContext::from_window(bench.window, cx).deactivate_window();
    bench.wait(cx, "xuất xong", is(Kind::Error, "export"));
    let text = said(&bench, cx, "export");
    assert!(text.starts_with("Đã xuất 3 ảnh.") && text.contains("Không xuất được IMG_3."), "{text}");
    assert!(revealed(&bench, cx).is_some_and(|path| path.starts_with(&all)));
    let outside = cx.shown_system_notifications();
    assert_eq!(outside.len(), 1);
    assert_eq!(outside[0].body, "Đã xuất 3 ảnh, 1 ảnh bị lỗi.");
}

#[gpui_kit::test]
fn success_goes_away(cx: &mut TestAppContext) {
    let bench = Setup::new().photo("IMG_1.JPG", 1).open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    bench.press(cx, "cmd-c");
    bench.pass(cx, 4000);
    assert!(bench.find(cx, "notice-paste").is_some());
    for _ in 0..8 {
        bench.pass(cx, 250);
    }
    assert!(bench.find(cx, "notice-paste").is_none(), "tự mất sau 5 giây");

    // Chuột ở trên thì ở lại, rời đi thì đếm lại từ đầu.
    bench.press(cx, "cmd-c");
    bench.act(cx, |window, cx| window.hover("notice-paste", cx));
    for _ in 0..40 {
        bench.pass(cx, 250);
    }
    assert!(bench.find(cx, "notice-paste").is_some());
    bench.act(cx, |window, cx| window.hover("film-none", cx));
    for _ in 0..8 {
        bench.pass(cx, 250);
    }
    assert!(bench.find(cx, "notice-paste").is_some());
    for _ in 0..16 {
        bench.pass(cx, 250);
    }
    assert!(bench.find(cx, "notice-paste").is_none());

    bench.press(cx, "cmd-c");
    bench.click(cx, "close-paste");
    assert!(bench.find(cx, "notice-paste").is_none());
}

#[gpui_kit::test]
fn errors_stay(cx: &mut TestAppContext) {
    let bench = Setup::new().photo("IMG_1.JPG", 1).file("IMG_2.JPG", "không phải ảnh").open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    bench.press(cx, "cmd-a");
    let out = bench.folder("xuất");
    export_to(&bench, cx, &out);
    bench.wait(cx, "lỗi", is(Kind::Error, "export"));
    for _ in 0..40 {
        bench.pass(cx, 250);
    }
    assert!(bench.find(cx, "notice-export").is_some(), "lỗi không tự mất");
    // Khác thông báo thành công bằng cả biểu tượng và vai trò, không chỉ màu.
    assert!(bench.find(cx, "icon-error").is_some() && bench.find(cx, "icon-done").is_none());
    assert_eq!(bench.find(cx, "notice-export").unwrap().role(), Some(gpui_kit::Role::Alert));

    // Sửa ảnh rồi thử lại: chỉ xuất lại ảnh bị lỗi, vào đúng chỗ cũ.
    crate::test_support::write_photo(&bench.photos().join("IMG_2.JPG"), 2);
    bench.click(cx, "retry-export");
    assert!(!cx.did_prompt_for_paths());
    bench.wait(cx, "thử lại xong", is(Kind::Done, "export"));
    assert!(bench.find(cx, "icon-done").is_some() && bench.find(cx, "icon-error").is_none());
    let mut files: Vec<_> = fs::read_dir(&out).unwrap().map(|file| file.unwrap().file_name()).collect();
    files.sort();
    assert_eq!(files, ["IMG_1.jpg", "IMG_2.jpg"]);

    // Nơi lưu bị khoá: thử lại chỗ cũ là vô ích, nên hỏi chỗ khác.
    let locked = bench.folder("khoá");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o555)).unwrap();
    export_to(&bench, cx, &locked);
    bench.wait(cx, "lỗi", is(Kind::Error, "export"));
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(bench.find(cx, "retry-export").unwrap().label(), Some("Chọn nơi khác"));
    bench.click(cx, "retry-export");
    let other = bench.folder("khác");
    let chosen = other.clone();
    cx.simulate_path_prompt_response(move |_| Some(vec![chosen]));
    bench.wait(cx, "xuất chỗ khác", is(Kind::Done, "export"));
    assert_eq!(fs::read_dir(&other).unwrap().count(), 2);

    // AI lỗi cũng vậy; nhờ lại thành công thì hết.
    bench.press(cx, "escape");
    bench.click(cx, "wish");
    bench.act(cx, |window, cx| window.input("thử-hỏng", cx));
    bench.press(cx, "enter");
    bench.click(cx, "agree");
    bench.wait(cx, "AI lỗi", is(Kind::Error, "ai"));
    assert!(bench.find(cx, "retry-ai").is_some());
    bench.click(cx, "wish");
    bench.press(cx, "cmd-a");
    bench.act(cx, |window, cx| window.input("ấm", cx));
    bench.click(cx, "retry-ai");
    bench.wait(cx, "AI trả lời", |view| view.reason().is_some());
    assert!(bench.find(cx, "notice-ai").is_none());
}

#[gpui_kit::test]
fn progress_stays_visible(cx: &mut TestAppContext) {
    let mut setup = Setup::new();
    // Đủ nhiều để máy nhanh cũng chưa xuất xong khi bấm Dừng.
    for n in 1..=16 {
        setup = setup.large_photo(&format!("IMG_{n}.JPG"), n);
    }
    let bench = setup.open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    bench.press(cx, "cmd-a");
    let out = bench.folder("xuất");
    export_to(&bench, cx, &out);
    let text = said(&bench, cx, "export");
    assert!(text.starts_with("Đang xuất ") && text.ends_with("/16"), "{text}");

    // Đổi ảnh và chỉnh tiếp, có thêm thông báo khác: tiến độ và nút Dừng vẫn còn.
    bench.press(cx, "right");
    bench.press(cx, "cmd-v");
    for key in ["save", "ai", "folder"] {
        cx.update_entity(&bench.view, |view, cx| view.say(key, Kind::Error, "lỗi khác", cx));
    }
    bench.frame(cx);
    assert!(cx.read_entity(&bench.view, |view, _| view.is_exporting()), "ảnh test phải đủ lớn để còn đang xuất");
    assert!(bench.find(cx, "stop-export").unwrap().visible());
    assert!(bench.find(cx, "close-export").is_none(), "việc đang chạy thì dừng chứ không đóng");
    bench.click(cx, "stop-export");
    bench.wait(cx, "đã dừng", |view| view.notice("export").is_some_and(|n| n.text.vi.contains("Đã dừng")));
    assert!(bench.find(cx, "stop-export").is_none());
}

#[gpui_kit::test]
fn undo_from_the_notice(cx: &mut TestAppContext) {
    let bench = Setup::new().photo("IMG_1.JPG", 1).photo("IMG_2.JPG", 2).photo("IMG_3.JPG", 3).open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    let folder = bench.photos();
    let saved = |film: &str| {
        ["IMG_2.JPG", "IMG_3.JPG"].iter().all(|name| {
            let edit = mau_phim_core::edits::load(&folder.join(name)).unwrap();
            edit.map_or("none".into(), |edit| edit.params.film) == film
        })
    };
    bench.press(cx, "2");
    bench.press(cx, "cmd-a");
    bench.click(cx, "apply");
    bench.wait(cx, "áp xong", is(Kind::Done, "apply"));
    assert!(saved("velvia"));
    assert_eq!(bench.find(cx, "undo-group").unwrap().label(), Some("Hoàn tác"));
    bench.click(cx, "undo-group");
    bench.wait(cx, "đã trả lại", |_| saved("none"));
    // Ảnh đang mở không nằm trong nhóm vừa nhận kiểu.
    assert_eq!(film(&bench, cx), "velvia");
    assert!(bench.find(cx, "undo-group").is_none());

    // Chỉnh tiếp rồi thì nút đó không còn đúng nữa.
    bench.click(cx, "apply");
    bench.wait(cx, "áp xong", is(Kind::Done, "apply"));
    bench.press(cx, "3");
    assert!(bench.find(cx, "undo-group").is_none());
    assert!(saved("velvia"));
}

#[gpui_kit::test]
fn notices_fit_the_smallest_window(cx: &mut TestAppContext) {
    let long = "Một cái tên file rất dài không có chỗ xuống dòng_IMG_0005_bản_cuối_cùng_thật_sự";
    let mut setup = Setup::new().window(960., 640.).photo(&format!("{long}.jpg"), 1);
    for n in 1..=4 {
        setup = setup.file(&format!("{long}_{n}.jpg"), "không phải ảnh");
    }
    let bench = setup.open(cx);
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    bench.press(cx, "cmd-a");
    let out = bench.folder("xuất");
    export_to(&bench, cx, &out);
    bench.wait(cx, "xuất xong", is(Kind::Error, "export"));
    let text = said(&bench, cx, "export");
    assert!(!text.contains(long), "tên dài phải được rút gọn: {text}");
    // Cùng lúc ba lỗi dài nhất có thể có.
    cx.update_entity(&bench.view, |view, cx| {
        for key in ["save", "apply"] {
            view.say(key, Kind::Error, text.as_str(), cx);
        }
    });
    bench.frame(cx);
    let (films, strip, panel) = (
        bench.find(cx, "film-none").unwrap().bounds(),
        bench.find(cx, "picture").unwrap().bounds(),
        bench.find(cx, "panel").unwrap().bounds(),
    );
    for key in ["export", "save", "apply"] {
        let bounds = bench.find(cx, format!("notice-{key}")).unwrap().bounds();
        assert!(bounds.top() >= gpui_kit::px(0.) && bounds.bottom() <= films.top(), "{key} {bounds:?} che khay màu");
        assert!(
            bounds.left() >= strip.left() - gpui_kit::px(16.) && bounds.right() <= panel.left(),
            "{key} {bounds:?}"
        );
        assert!(bench.find(cx, format!("close-{key}")).unwrap().visible());
    }
    for id in ["reveal", "retry-export", "export", "ask-ai"] {
        assert!(bench.find(cx, id).unwrap().visible(), "{id} bị che");
    }
    bench.click(cx, "retry-export");
    bench.wait(cx, "bấm được", |view| view.is_exporting() || view.notice("export").is_some());
}

#[gpui_kit::test]
fn tells_outside_when_ai_is_done(cx: &mut TestAppContext) {
    let setup = Setup::new().photo("IMG_1.JPG", 1);
    let settings = crate::settings::Settings {
        folder: Some(setup.photos()),
        ai_consent: true,
        ai_consent_review: true,
        ..Default::default()
    };
    let bench = setup.open_with(cx, settings);
    cx.update(|cx| cx.set_app_identity("test", "MauPhim"));
    bench.act(cx, |window, _| window.activate_window());
    bench.wait(cx, "ảnh đầu tiên", |view| view.is_ready());
    bench.press(cx, "cmd-enter");
    VisualTestContext::from_window(bench.window, cx).deactivate_window();
    bench.wait(cx, "AI trả lời", |view| !view.is_asking());
    let outside = cx.shown_system_notifications();
    assert_eq!(outside.iter().map(|each| each.body.to_string()).collect::<Vec<_>>(), ["AI đã chỉnh xong ảnh."]);
}
