//! Các thông báo nổi trên vùng ảnh. Phần này chỉ giữ danh sách; `workspace` vẽ và đếm giờ.

use std::{collections::HashSet, path::PathBuf, time::Duration};

use gpui_kit::SharedString;
use mau_phim_core::{
    edits::Params,
    lang::{Say, both, photos, tr},
    looks::Look,
    marks::Mark,
    say,
};

/// Nhiều nhất bấy nhiêu thông báo hiện cùng lúc.
pub const SHOWN: usize = 3;
/// Thông báo thành công tự mất sau chừng này.
const LASTS: Duration = Duration::from_secs(5);
/// Lâu hơn khi đây là chỗ duy nhất để lấy lại thứ vừa xoá.
const LASTS_TO_RESTORE: Duration = Duration::from_secs(20);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Done,
    Running,
    Error,
}

/// Việc làm tiếp được ngay từ một thông báo.
#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    Reveal(PathBuf),
    StopExport,
    /// Xuất lại các ảnh bị lỗi; `None` khi chỗ cũ không ghi được nên phải hỏi chỗ khác.
    RetryExport {
        paths: Vec<PathBuf>,
        folder: Option<PathBuf>,
    },
    UndoGroup,
    /// Trả lại dấu của từng ảnh như trước lần đánh dấu cả nhóm.
    UndoMarks(Vec<(PathBuf, Option<Mark>)>),
    RetryApply {
        paths: Vec<PathBuf>,
        params: Params,
    },
    SaveAgain,
    RetryDraw,
    RetryAi,
    RetrySharpness,
    StopSharpness,
    OpenPhoto(PathBuf),
    RestoreLook(Look),
}

impl Act {
    pub fn id(&self) -> &'static str {
        match self {
            Self::Reveal(_) => "reveal",
            Self::StopExport => "stop-export",
            Self::RetryExport { .. } => "retry-export",
            Self::UndoGroup => "undo-group",
            Self::UndoMarks(_) => "undo-marks",
            Self::RetryApply { .. } => "retry-apply",
            Self::SaveAgain => "save-again",
            Self::RetryDraw => "retry-draw",
            Self::RetryAi => "retry-ai",
            Self::RetrySharpness => "retry-sharp",
            Self::StopSharpness => "sharp-stop",
            Self::OpenPhoto(_) => "open-photo",
            Self::RestoreLook(_) => "restore-look",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Reveal(_) => tr("Hiện trong Finder", "Show in Finder"),
            Self::RestoreLook(_) => tr("Hoàn tác", "Undo"),
            Self::StopExport | Self::StopSharpness => tr("Dừng", "Stop"),
            Self::RetryExport { folder: None, .. } => tr("Chọn nơi khác", "Choose another place"),
            Self::UndoGroup | Self::UndoMarks(_) => tr("Hoàn tác", "Undo"),
            Self::SaveAgain => tr("Lưu lại", "Save again"),
            Self::OpenPhoto(_) => tr("Xem ảnh", "View photo"),
            Self::RetryExport { .. }
            | Self::RetryApply { .. }
            | Self::RetryDraw
            | Self::RetryAi
            | Self::RetrySharpness => tr("Thử lại", "Try again"),
        }
    }
}

/// Việc chạy lâu vừa kết thúc, đáng báo cho người đang ở app khác.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ended {
    Export { made: usize, failed: usize },
    Ai { done: bool },
}

/// Câu gửi qua macOS; `None` khi người dùng đang nhìn cửa sổ của app.
pub fn outside(active: bool, ended: Ended) -> Option<Say> {
    if active {
        return None;
    }
    Some(match ended {
        Ended::Export { made: 0, failed: 0 } => return None,
        Ended::Export { made, failed: 0 } => {
            let en = photos(made);
            say!("Đã xuất {made} ảnh.", "Exported {en}.")
        }
        Ended::Export { made: 0, failed } => {
            let en = photos(failed);
            say!(
                "Không xuất được {failed} ảnh. Mở app để xem lý do.",
                "Could not export {en}. Open the app to see why."
            )
        }
        Ended::Export { made, failed } => {
            let en = photos(made);
            say!("Đã xuất {made} ảnh, {failed} ảnh bị lỗi.", "Exported {en}, {failed} failed.")
        }
        Ended::Ai { done: true } => both("AI đã chỉnh xong ảnh.", "AI has finished editing the photo.").into(),
        Ended::Ai { done: false } => both(
            "AI chưa chỉnh được ảnh. Mở app để xem lý do.",
            "AI could not edit the photo. Open the app to see why.",
        )
        .into(),
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct Notice {
    /// Việc sinh ra nó: cùng việc thì thông báo mới thay thông báo cũ.
    pub key: SharedString,
    pub kind: Kind,
    pub text: Say,
    pub acts: Vec<Act>,
    /// Lệnh để người dùng chép sang Terminal.
    pub command: Option<&'static str>,
    /// Phần đã xong của việc đang chạy, 0..1.
    pub progress: Option<f32>,
    /// Đã hiện bao lâu.
    age: Duration,
}

impl Notice {
    pub fn new(key: impl Into<SharedString>, kind: Kind, text: impl Into<Say>) -> Self {
        Self {
            key: key.into(),
            kind,
            text: text.into(),
            acts: Vec::new(),
            command: None,
            progress: None,
            age: Duration::ZERO,
        }
    }

    pub fn act(mut self, act: Act) -> Self {
        self.acts.push(act);
        self
    }
}

#[derive(Default)]
pub struct Notices {
    all: Vec<Notice>,
    /// Thông báo đang có chuột ở trên.
    hovered: Option<SharedString>,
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
        self.hovered.take_if(|hovered| hovered == key);
    }

    /// Bỏ lời "Hoàn tác" dấu khi mọi ảnh của nó đã rời thư mục: bấm vào cũng không lấy lại được gì.
    pub fn forget(&mut self, gone: &HashSet<PathBuf>) {
        self.all.retain(|notice| {
            !notice
                .acts
                .iter()
                .any(|act| matches!(act, Act::UndoMarks(before) if before.iter().all(|(path, _)| gone.contains(path))))
        });
    }

    /// Bỏ một nút không còn đúng nữa.
    pub fn withdraw(&mut self, key: &str, act: &Act) {
        if let Some(notice) = self.all.iter_mut().find(|notice| notice.key == key) {
            notice.acts.retain(|each| each != act);
        }
    }

    pub fn hover(&mut self, key: SharedString, on: bool) {
        if on {
            self.hovered = Some(key);
        } else {
            self.hovered.take_if(|hovered| *hovered == key);
        }
    }

    /// Còn thông báo nào rồi sẽ tự mất không.
    pub fn is_fading(&self) -> bool {
        self.all.iter().any(|notice| notice.kind == Kind::Done)
    }

    /// Thời gian trôi thêm `by`. Có chuột ở trên thì đếm lại từ đầu.
    pub fn pass(&mut self, by: Duration) {
        for notice in &mut self.all {
            notice.age = if self.hovered.as_ref() == Some(&notice.key) { Duration::ZERO } else { notice.age + by };
        }
        let lasts = |notice: &Notice| {
            let restores = notice.acts.iter().any(|act| matches!(act, Act::RestoreLook(_) | Act::UndoMarks(_)));
            if restores { LASTS_TO_RESTORE } else { LASTS }
        };
        self.all.retain(|notice| notice.kind != Kind::Done || notice.age < lasts(notice));
    }

    #[cfg(test)]
    pub fn get(&self, key: &str) -> Option<&Notice> {
        self.all.iter().find(|notice| notice.key == key)
    }

    /// Những thông báo đang hiện, cũ trước mới sau. Việc đang chạy luôn có chỗ.
    pub fn shown(&self) -> Vec<&Notice> {
        let running = self.all.iter().filter(|notice| notice.kind == Kind::Running).count();
        let mut hidden = self.all.len().saturating_sub(SHOWN.max(running));
        let keep = |notice: &&Notice| {
            let hide = hidden > 0 && notice.kind != Kind::Running;
            hidden -= hide as usize;
            !hide
        };
        self.all.iter().filter(keep).collect()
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
        assert_eq!(notices.get("export").unwrap().text.vi, "xong");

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

    #[test]
    fn notifies_only_in_the_background() {
        let ended = [
            (Ended::Export { made: 1, failed: 0 }, "Đã xuất 1 ảnh."),
            (Ended::Export { made: 3, failed: 1 }, "Đã xuất 3 ảnh, 1 ảnh bị lỗi."),
            (Ended::Export { made: 0, failed: 2 }, "Không xuất được 2 ảnh. Mở app để xem lý do."),
            (Ended::Ai { done: true }, "AI đã chỉnh xong ảnh."),
            (Ended::Ai { done: false }, "AI chưa chỉnh được ảnh. Mở app để xem lý do."),
        ];
        for (ended, body) in ended {
            assert_eq!(outside(true, ended), None);
            // Chỉ có tên việc và số ảnh: người đứng cạnh nhìn thấy được thông báo này.
            assert_eq!(outside(false, ended).map(|say| say.vi).as_deref(), Some(body));
        }
        // Người dùng tự bấm dừng trước khi có ảnh nào thì không có gì để báo.
        assert_eq!(outside(false, Ended::Export { made: 0, failed: 0 }), None);
    }

    #[test]
    fn running_jobs_are_always_shown() {
        let mut notices = Notices::default();
        notices.push(Notice::new("export", Kind::Running, "1/9"));
        for key in ["save", "ai", "folder"] {
            notices.push(Notice::new(key, Kind::Error, "lỗi"));
        }
        assert_eq!(keys(&notices), ["export", "ai", "folder"]);
    }
}
