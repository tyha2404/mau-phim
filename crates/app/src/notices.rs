//! Các thông báo nổi trên vùng ảnh. Phần này chỉ giữ danh sách; `workspace` vẽ và đếm giờ.

use gpui_kit::SharedString;

/// Nhiều nhất bấy nhiêu thông báo hiện cùng lúc.
pub const SHOWN: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Done,
    Running,
    Error,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Notice {
    /// Việc sinh ra nó: cùng việc thì thông báo mới thay thông báo cũ.
    pub key: SharedString,
    pub kind: Kind,
    pub text: SharedString,
}

impl Notice {
    pub fn new(key: impl Into<SharedString>, kind: Kind, text: impl Into<SharedString>) -> Self {
        Self { key: key.into(), kind, text: text.into() }
    }
}

#[derive(Default)]
pub struct Notices {
    all: Vec<Notice>,
}

impl Notices {
    pub fn push(&mut self, notice: Notice) {
        if let Some(old) = self.all.iter_mut().find(|old| old.key == notice.key) {
            *old = notice;
            return;
        }
        // Hết chỗ thì bỏ thông báo thành công cũ nhất; lỗi và việc đang chạy luôn được giữ.
        if self.all.len() >= SHOWN
            && let Some(at) = self.all.iter().position(|old| old.kind == Kind::Done)
        {
            self.all.remove(at);
        }
        self.all.push(notice);
    }

    pub fn dismiss(&mut self, key: &str) {
        self.all.retain(|notice| notice.key != key);
    }

    pub fn get(&self, key: &str) -> Option<&Notice> {
        self.all.iter().find(|notice| notice.key == key)
    }

    /// Những thông báo đang hiện, cũ trước mới sau.
    pub fn shown(&self) -> &[Notice] {
        &self.all[self.all.len().saturating_sub(SHOWN)..]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(notices: &Notices) -> Vec<&str> {
        notices.shown().iter().map(|n| n.key.as_ref()).collect()
    }

    #[test]
    fn errors_are_kept() {
        let mut notices = Notices::default();
        let mut push = |key: &'static str, kind, text: &'static str| {
            notices.push(Notice::new(key, kind, text));
        };
        push("save", Kind::Error, "chưa lưu");
        push("export", Kind::Running, "1/3");
        push("export", Kind::Done, "xong");
        push("apply", Kind::Done, "đã áp");
        assert_eq!(keys(&notices), ["save", "export", "apply"]);
        assert_eq!(notices.get("export").unwrap().text, "xong");

        // Quá ba cái thì bỏ thông báo thành công cũ nhất, không bỏ lỗi.
        notices.push(Notice::new("ai", Kind::Error, "hết giờ"));
        assert_eq!(keys(&notices), ["save", "apply", "ai"]);
        notices.push(Notice::new("export", Kind::Running, "1/9"));
        notices.push(Notice::new("folder", Kind::Error, "mất thư mục"));
        // Bốn cái đều cần giữ: cái cũ nhất ẩn đi, và hiện lại khi có chỗ.
        assert_eq!(keys(&notices), ["ai", "export", "folder"]);
        notices.dismiss("folder");
        assert_eq!(keys(&notices), ["save", "ai", "export"]);
        // Thông báo thành công mới vẫn hiện, dù đã đủ ba cái quan trọng hơn.
        notices.push(Notice::new("copy", Kind::Done, "đã chép"));
        assert_eq!(keys(&notices), ["ai", "export", "copy"]);
        notices.dismiss("copy");
        assert_eq!(keys(&notices), ["save", "ai", "export"]);
    }
}
