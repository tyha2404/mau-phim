//! Xem cả thư mục để tìm ảnh giống nhau và ảnh mờ.

use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    path::PathBuf,
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread,
};

use mau_phim_core::best::{self, Look};

use crate::{Service, lock};

/// Mỗi ảnh lớn chiếm khoảng 70 MB khi đọc, và giao diện vẫn phải mượt.
const READERS: usize = 4;

/// Một lần xem đang chạy: đã tới đâu, và có phải dừng không.
#[derive(Debug, Default)]
pub struct Survey {
    done: AtomicUsize,
    stopped: AtomicBool,
}

impl Survey {
    pub fn done(&self) -> usize {
        self.done.load(Ordering::Relaxed)
    }

    pub fn stop(&self) {
        self.stopped.store(true, Ordering::Relaxed);
    }

    fn is_stopped(&self) -> bool {
        self.stopped.load(Ordering::Relaxed)
    }
}

/// Những gì thấy được ở từng ảnh, theo thứ tự đã hỏi. `None` khi file không đọc được.
pub type Seen = Vec<(PathBuf, Option<Look>)>;

impl Service {
    /// Chỉ đọc file. `None` khi bị dừng giữa chừng.
    pub fn survey(&self, paths: Vec<PathBuf>, survey: &Survey) -> Option<Seen> {
        let (next, looks) = (AtomicUsize::new(0), Mutex::new(vec![None; paths.len()]));
        let read = || {
            while !survey.is_stopped() {
                let at = next.fetch_add(1, Ordering::Relaxed);
                let Some(path) = paths.get(at) else { break };
                // Một file lạ làm thư viện đọc ảnh dừng đột ngột cũng chỉ là lỗi của ảnh đó.
                let seen = catch_unwind(AssertUnwindSafe(|| best::look(path)));
                lock(&looks)[at] = seen.ok().and_then(Result::ok);
                survey.done.fetch_add(1, Ordering::Relaxed);
            }
        };
        thread::scope(|scope| (0..READERS).for_each(|_| drop(scope.spawn(read))));
        let looks = looks.into_inner().unwrap_or_else(|poisoned| poisoned.into_inner());
        (!survey.is_stopped()).then(|| paths.into_iter().zip(looks).collect())
    }
}
