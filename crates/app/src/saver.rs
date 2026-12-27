//! Tự lưu: gom các thay đổi liên tiếp, và ghi lần lượt để bản mới không bị bản cũ đè.
//! Module này chỉ quyết định ghi gì tiếp theo; `workspace` ghi và đếm giờ.

use std::{
    collections::VecDeque,
    path::{Path, PathBuf},
};

use mau_phim_core::edits::Edit;

#[derive(Default)]
pub struct Saver {
    /// Chờ tới lần `flush` sau: vừa đổi, hoặc lần trước ghi lỗi.
    waiting: Vec<(PathBuf, Edit)>,
    /// Đã tới lượt, ghi lần lượt.
    due: VecDeque<(PathBuf, Edit)>,
    writing: bool,
}

impl Saver {
    pub fn queue(&mut self, path: &Path, edit: Edit) {
        match self.waiting.iter_mut().find(|(each, _)| each == path) {
            Some((_, old)) => *old = edit,
            None => self.waiting.push((path.into(), edit)),
        }
    }

    /// Cho mọi thứ đang chờ tới lượt ghi.
    pub fn flush(&mut self) {
        for (path, edit) in self.waiting.drain(..) {
            match self.due.iter_mut().find(|(each, _)| *each == path) {
                Some((_, old)) => *old = edit,
                None => self.due.push_back((path, edit)),
            }
        }
    }

    /// Bản cần ghi ngay; `None` khi đang ghi dở hoặc hết việc.
    pub fn next(&mut self) -> Option<(PathBuf, Edit)> {
        if self.writing {
            return None;
        }
        let next = self.due.pop_front();
        self.writing = next.is_some();
        next
    }

    /// Báo kết quả của bản vừa ghi. Ghi lỗi thì giữ lại để lần sau ghi tiếp, trừ khi đã có bản mới hơn.
    pub fn done(&mut self, path: PathBuf, edit: Edit, saved: bool) {
        self.writing = false;
        let newer = self.waiting.iter().chain(&self.due).any(|(each, _)| *each == path);
        if !saved && !newer {
            self.waiting.push((path, edit));
        }
    }

    /// Bỏ bản đang chờ của một ảnh vừa được ghi bằng cách khác.
    pub fn forget(&mut self, path: &Path) {
        self.waiting.retain(|(each, _)| each != path);
        self.due.retain(|(each, _)| each != path);
    }

    /// Đang ghi dở, hoặc còn bản tới lượt ghi.
    pub fn is_busy(&self) -> bool {
        self.writing || !self.due.is_empty()
    }

    /// Không còn gì chưa ghi.
    pub fn is_empty(&self) -> bool {
        self.waiting.is_empty() && self.due.is_empty() && !self.writing
    }
}

#[cfg(test)]
mod tests {
    use mau_phim_core::edits::Params;

    use super::*;

    fn edit(exposure: f32) -> Edit {
        Edit { version: 1, params: Params { exposure, ..Params::default() }, ai: None }
    }

    fn seen(next: &Option<(PathBuf, Edit)>) -> Option<(&str, f32)> {
        next.as_ref().map(|(path, edit)| (path.to_str().unwrap(), edit.params.exposure))
    }

    #[test]
    fn saves_in_order() {
        let (a, b) = (Path::new("a"), Path::new("b"));
        let mut saver = Saver::default();
        saver.queue(a, edit(1.0));
        saver.queue(a, edit(2.0));
        assert!(saver.next().is_none(), "chưa tới lúc ghi");
        saver.flush();
        let first = saver.next();
        assert_eq!(seen(&first), Some(("a", 2.0)));

        // Lần ghi trước chưa xong thì bản mới phải đợi, để không bị bản cũ đè.
        saver.queue(a, edit(3.0));
        saver.queue(b, edit(4.0));
        saver.flush();
        assert!(saver.next().is_none());
        let (path, old) = first.unwrap();
        // Bản cũ ghi lỗi cũng không được thay bản mới hơn.
        saver.done(path, old, false);
        let second = saver.next();
        assert_eq!(seen(&second), Some(("a", 3.0)));
        let (path, edit_a) = second.unwrap();
        saver.done(path, edit_a, true);
        let third = saver.next();
        assert_eq!(seen(&third), Some(("b", 4.0)));

        // Ghi lỗi: giữ lại, nhưng chỉ thử tiếp ở lần `flush` sau.
        let (path, edit_b) = third.unwrap();
        saver.done(path, edit_b, false);
        assert!(saver.next().is_none() && !saver.is_empty());
        saver.flush();
        let again = saver.next();
        assert_eq!(seen(&again), Some(("b", 4.0)));
        let (path, edit_b) = again.unwrap();
        saver.done(path, edit_b, true);
        assert!(saver.is_empty() && saver.next().is_none());
    }

    #[test]
    fn keeps_a_failed_save_when_another_photo_waits() {
        let (a, b) = (Path::new("a"), Path::new("b"));
        let mut saver = Saver::default();
        saver.queue(a, edit(1.0));
        saver.flush();
        let (path, failed) = saver.next().unwrap();
        saver.queue(b, edit(2.0));
        saver.done(path, failed, false);
        saver.flush();
        let mut left = Vec::new();
        while let Some((path, edit)) = saver.next() {
            left.push(path.clone());
            saver.done(path, edit, true);
        }
        left.sort();
        assert_eq!(left, [a, b]);
    }
}
