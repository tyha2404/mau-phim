//! Nhớ những gì đã thấy ở từng ảnh, để mở lại thư mục không phải đọc lại. Nằm trong dữ liệu của app,
//! không bao giờ ở thư mục ảnh.

use std::{
    collections::BTreeMap,
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

use serde::{Deserialize, Serialize};

use crate::{
    Error, Result,
    best::{Look, Opinion},
};

/// Theo tên file.
pub type Known = BTreeMap<String, Entry>;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    size: u64,
    /// Giờ sửa file, tính bằng nano giây.
    modified: u64,
    /// `None` khi file không đọc được: cũng không cần thử lại tới khi nó đổi.
    pub look: Option<Look>,
    /// Ý kiến của AI về độ nét; mất đi khi file đổi, vì cả mục này được đo lại.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ai: Option<Opinion>,
}

const VERSION: u64 = 1;

impl Entry {
    /// `None` khi không còn file.
    pub fn new(photo: &Path, look: Option<Look>) -> Option<Self> {
        stamp(photo).map(|(size, modified)| Self { size, modified, look, ai: None })
    }

    /// File vẫn là file đã xem.
    pub fn is_of(&self, photo: &Path) -> bool {
        stamp(photo) == Some((self.size, self.modified))
    }
}

fn stamp(photo: &Path) -> Option<(u64, u64)> {
    let file = fs::metadata(photo).ok()?;
    let modified = file.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    Some((file.len(), modified.as_nanos() as u64))
}

/// Tên file theo mã FNV-1a của đường dẫn thư mục: ổn định giữa các bản app.
pub fn file_for(dir: &Path, folder: &Path) -> PathBuf {
    let mix = |code: u64, byte: &u8| (code ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3);
    let code = folder.as_os_str().as_encoded_bytes().iter().fold(0xcbf2_9ce4_8422_2325, mix);
    dir.join(format!("{code:016x}.json"))
}

#[derive(Serialize)]
struct Saved<'a> {
    version: u64,
    folder: &'a Path,
    photos: &'a Known,
}

/// File chưa có, hỏng hoặc của thư mục khác thì coi như chưa xem ảnh nào.
pub fn load(file: &Path, folder: &Path) -> Result<Known> {
    let text = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::InvalidData) => return Ok(Known::new()),
        Err(error) => return Err(error.into()),
    };
    let Ok(mut value) = serde_json::from_str::<serde_json::Value>(&text) else { return Ok(Known::new()) };
    if value["version"].as_u64().is_some_and(|version| version > VERSION) {
        return Err(Error::NewerVersion);
    }
    if value["folder"].as_str().map(Path::new) != Some(folder) {
        return Ok(Known::new());
    }
    Ok(Known::deserialize(value["photos"].take()).unwrap_or_default())
}

/// Ghi file tạm rồi đổi tên. Không ghi đè file của bản app mới hơn.
pub fn save(file: &Path, folder: &Path, known: &Known) -> Result<()> {
    if let Err(Error::NewerVersion) = load(file, folder) {
        return Err(Error::NewerVersion);
    }
    let saved = Saved { version: VERSION, folder, photos: known };
    let text = serde_json::to_vec(&saved).map_err(|e| Error::Other(e.to_string()))?;
    fs::create_dir_all(file.parent().unwrap_or(file))?;
    let part = file.with_extension("json.part");
    let written = fs::write(&part, text).and_then(|()| fs::rename(&part, file));
    if written.is_err() {
        let _ = fs::remove_file(&part);
    }
    Ok(written?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seen_photos_are_kept_safely() {
        let dir = tempfile::tempdir().unwrap();
        let (folder, data) = (dir.path().join("ảnh"), dir.path().join("dữ liệu"));
        fs::create_dir(&folder).unwrap();
        let photo = folder.join("IMG_1.JPG");
        fs::write(&photo, "một").unwrap();

        let file = file_for(&data, &folder);
        assert!(file.starts_with(&data));
        assert_ne!(file, file_for(&data, &dir.path().join("thư mục khác")));
        assert!(load(&file, &folder).unwrap().is_empty(), "chưa có file thì chưa biết gì");

        let entry = Entry::new(&photo, None).unwrap();
        let known = Known::from([("IMG_1.JPG".to_owned(), entry.clone())]);
        save(&file, &folder, &known).unwrap();
        assert_eq!(load(&file, &folder).unwrap(), known);
        // Trùng mã nhưng là thư mục khác thì không dùng.
        assert!(load(&file, &dir.path().join("khác")).unwrap().is_empty());

        // Đổi nội dung (cỡ khác) hoặc mất file thì không còn là ảnh đã xem.
        assert!(entry.is_of(&photo));
        fs::write(&photo, "hai hai").unwrap();
        assert!(!entry.is_of(&photo));
        // Cùng cỡ mà giờ sửa khác cũng vậy.
        let now = Entry::new(&photo, None).unwrap();
        let later = std::time::SystemTime::now() + std::time::Duration::from_secs(5);
        fs::File::options().write(true).open(&photo).unwrap().set_modified(later).unwrap();
        assert!(!now.is_of(&photo));
        fs::remove_file(&photo).unwrap();
        assert!(!now.is_of(&photo) && Entry::new(&photo, None).is_none());

        // Hỏng thì coi như chưa xem, và ghi lại được.
        fs::write(&file, "{ hỏng").unwrap();
        assert!(load(&file, &folder).unwrap().is_empty());
        save(&file, &folder, &known).unwrap();

        // Của app mới hơn thì không đọc nhầm và không ghi đè.
        let newer = r#"{"version": 99, "folder": "x", "photos": "kiểu mới"}"#;
        fs::write(&file, newer).unwrap();
        assert!(matches!(load(&file, &folder), Err(Error::NewerVersion)));
        assert!(matches!(save(&file, &folder, &known), Err(Error::NewerVersion)));
        assert_eq!(fs::read_to_string(&file).unwrap(), newer);
    }
}
