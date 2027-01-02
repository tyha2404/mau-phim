//! Những gì app nhớ giữa các lần mở. Bản chỉnh của ảnh không nằm ở đây mà nằm cạnh ảnh.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use mau_phim_core::export::Output;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub folder: Option<PathBuf>,
    /// Người dùng đã đồng ý gửi ảnh cho AI.
    pub ai_consent: bool,
    /// Đã đồng ý cả việc gửi ảnh đã chỉnh để AI xem lại, và để AI tìm trên mạng.
    pub ai_consent_review: bool,
    /// Đã đồng ý riêng việc gửi phần cắt ở độ phân giải thật để AI chấm nét.
    pub ai_sharp_consent: bool,
    pub language: Language,
    pub output: Output,
}

/// Lựa chọn trong menu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    Vi,
    En,
    /// Cả khi file ghi một ngôn ngữ mà bản này chưa biết.
    #[default]
    #[serde(other)]
    System,
}

/// `~/Library/Application Support/app.mau-phim.desktop/settings.json`
pub fn default_file() -> Option<PathBuf> {
    let home = std::env::home_dir()?;
    Some(home.join("Library/Application Support/app.mau-phim.desktop/settings.json"))
}

impl Settings {
    /// File chưa có hoặc hỏng thì về mặc định.
    pub fn load(file: &Path) -> Self {
        let text = match fs::read_to_string(file) {
            Ok(text) => text,
            Err(error) => {
                if error.kind() != io::ErrorKind::NotFound {
                    eprintln!("mau-phim: settings: {error}");
                }
                return Self::default();
            }
        };
        serde_json::from_str(&text).unwrap_or_else(|error| {
            eprintln!("mau-phim: settings: {error}");
            Self::default()
        })
    }

    pub fn save(&self, file: &Path) -> io::Result<()> {
        if let Some(folder) = file.parent() {
            fs::create_dir_all(folder)?;
        }
        // Ghi file tạm rồi đổi tên, nên ghi hỏng giữa chừng vẫn còn bản cũ.
        let part = file.with_extension("json.part");
        fs::write(&part, serde_json::to_vec_pretty(self)?)?;
        fs::rename(&part, file)
    }
}

#[cfg(test)]
mod tests {
    use mau_phim_core::export::Size;

    use super::*;

    #[test]
    fn settings_survive() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("app/settings.json");
        assert_eq!(Settings::load(&file), Settings::default());
        let output = Output { size: Size::Send, info: false };
        let settings = Settings {
            folder: Some("/Ảnh/Đà Lạt".into()),
            ai_consent: true,
            ai_consent_review: true,
            ai_sharp_consent: true,
            language: Language::En,
            output,
        };
        settings.save(&file).unwrap();
        assert_eq!(Settings::load(&file), settings);
        assert_eq!(fs::read_dir(file.parent().unwrap()).unwrap().count(), 1, "không để lại file tạm");
        fs::write(&file, "{hỏng").unwrap();
        assert_eq!(Settings::load(&file), Settings::default());
        // File của bản khác, thiếu trường, thì phần đọc được vẫn dùng.
        fs::write(&file, r#"{"ai_consent": true, "lạ": 1}"#).unwrap();
        assert!(Settings::load(&file).ai_consent);
    }

    #[test]
    fn unknown_size_exports_in_full() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings.json");
        let folder = Some(PathBuf::from("/Anh"));
        // File chưa có phần này, rồi file của một bản mới hơn.
        for (output, info) in [("", true), (r#", "output": {"size": "poster", "info": false}"#, false)] {
            fs::write(&file, format!(r#"{{"folder": "/Anh"{output}}}"#)).unwrap();
            let wanted = Output { size: Size::Full, info };
            assert_eq!(
                Settings::load(&file),
                Settings { folder: folder.clone(), output: wanted, ..Settings::default() }
            );
        }
    }

    #[test]
    fn old_settings_follow_the_system() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings.json");
        let folder = Some(PathBuf::from("/Anh"));
        fs::write(&file, r#"{"folder": "/Anh", "ai_consent": true}"#).unwrap();
        let wanted = Settings { folder: folder.clone(), ai_consent: true, ..Settings::default() };
        assert_eq!(Settings::load(&file), wanted);
        // Ngôn ngữ của một bản mới hơn: không vì nó mà mất thư mục.
        fs::write(&file, r#"{"folder": "/Anh", "ai_consent": true, "language": "ja"}"#).unwrap();
        assert_eq!(Settings::load(&file), wanted);
    }
}
