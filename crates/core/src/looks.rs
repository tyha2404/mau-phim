//! Kiểu chỉnh người dùng đã lưu: mỗi kiểu là một file, nên chép sang máy khác hay gửi cho bạn được.

use std::{
    fs,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::{Error, Result, crop::Crop, edits::Params};

/// Kiểu không mang vùng, nên không theo số của bản chỉnh. Số 3 chỉ dùng khi có sửa ống kính:
/// app cũ không biết phần đó và sẽ làm mất nó.
const VERSION: u32 = 3;

pub const EXTENSION: &str = "mauphim";
/// Tên dài hơn thì hàng nào cũng bị cắt chữ.
const LONGEST: usize = 60;
/// Kiểu chỉnh chỉ vài KB; lớn hơn nhiều là chọn nhầm file.
const LARGEST: u64 = 1 << 20;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Look {
    version: u32,
    pub name: String,
    pub params: Params,
}

impl Look {
    /// `None` khi tên không còn chữ nào. Khung cắt và các vùng là của riêng ảnh nên không đi theo kiểu.
    pub fn new(name: &str, params: &Params) -> Option<Self> {
        let name = tidy(name)?;
        let params =
            Params { crop: Crop::default(), areas: Vec::new(), spots: Vec::new(), soft: false, ..params.clone() }
                .in_range();
        Some(Self { version: if params.lens { VERSION } else { 2 }, name, params })
    }
}

fn tidy(name: &str) -> Option<String> {
    let clean: String = name.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    let short: String = clean.trim().chars().take(LONGEST).collect();
    let short = short.trim().to_owned();
    (!short.is_empty()).then_some(short)
}

/// File của một kiểu. Dấu mà tên file không nhận được thì thay bằng gạch ngang.
pub fn file_for(folder: &Path, name: &str) -> PathBuf {
    let safe: String = name.chars().map(|c| if "/:\\".contains(c) || c.is_control() { '-' } else { c }).collect();
    let safe = if safe.starts_with('.') { format!("-{safe}") } else { safe };
    folder.join(format!("{safe}.{EXTENSION}"))
}

/// Đã có kiểu tên này, kể cả khi chỉ khác chữ hoa chữ thường.
pub fn exists(folder: &Path, name: &str) -> bool {
    fs::symlink_metadata(file_for(folder, name)).is_ok()
}

/// Tên này, hoặc "tên 2", "tên 3" khi đã có.
pub fn free_name(folder: &Path, name: &str) -> String {
    let next = |n: usize| if n == 1 { name.to_owned() } else { format!("{name} {n}") };
    (1..).map(next).find(|name| !exists(folder, name)).unwrap_or_default()
}

/// Mọi kiểu đọc được, xếp theo tên. File hỏng thì để yên và ghi vào log.
pub fn list(folder: &Path) -> Vec<Look> {
    let Ok(entries) = fs::read_dir(folder) else { return Vec::new() };
    let mut looks: Vec<Look> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|extension| extension == EXTENSION))
        .filter_map(|path| match read(&path) {
            // Tên trong file và tên file khác nhau thì đổi tên hay xoá sẽ nhằm vào file khác.
            Ok(look) if exists(folder, &look.name) => Some(look),
            Ok(_) => Look::new(&path.file_stem()?.to_string_lossy(), &read(&path).ok()?.params),
            Err(error) => {
                eprintln!("mau-phim: look {}: {error}", path.display());
                None
            }
        })
        .collect();
    looks.sort_by_key(|look| look.name.to_lowercase());
    looks.dedup_by(|a, b| a.name == b.name);
    looks
}

pub fn read(file: &Path) -> Result<Look> {
    #[derive(Deserialize)]
    struct Head {
        version: u32,
    }
    if fs::metadata(file)?.len() > LARGEST {
        return Err(Error::Unreadable("too large for a look".into()));
    }
    let text = fs::read(file)?;
    let unreadable = |error: serde_json::Error| Error::Unreadable(error.to_string());
    // Xem số trước: phần còn lại của bản mới hơn có thể không đọc được.
    let head: Head = serde_json::from_slice(&text).map_err(unreadable)?;
    if head.version > VERSION {
        return Err(Error::NewerVersion);
    }
    let look: Look = serde_json::from_slice(&text).map_err(unreadable)?;
    Look::new(&look.name, &look.params).ok_or_else(|| Error::Unreadable("no name".into()))
}

/// Ghi vào `file`, thay bản cũ nếu có. Ghi file tạm rồi đổi tên, nên hỏng giữa chừng vẫn còn bản cũ.
pub fn write(file: &Path, look: &Look) -> Result<()> {
    let text = serde_json::to_vec_pretty(look).map_err(|error| Error::Other(error.to_string()))?;
    fs::create_dir_all(file.parent().unwrap_or(file))?;
    let part = file.with_extension("part");
    let written = fs::write(&part, text).and_then(|()| fs::rename(&part, file));
    if written.is_err() {
        let _ = fs::remove_file(&part);
    }
    Ok(written?)
}

pub fn save(folder: &Path, look: &Look) -> Result<()> {
    write(&file_for(folder, &look.name), look)
}

pub fn remove(folder: &Path, name: &str) -> Result<()> {
    Ok(fs::remove_file(file_for(folder, name))?)
}

/// Đổi tên; ghi bản mới trước rồi mới bỏ bản cũ.
pub fn rename(folder: &Path, look: &Look, name: &str) -> Result<()> {
    let Some(next) = Look::new(name, &look.params) else { return Err(Error::Other("no name".into())) };
    let (old, new) = (file_for(folder, &look.name), file_for(folder, &next.name));
    if old == new {
        return save(folder, &next);
    }
    // Chỉ đổi chữ hoa chữ thường: trên ổ của macOS đó vẫn là một file.
    if look.name.to_lowercase() == next.name.to_lowercase() {
        fs::rename(&old, &new)?;
        return save(folder, &next);
    }
    save(folder, &next)?;
    Ok(fs::remove_file(old)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn look(name: &str, exposure: f32) -> Look {
        let crop = Crop { x: 0.1, width: 0.5, ..Crop::default() };
        Look::new(name, &Params { exposure, clarity: 20.0, crop, ..Params::default() }).unwrap()
    }

    #[test]
    fn odd_look_files_are_refused() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("looks");
        assert!(list(&folder).is_empty(), "chưa có thư mục thì chưa có kiểu nào");
        let warm = look("  Ấm / hoài cổ ", 0.5);
        assert!(warm.name == "Ấm / hoài cổ" && warm.params.crop.is_none());
        assert!(Look::new(" \n ", &warm.params).is_none());
        save(&folder, &warm).unwrap();
        assert_eq!(list(&folder), std::slice::from_ref(&warm));

        // Trùng tên, kể cả khi chỉ khác chữ hoa (ổ của macOS coi là một file).
        assert!(exists(&folder, "Ấm / hoài cổ") && !exists(&folder, "Lạnh"));
        assert_eq!(free_name(&folder, "Ấm / hoài cổ"), "Ấm / hoài cổ 2");
        assert_eq!(free_name(&folder, "Lạnh"), "Lạnh");

        // File hỏng, file mới hơn và file lạ: báo đúng loại lỗi, và không ai đụng tới chúng.
        let put = |name: &str, text: &str| {
            let file = folder.join(name);
            fs::write(&file, text).unwrap();
            file
        };
        let broken = put("Hỏng.mauphim", "{ hỏng");
        let newer = put("Mới.mauphim", r#"{"version": 99, "name": "Mới", "params": "kiểu khác"}"#);
        let strange = put("Lạ.mauphim", r#"{"name": "không có số"}"#);
        put("ghi chú.txt", "không phải kiểu");
        assert!(matches!(read(&broken), Err(Error::Unreadable(_))));
        assert!(matches!(read(&newer), Err(Error::NewerVersion)));
        assert!(matches!(read(&strange), Err(Error::Unreadable(_))));
        assert_eq!(list(&folder).len(), 1);
        assert_eq!(free_name(&folder, "Mới"), "Mới 2", "không ghi đè kiểu của bản app mới hơn");

        // Số ngoài giới hạn được đưa về trong giới hạn.
        let wild = put("Quá.mauphim", r#"{"version": 1, "name": "Quá", "params": {"exposure": 50}}"#);
        assert_eq!(read(&wild).unwrap().params.exposure, 3.0);

        // Đổi tên, rồi ghi đè, rồi xoá.
        rename(&folder, &warm, "Chiều muộn").unwrap();
        assert!(!exists(&folder, &warm.name));
        rename(&folder, &look("Chiều muộn", 0.5), "chiều muộn").unwrap();
        save(&folder, &look("chiều muộn", 1.0)).unwrap();
        let names: Vec<_> = list(&folder).into_iter().map(|look| (look.name, look.params.exposure)).collect();
        assert_eq!(names, [("chiều muộn".to_owned(), 1.0), ("Quá".to_owned(), 3.0)]);
        remove(&folder, "chiều muộn").unwrap();
        assert_eq!(list(&folder).len(), 1);
        assert!(broken.exists() && newer.exists() && strange.exists());
    }
}
