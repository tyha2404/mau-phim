//! Các bước chỉnh của một ảnh.

const LIMIT: usize = 200;

#[derive(Clone, Debug, PartialEq)]
pub struct History<T> {
    past: Vec<T>,
    now: T,
    future: Vec<T>,
}

impl<T: Clone> History<T> {
    pub fn new(now: T) -> Self {
        Self { past: Vec::new(), now, future: Vec::new() }
    }

    pub fn now(&self) -> &T {
        &self.now
    }

    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    #[cfg(test)]
    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }

    /// `same_move`: vẫn trong một lần kéo thanh, nên không tạo thêm bước.
    pub fn change(&mut self, next: T, same_move: bool) {
        let before = std::mem::replace(&mut self.now, next);
        if !same_move {
            self.past.push(before);
            if self.past.len() > LIMIT {
                self.past.remove(0);
            }
        }
        self.future.clear();
    }

    /// Trả về `false` khi không còn bước nào.
    pub fn undo(&mut self) -> bool {
        let Some(before) = self.past.pop() else { return false };
        self.future.push(std::mem::replace(&mut self.now, before));
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(next) = self.future.pop() else { return false };
        self.past.push(std::mem::replace(&mut self.now, next));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn undoes_a_reset() {
        let mut h = History::new(0);
        h.change(1, false);
        // Một lần kéo thanh sinh ra nhiều giá trị nhưng chỉ là một bước.
        h.change(2, false);
        h.change(3, true);
        h.change(4, true);
        h.change(0, false);
        assert_eq!(*h.now(), 0);
        assert!(h.undo());
        assert_eq!(*h.now(), 4);
        assert!(h.undo());
        assert_eq!(*h.now(), 1);
        assert!(h.redo());
        assert_eq!(*h.now(), 4);
        h.undo();
        h.change(9, false);
        assert!(!h.can_redo() && !h.redo());
        assert_eq!(*h.now(), 9);
        while h.undo() {}
        assert_eq!((*h.now(), h.can_undo()), (0, false));

        for n in 0..LIMIT as i32 + 50 {
            h.change(n, false);
        }
        let mut steps = 0;
        while h.undo() {
            steps += 1;
        }
        assert_eq!(steps, LIMIT);
    }
}
