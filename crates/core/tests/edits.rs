use std::{fs, os::unix::fs::PermissionsExt};

use mau_phim_core::{
    Error,
    edits::{Edit, Params, Suggestion, file_for, load, save},
};

fn edit(exposure: f32) -> Edit {
    let params = Params { film: "velvia".into(), exposure, ..Params::default() };
    let ai = Suggestion {
        params: params.clone(),
        before: Some(Params::default()),
        reason: "Ấm hơn".into(),
        wish: "hoài cổ".into(),
        at: "1".into(),
    };
    Edit { version: 1, params, ai: Some(ai) }
}

#[test]
fn edits_survive_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let photo = dir.path().join("Ảnh 1.CR2");
    assert_eq!(load(&photo).unwrap(), None);
    save(&photo, &edit(1.0)).unwrap();
    save(&photo, &edit(1.5)).unwrap();
    // Bản chỉnh của ảnh RAW luôn mang số 7.
    assert_eq!(load(&photo).unwrap(), Some(Edit { version: 7, ..edit(1.5) }));
    assert_eq!(file_for(&photo), dir.path().join(".mauphim/Ảnh 1.CR2.json"));
    let left: Vec<_> = fs::read_dir(dir.path().join(".mauphim")).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(left, ["Ảnh 1.CR2.json"], "không để lại file tạm");

    fs::write(file_for(&photo), r#"{"params": {"exposure": 99}}"#).unwrap();
    assert_eq!(load(&photo).unwrap().unwrap().params.exposure, 3.0, "file bị sửa tay vẫn an toàn");
    fs::write(file_for(&photo), "{ hỏng").unwrap();
    assert_eq!(load(&photo).unwrap(), None, "file hỏng thì bắt đầu lại");
    save(&photo, &edit(0.5)).unwrap();

    let newer = r#"{"version": 8, "params": "kiểu mới"}"#;
    fs::write(file_for(&photo), newer).unwrap();
    assert!(matches!(load(&photo), Err(Error::NewerVersion)));
    assert!(matches!(save(&photo, &edit(0.0)), Err(Error::NewerVersion)));
    assert_eq!(fs::read_to_string(file_for(&photo)).unwrap(), newer, "không ghi đè bản của app mới hơn");
}

#[test]
fn locked_folder_is_reported() {
    let dir = tempfile::tempdir().unwrap();
    let photo = dir.path().join("a.jpg");
    let lock = |mode| fs::set_permissions(dir.path(), fs::Permissions::from_mode(mode)).unwrap();
    lock(0o555);
    let first = save(&photo, &edit(1.0));
    lock(0o755);
    assert!(matches!(first, Err(Error::ReadOnly(_))), "{first:?}");

    save(&photo, &edit(1.0)).unwrap();
    let hidden = dir.path().join(".mauphim");
    fs::set_permissions(&hidden, fs::Permissions::from_mode(0o555)).unwrap();
    let second = save(&photo, &edit(2.0));
    fs::set_permissions(&hidden, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(matches!(second, Err(Error::ReadOnly(_))), "{second:?}");
    assert_eq!(load(&photo).unwrap(), Some(edit(1.0)), "bản cũ còn nguyên");
}
