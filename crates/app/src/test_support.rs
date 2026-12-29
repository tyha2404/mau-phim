//! Mở app trong cửa sổ test, với thư mục, cài đặt và `claude` giả của riêng từng test.

use std::{
    fs,
    os::unix::fs::PermissionsExt as _,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use gpui_kit::{
    AnyWindowHandle, AppContext as _, Bounds, ElementId, Entity, MouseButton, Pixels, ScrollDelta, Size,
    TestAppContext, Window, WindowBounds, WindowOptions, px, size,
    test::{ElementSnapshot, TestEventExt as _, TestWindowExt as _},
};
use mau_phim_service::Service;

use crate::{settings::Settings, workspace::Workspace};

const FAKE_CLAUDE: &str = include_str!("../tests/fake-claude.py");

pub struct Bench {
    pub window: AnyWindowHandle,
    pub view: Entity<Workspace>,
    dir: tempfile::TempDir,
}

/// Thư mục tạm có `photos/` để đặt ảnh trước khi mở app.
pub struct Setup {
    dir: tempfile::TempDir,
    size: Size<Pixels>,
    claude: bool,
}

impl Setup {
    pub fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("photos")).unwrap();
        Self { dir, size: size(px(1440.), px(900.)), claude: true }
    }

    pub fn photos(&self) -> PathBuf {
        self.dir.path().join("photos")
    }

    pub fn window(mut self, width: f32, height: f32) -> Self {
        self.size = size(px(width), px(height));
        self
    }

    /// Như máy chưa cài Claude Code.
    pub fn without_claude(mut self) -> Self {
        self.claude = false;
        self
    }

    /// Ảnh đủ lớn để xuất mất một lúc.
    pub fn large_photo(self, name: &str, seed: u8) -> Self {
        write_sized(&self.dir.path().join("photos").join(name), seed, 3000, 2000);
        self
    }

    /// Một ảnh nhỏ có đủ sáng tối và nhiều màu. `seed` khác nhau thì ảnh khác nhau.
    pub fn photo(self, name: &str, seed: u8) -> Self {
        write_photo(&self.dir.path().join("photos").join(name), seed);
        self
    }

    /// Như `photo`, với tốc độ (phần của giây), khẩu độ, ISO và tiêu cự ghi trong ảnh.
    pub fn shot(self, name: &str, slice: u32, aperture: u32, iso: u16, focal: u32) -> Self {
        let this = self.photo(name, 1);
        let path = this.photos().join(name);
        let jpeg = fs::read(&path).unwrap();
        // TIFF nhỏ nhất: một IFD chỉ tới IFD của EXIF, rồi các phân số ở cuối.
        let mut tiff = b"II*\0\x08\0\0\0\x01\0".to_vec();
        let entry = |tag: u16, kind: u16, value: u32| {
            let count = 1u32.to_le_bytes();
            [&tag.to_le_bytes()[..], &kind.to_le_bytes(), &count, &value.to_le_bytes()].concat()
        };
        tiff.extend(entry(0x8769, 4, 26));
        tiff.extend([0; 4]);
        tiff.extend(4u16.to_le_bytes());
        tiff.extend(entry(0x829a, 5, 80));
        tiff.extend(entry(0x829d, 5, 88));
        tiff.extend(entry(0x8827, 3, iso.into()));
        tiff.extend(entry(0x920a, 5, 96));
        tiff.extend([0; 4]);
        for number in [1, slice, aperture, 1, focal, 1] {
            tiff.extend(number.to_le_bytes());
        }
        let size = (tiff.len() as u16 + 8).to_be_bytes();
        fs::write(path, [&jpeg[..2], b"\xff\xe1", &size, b"Exif\0\0", &tiff, &jpeg[2..]].concat()).unwrap();
        this
    }

    /// Ảnh RAW thật của Canon EOS M3.
    pub fn raw(self, name: &str) -> Self {
        let sample = concat!(env!("CARGO_MANIFEST_DIR"), "/../../samples/m3.CR2");
        fs::copy(sample, self.photos().join(name)).expect("chạy scripts/fetch-sample.sh");
        self
    }

    pub fn file(self, name: &str, content: &str) -> Self {
        fs::write(self.dir.path().join("photos").join(name), content).unwrap();
        self
    }

    /// Dùng chung các kiểu chỉnh với một app đã mở trước, như trên cùng một máy.
    pub fn sharing(self, other: &Bench) -> Self {
        let name = "looks";
        let to = self.dir.path().join(name);
        fs::create_dir_all(&to).unwrap();
        for file in fs::read_dir(other.dir.path().join(name)).unwrap().flatten() {
            fs::copy(file.path(), to.join(file.file_name())).unwrap();
        }
        self
    }

    pub fn open(self, cx: &mut TestAppContext) -> Bench {
        let folder = self.dir.path().join("photos");
        self.open_with(cx, Settings { folder: Some(folder), ..Settings::default() })
    }

    pub fn open_with(self, cx: &mut TestAppContext, settings: Settings) -> Bench {
        let root = self.dir.path().to_owned();
        let settings_file = root.join("settings.json");
        settings.save(&settings_file).unwrap();
        let claude = root.join("claude");
        if self.claude {
            fs::write(&claude, FAKE_CLAUDE).unwrap();
            fs::set_permissions(&claude, fs::Permissions::from_mode(0o755)).unwrap();
        }
        cx.executor().allow_parking();
        cx.update(|cx| {
            crate::start(cx);
            cx.set_reduce_motion(true);
        });
        let service = Service::with_claude(claude, Duration::from_secs(10)).with_bin(root.join("bin"));
        fs::create_dir(root.join("bin")).unwrap();
        let bounds = Bounds { origin: Default::default(), size: self.size };
        let (window, view) = cx.update(|cx| {
            let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
            gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| Workspace::new(service, Some(settings_file), window, cx))
            })
            .unwrap()
        });
        let bench = Bench { window, view, dir: self.dir };
        bench.frame(cx);
        bench
    }
}

pub fn write_photo(path: &Path, seed: u8) {
    write_sized(path, seed, 300, 200);
}

fn write_sized(path: &Path, seed: u8, width: u32, height: u32) {
    image::RgbImage::from_fn(width, height, |x, y| {
        image::Rgb([
            (x * 255 / width) as u8,
            (y * 255 / height) as u8,
            seed.wrapping_mul(40).wrapping_add((x / 3) as u8),
        ])
    })
    .save(path)
    .unwrap();
}

impl Bench {
    pub fn photos(&self) -> PathBuf {
        self.dir.path().join("photos")
    }

    /// Thùng rác giả của test này.
    pub fn bin(&self) -> PathBuf {
        self.dir.path().join("bin")
    }

    pub fn settings_file(&self) -> PathBuf {
        self.dir.path().join("settings.json")
    }

    /// Thư mục trống mới cạnh thư mục ảnh.
    pub fn folder(&self, name: &str) -> PathBuf {
        let path = self.dir.path().join(name);
        fs::create_dir_all(&path).unwrap();
        path
    }

    pub fn act<R>(&self, cx: &mut TestAppContext, f: impl FnOnce(&mut Window, &mut gpui_kit::App) -> R) -> R {
        let result = cx.update_window(self.window, |_, window, cx| f(window, cx)).unwrap();
        self.frame(cx);
        result
    }

    pub fn frame(&self, cx: &mut TestAppContext) {
        cx.run_until_parked();
        cx.update_window(self.window, |_, window, cx| window.render_frame(cx)).unwrap();
        cx.run_until_parked();
    }

    /// Như `act`, nhưng việc nền đứng yên: để xem và bấm giữa hai bước của một việc.
    pub fn act_midway<R>(&self, cx: &mut TestAppContext, f: impl FnOnce(&mut Window, &mut gpui_kit::App) -> R) -> R {
        let result = cx.update_window(self.window, |_, window, cx| f(window, cx)).unwrap();
        cx.update_window(self.window, |_, window, cx| window.render_frame(cx)).unwrap();
        result
    }

    /// Chạy từng việc nền một, dừng ngay khi `done` đúng.
    pub fn step_until(&self, cx: &mut TestAppContext, what: &str, done: impl Fn(&Workspace) -> bool) {
        while !cx.read_entity(&self.view, |view, _| done(view)) {
            assert!(cx.executor().tick(), "hết việc mà chưa thấy: {what}");
        }
        self.act_midway(cx, |_, _| ());
    }

    pub fn pass(&self, cx: &mut TestAppContext, millis: u64) {
        cx.executor().advance_clock(Duration::from_millis(millis));
        self.frame(cx);
    }

    /// Đọc và dựng ảnh chạy ở luồng khác, nên phải đợi thật.
    pub fn wait(&self, cx: &mut TestAppContext, what: &str, done: impl Fn(&Workspace) -> bool) {
        let start = Instant::now();
        loop {
            self.pass(cx, 50);
            if cx.read_entity(&self.view, |view, _| done(view)) {
                return self.frame(cx);
            }
            assert!(start.elapsed() < Duration::from_secs(20), "đợi quá lâu: {what}");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    pub fn click(&self, cx: &mut TestAppContext, id: impl Into<ElementId>) {
        let id = id.into();
        self.act(cx, |window, cx| window.click(id, cx));
    }

    /// Nhấn chuột xuống giữa phần tử và giữ.
    pub fn hold(&self, cx: &mut TestAppContext, id: impl Into<ElementId>) {
        let id = id.into();
        self.act(cx, |window, cx| {
            let at = window.find(id).bounds().center();
            window.pointer_down(at, MouseButton::Left, cx);
        });
    }

    pub fn release(&self, cx: &mut TestAppContext, id: impl Into<ElementId>) {
        let id = id.into();
        self.act(cx, |window, cx| {
            let at = window.find(id).bounds().center();
            window.pointer_up(at, MouseButton::Left, cx);
        });
    }

    /// Kéo một thanh qua các vị trí, tính theo 0..1 của rãnh.
    pub fn drag(&self, cx: &mut TestAppContext, id: &'static str, places: &[f32]) {
        let bounds = self.find(cx, id).unwrap().bounds();
        let at = |part: f32| {
            let x = bounds.left() + px(9.) + (bounds.size.width - px(18.)) * part;
            gpui_kit::point(x, bounds.center().y)
        };
        self.act(cx, |window, cx| window.pointer_down(at(places[0]), MouseButton::Left, cx));
        for part in places {
            self.act(cx, |window, cx| window.pointer_move(at(*part), Some(MouseButton::Left), cx));
        }
        self.act(cx, |window, cx| window.pointer_up(at(places[places.len() - 1]), MouseButton::Left, cx));
    }

    /// Lăn chuột; số âm là cuộn xuống.
    pub fn scroll(&self, cx: &mut TestAppContext, id: &'static str, by: f32) {
        self.act(cx, |window, cx| window.scroll(id, ScrollDelta::Pixels(gpui_kit::point(px(0.), px(by))), cx));
    }

    pub fn press(&self, cx: &mut TestAppContext, key: &str) {
        self.act(cx, |window, cx| window.press(key, cx));
    }

    pub fn find(&self, cx: &mut TestAppContext, id: impl Into<ElementId>) -> Option<ElementSnapshot> {
        let id = id.into();
        cx.update_window(self.window, |_, window, _| window.try_find(id)).unwrap()
    }
}
