//! Các hàm có kiểu mà app gọi thẳng.

use std::{fs, path::PathBuf};

use mau_phim_core::{develop, edits::Params};
use mau_phim_service::{Detail, Reply, Service};
use serde_json::{Value, json};

fn photo(dir: &tempfile::TempDir) -> PathBuf {
    let path = dir.path().join("IMG_1.JPG");
    fs::copy(concat!(env!("CARGO_MANIFEST_DIR"), "/../../samples/m3.jpg"), &path)
        .expect("chạy scripts/fetch-sample.sh");
    path
}

fn json_of(reply: Reply) -> Value {
    match reply {
        Reply::Json(value) => value,
        Reply::Jpeg(_) => panic!("cần JSON"),
    }
}

#[test]
fn typed_calls_match() {
    let dir = tempfile::tempdir().unwrap();
    let path = photo(&dir);
    let service = Service::default();
    let call = |command: &str, args: Value| service.call(command, args).unwrap();

    let listed = service.list_folder(dir.path()).unwrap();
    assert_eq!((listed.len(), listed[0].name.as_str(), listed[0].edited), (1, "IMG_1.JPG", false));
    assert_eq!(json!(listed), json_of(call("list_folder", json!({"folder": dir.path()}))));

    let opened = service.open_photo(&path).unwrap();
    assert_eq!((opened.width, opened.height), (6000, 4000));
    assert_eq!(json!(opened), json_of(call("open_photo", json!({"path": path}))));

    let params = Params { film: "velvia".into(), exposure: 0.5, ..Params::default() };
    for (detail, extra) in [
        (Detail::Preview, json!({})),
        (Detail::Draft, json!({"draft": true})),
        (Detail::Sample(240), json!({"draft": true, "size": 240})),
    ] {
        let mut args = json!({"path": path, "params": params});
        args.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        let Reply::Jpeg(jpeg) = call("render", args) else { panic!("cần ảnh") };
        let pixels = service.pixels(&path, &params, detail).unwrap();
        assert_eq!(develop::to_jpeg(&pixels, 90).unwrap(), jpeg, "{detail:?}");
    }

    let applied = service.apply_edit(std::slice::from_ref(&path), &params);
    assert_eq!((applied[0].before.as_ref(), applied[0].error.is_none()), (Some(&Params::default()), true));
    assert_eq!(service.open_photo(&path).unwrap().edit.unwrap().params, params);
    let missing = service.list_folder(&dir.path().join("none")).unwrap_err();
    assert_eq!(missing.kind, "not_found");
}
