//! Hai ngôn ngữ của app. Mỗi câu được viết bằng cả hai ngay chỗ dùng nó, nên không thể thiếu một bản.
//!
//! Ngôn ngữ đang dùng nằm ở luồng giao diện. Việc chạy ở nền không tự tạo câu chữ: nó trả về `Say`.

use std::{cell::Cell, fmt};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lang {
    #[default]
    Vi,
    En,
}

thread_local! {
    static NOW: Cell<Lang> = const { Cell::new(Lang::Vi) };
    static SYSTEM: Cell<Lang> = const { Cell::new(Lang::Vi) };
}

impl Lang {
    /// Theo ngôn ngữ đầu tiên người dùng chọn cho máy, dạng "vi-VN" hoặc "en".
    pub fn of_locale(locale: Option<&str>) -> Self {
        let first = locale.and_then(|locale| locale.split(['-', '_']).next());
        if first == Some("vi") { Self::Vi } else { Self::En }
    }
}

pub fn now() -> Lang {
    NOW.get()
}

/// Ngôn ngữ của máy; đặt một lần khi mở app.
pub fn system() -> Lang {
    SYSTEM.get()
}

pub fn set_system(lang: Lang) {
    SYSTEM.set(lang);
}

pub fn use_lang(lang: Lang) {
    NOW.set(lang);
}

/// Câu cố định bằng hai ngôn ngữ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Both {
    pub vi: &'static str,
    pub en: &'static str,
}

impl Both {
    pub fn text(self) -> &'static str {
        match now() {
            Lang::Vi => self.vi,
            Lang::En => self.en,
        }
    }
}

pub const fn both(vi: &'static str, en: &'static str) -> Both {
    Both { vi, en }
}

pub fn tr(vi: &'static str, en: &'static str) -> &'static str {
    both(vi, en).text()
}

/// Một câu giữ sẵn cả hai ngôn ngữ: đổi ngôn ngữ thì câu đang hiện cũng đổi.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Say {
    pub vi: String,
    pub en: String,
}

impl Say {
    pub fn new(vi: impl Into<String>, en: impl Into<String>) -> Self {
        Self { vi: vi.into(), en: en.into() }
    }

    pub fn after(&self, start: &str) -> Self {
        Self { vi: format!("{start}{}", self.vi), en: format!("{start}{}", self.en) }
    }

    /// Ghép nhiều câu thành một đoạn.
    pub fn join(all: impl IntoIterator<Item = Say>) -> Self {
        let (vi, en): (Vec<_>, Vec<_>) = all.into_iter().map(|say| (say.vi, say.en)).unzip();
        Self::new(vi.join(" "), en.join(" "))
    }

    pub fn text(&self) -> &str {
        match now() {
            Lang::Vi => &self.vi,
            Lang::En => &self.en,
        }
    }
}

/// Chữ không cần dịch, như tên file.
impl From<&str> for Say {
    fn from(text: &str) -> Self {
        Self::new(text, text)
    }
}

impl From<Both> for Say {
    fn from(Both { vi, en }: Both) -> Self {
        Self::new(vi, en)
    }
}

impl fmt::Display for Say {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.text())
    }
}

/// `say!("Đã xuất {n} ảnh.", "Exported {n} photos.")`
#[macro_export]
macro_rules! say {
    ($vi:literal, $en:literal) => {
        $crate::lang::Say { vi: format!($vi), en: format!($en) }
    };
}

/// "1 photo", "3 photos"
pub fn photos(count: usize) -> String {
    format!("{count} {}", if count == 1 { "photo" } else { "photos" })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_the_system() {
        for (locale, wanted) in [
            (Some("vi-VN"), Lang::Vi),
            (Some("vi"), Lang::Vi),
            (Some("vi_VN.UTF-8"), Lang::Vi),
            (Some("en-US"), Lang::En),
            (Some("ja-JP"), Lang::En),
            // "vih" là một ngôn ngữ khác.
            (Some("vih"), Lang::En),
            (None, Lang::En),
        ] {
            assert_eq!(Lang::of_locale(locale), wanted, "{locale:?}");
        }
        use_lang(Lang::En);
        let n = 3;
        let said = say!("Đã xuất {n} ảnh.", "Exported {n} photos.");
        assert_eq!((tr("Xuất", "Export"), said.text()), ("Export", "Exported 3 photos."));
        use_lang(Lang::Vi);
        assert_eq!((tr("Xuất", "Export"), said.text()), ("Xuất", "Đã xuất 3 ảnh."));
        assert_eq!((photos(1), photos(2)), ("1 photo".into(), "2 photos".into()));
    }
}
