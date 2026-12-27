//! Dấu giữ hoặc loại của các ảnh trong một thư mục. Ảnh không bao giờ bị xoá hay di chuyển.

use std::{
    collections::BTreeMap,
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::{Error, Result};

const VERSION: u64 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mark {
    Keep,
    Reject,
}

/// Theo tên file, để chép cả thư mục sang chỗ khác vẫn đúng.
pub type Marks = BTreeMap<String, Mark>;

#[derive(Serialize)]
struct Saved<'a> {
    version: u64,
    marks: &'a Marks,
}

pub fn file_for(folder: &Path) -> PathBuf {
    folder.join(".mauphim/marks.json")
}

/// File chưa có hoặc hỏng thì coi như chưa đánh dấu ảnh nào.
pub fn load(folder: &Path) -> Result<Marks> {
    let text = match fs::read_to_string(file_for(folder)) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Marks::new()),
        Err(error) if error.kind() == ErrorKind::InvalidData => return Ok(Marks::new()),
        Err(error) => return Err(error.into()),
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else { return Ok(Marks::new()) };
    if value["version"].as_u64().is_some_and(|version| version > VERSION) {
        return Err(Error::NewerVersion);
    }
    let marks = value["marks"].as_object().into_iter().flatten();
    Ok(marks.filter_map(|(name, mark)| Some((name.clone(), Mark::deserialize(mark).ok()?))).collect())
}

/// Ghi file tạm rồi đổi tên, nên ghi hỏng giữa chừng vẫn còn bản cũ.
pub fn save(folder: &Path, marks: &Marks) -> Result<()> {
    if let Err(Error::NewerVersion) = load(folder) {
        return Err(Error::NewerVersion);
    }
    let file = file_for(folder);
    if marks.is_empty() && !file.exists() {
        return Ok(());
    }
    let text =
        serde_json::to_vec_pretty(&Saved { version: VERSION, marks }).map_err(|e| Error::Other(e.to_string()))?;
    // Thư mục ảnh đã biến mất thì báo lỗi, không tạo lại nó.
    let home = file.with_file_name("");
    if let Err(error) = fs::create_dir(&home)
        && error.kind() != ErrorKind::AlreadyExists
    {
        return Err(error.into());
    }
    let part = file.with_extension("json.part");
    let written = fs::write(&part, text).and_then(|()| fs::rename(&part, &file));
    if written.is_err() {
        let _ = fs::remove_file(&part);
    }
    Ok(written?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_stay_safe() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path();
        assert!(load(folder).unwrap().is_empty());
        save(folder, &Marks::new()).unwrap();
        assert!(!folder.join(".mauphim").exists(), "chưa đánh dấu gì thì không tạo gì cạnh ảnh");

        let marks = Marks::from([("Ảnh 1.CR2".into(), Mark::Keep), ("IMG_2.JPG".into(), Mark::Reject)]);
        save(folder, &marks).unwrap();
        assert_eq!(load(folder).unwrap(), marks);
        save(folder, &Marks::new()).unwrap();
        assert!(load(folder).unwrap().is_empty(), "bỏ hết dấu cũng phải nhớ");

        // Một dấu lạ không làm mất các dấu khác; file hỏng thì bắt đầu lại.
        let put = |text: &str| fs::write(file_for(folder), text).unwrap();
        put(r#"{"version": 1, "marks": {"a.jpg": "keep", "b.jpg": "sao", "c.jpg": 5}}"#);
        assert_eq!(load(folder).unwrap(), Marks::from([("a.jpg".into(), Mark::Keep)]));
        put("{ hỏng");
        assert!(load(folder).unwrap().is_empty());
        save(folder, &marks).unwrap();

        // Của app mới hơn thì không đọc nhầm và không ghi đè.
        let newer = r#"{"version": 2, "marks": "kiểu mới"}"#;
        put(newer);
        assert!(matches!(load(folder), Err(Error::NewerVersion)));
        assert!(matches!(save(folder, &marks), Err(Error::NewerVersion)));
        assert_eq!(fs::read_to_string(file_for(folder)).unwrap(), newer);

        assert!(matches!(save(&folder.join("đã rút thẻ"), &marks), Err(Error::NotFound(_))));
    }
}
