//! Đỉnh bộ nhớ khi cả dải ảnh cùng đọc ảnh thu nhỏ. Ở file riêng vì bộ đếm tính cho cả chương trình.

use std::{
    alloc::{GlobalAlloc, Layout, System},
    path::Path,
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
    thread,
};

use mau_phim_service::Service;

static NOW: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

struct Counting;

// An toàn: chỉ đếm rồi chuyển nguyên cho bộ cấp phát của hệ thống.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        PEAK.fetch_max(NOW.fetch_add(layout.size(), Relaxed) + layout.size(), Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        NOW.fetch_sub(layout.size(), Relaxed);
        unsafe { System.dealloc(at, layout) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

#[test]
fn thumbnails_stay_small_in_memory() {
    let samples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples");
    let service = Service::default();
    thread::scope(|scope| {
        for n in 0..12 {
            let (service, path) = (service.clone(), samples.join(if n % 4 == 0 { "m3.CR2" } else { "m3.jpg" }));
            scope.spawn(move || {
                let jpeg = service.thumbnail(&path).expect("chạy scripts/fetch-sample.sh");
                let image = image::load_from_memory(&jpeg).unwrap();
                assert_eq!(image.width().max(image.height()), 320);
            });
        }
    });
    let peak = PEAK.load(Relaxed) / 1_000_000;
    assert!(peak < 500, "đỉnh {peak} MB");
}
