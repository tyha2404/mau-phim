//! Mỗi lúc chỉ dựng một bản; trong khi chờ chỉ nhớ yêu cầu mới nhất, nên kéo nhanh không bị dồn việc.

/// Một lượt dựng. `round` cho biết nó thuộc ảnh nào.
#[derive(Clone, Debug, PartialEq)]
pub struct Turn<P> {
    pub round: usize,
    pub job: P,
}

#[derive(Debug, PartialEq)]
pub struct Finished<P> {
    /// Kết quả còn dùng được, không phải của ảnh trước.
    pub show: bool,
    /// Lượt phải chạy ngay sau đó.
    pub next: Option<Turn<P>>,
}

pub struct RenderQueue<P> {
    round: usize,
    running: bool,
    waiting: Option<P>,
}

impl<P> Default for RenderQueue<P> {
    fn default() -> Self {
        Self { round: 0, running: false, waiting: None }
    }
}

impl<P> RenderQueue<P> {
    /// Trả về lượt phải chạy ngay; `None` nghĩa là đã nhớ, chờ lượt đang chạy xong.
    pub fn request(&mut self, job: P) -> Option<Turn<P>> {
        if self.running {
            self.waiting = Some(job);
            return None;
        }
        self.running = true;
        Some(Turn { round: self.round, job })
    }

    /// Lượt `round` đã xong, dù dựng được hay lỗi.
    pub fn finish(&mut self, round: usize) -> Finished<P> {
        if round != self.round {
            return Finished { show: false, next: None };
        }
        self.running = false;
        let next = self.waiting.take().and_then(|job| self.request(job));
        Finished { show: true, next }
    }

    #[cfg(test)]
    pub fn is_idle(&self) -> bool {
        !self.running
    }

    /// Đổi sang ảnh khác: bỏ mọi kết quả đang chờ.
    pub fn clear(&mut self) {
        self.round += 1;
        self.running = false;
        self.waiting = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_latest_render() {
        let mut queue = RenderQueue::default();
        let first = queue.request(1).unwrap();
        assert_eq!(first.job, 1);
        for n in [2, 3, 4] {
            assert_eq!(queue.request(n), None);
        }
        let Finished { show, next } = queue.finish(first.round);
        assert!(show);
        let latest = next.unwrap();
        assert_eq!(latest.job, 4);
        assert_eq!(queue.finish(latest.round), Finished { show: true, next: None });

        // Đổi sang ảnh khác: kết quả của ảnh cũ không được hiện, ảnh mới không phải chờ.
        let old = queue.request(5).unwrap();
        queue.request(6);
        queue.clear();
        let new = queue.request(7).unwrap();
        assert_eq!(new.job, 7);
        queue.request(8);
        assert_eq!(queue.finish(old.round), Finished { show: false, next: None });
        let Finished { show, next } = queue.finish(new.round);
        assert_eq!((show, next.unwrap().job), (true, 8));
    }
}
