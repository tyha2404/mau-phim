//! Mọi việc giao diện nhờ phần lõi làm. Có thể lâu vài giây, nên đừng gọi từ luồng của giao diện.

pub mod ai;
mod bin;
mod survey;

pub use bin::Binned;
pub use survey::{Seen, Survey};

use std::{
    borrow::Cow,
    collections::HashMap,
    panic::{AssertUnwindSafe, catch_unwind},
    path::{Path, PathBuf},
    sync::{Arc, Condvar, Mutex, MutexGuard},
    thread,
    time::Duration,
};

use ai::Ai;
use image::RgbImage;
use mau_phim_core::{
    Error, areas,
    auto::{self, Tone},
    crop::{self, Crop, Map},
    detail,
    develop::{self, Ready, preview},
    edits::{self, Edit, Params, Suggestion},
    export::{self, Output},
    folder,
    heal::{self, Spot},
    lang::{Lang, Say, both},
    lens::{Fix, Help},
    measure,
    photo::{self, Photo, Shot},
};

/// Cạnh dài của ảnh xem trước.
pub const PREVIEW: u32 = 1600;
const THUMBNAIL: u32 = 320;
const THUMBNAILS: usize = 3;

#[derive(Clone, Debug)]
pub struct Failure {
    pub kind: &'static str,
    pub message: Say,
}

impl Failure {
    /// `detail` là chi tiết kỹ thuật: chỉ vào log, không lên màn hình.
    fn new(kind: &'static str, detail: &str) -> Self {
        eprintln!("mau-phim: {kind}: {detail}");
        let message = match kind {
            "not_found" => both(
                "Không tìm thấy ảnh hoặc thư mục này. Chọn lại thư mục ảnh.",
                "This photo or folder could not be found. Choose the photo folder again.",
            ),
            "ai_stopped" => both("Đã dừng. Ảnh giữ nguyên như trước.", "Stopped. The photo is as it was."),
            "unreadable_photo" => both(
                "Không đọc được ảnh này, có thể file bị hỏng hoặc chép dở. Chép lại ảnh từ thẻ nhớ.",
                "This photo could not be read. The file may be damaged or only partly copied. Copy it from the memory card again.",
            ),
            "read_only" => both(
                "Không ghi được vào thư mục này. Chọn một thư mục khác, hoặc mở khoá ghi.",
                "This folder cannot be written to. Choose another folder, or unlock it.",
            ),
            "disk_full" => both(
                "Ổ đĩa đã đầy. Dọn bớt dung lượng rồi làm lại.",
                "The disk is full. Free up some space, then try again.",
            ),
            "newer_version" => both(
                "Ảnh này được chỉnh bằng bản MauPhim mới hơn. Cập nhật app để chỉnh tiếp.",
                "This photo was edited with a newer version of MauPhim. Update the app to keep editing it.",
            ),
            "consent_needed" => both(
                "Bạn cần đồng ý gửi ảnh trước khi nhờ AI chỉnh.",
                "You need to agree to send the photo before asking AI to edit it.",
            ),
            // Giao diện hiện lệnh cần chạy ngay dưới câu này.
            "ai_missing" => both(
                "Máy chưa có Claude Code. Cài bằng cách mở Terminal và dán lệnh này, rồi chạy claude để đăng nhập.",
                "Claude Code is not installed. Open Terminal and paste this command, then run claude to sign in.",
            ),
            "ai_login" => both(
                "Claude chưa đăng nhập. Mở Terminal, chạy claude và đăng nhập, rồi nhờ AI lại.",
                "Claude is not signed in. Open Terminal, run claude and sign in, then ask AI again.",
            ),
            "ai_timeout" => both(
                "Claude trả lời quá lâu. Thử lại, và kiểm tra mạng nếu vẫn vậy.",
                "Claude took too long to answer. Try again, and check your connection if it keeps happening.",
            ),
            "ai_failed" => both(
                "Claude chưa chỉnh được ảnh này. Thử lại, và kiểm tra mạng nếu vẫn lỗi.",
                "Claude could not edit this photo. Try again, and check your connection if it still fails.",
            ),
            "busy" => both(
                "AI đang chỉnh một ảnh khác. Đợi xong rồi bấm lại.",
                "AI is editing another photo. Wait for it to finish, then try again.",
            ),
            "photo_locked" => both(
                "Ảnh hoặc thư mục đang bị khoá. Mở khoá trong Finder rồi thử lại.",
                "The photo or its folder is locked. Unlock it in Finder, then try again.",
            ),
            "no_bin" => both(
                "Ổ đĩa này không có Thùng rác, và app không xoá hẳn ảnh. Hãy tự xoá trong Finder nếu bạn chắc chắn.",
                "This disk has no Trash, and the app never deletes photos for good. Delete them in Finder if you are sure.",
            ),
            _ => both(
                "Có lỗi ngoài dự kiến. Thử lại, và nếu vẫn lỗi thì mở lại app.",
                "Something unexpected went wrong. Try again, and reopen the app if it still fails.",
            ),
        };
        Self { kind, message: message.into() }
    }

    /// Một lệnh dừng đột ngột.
    pub fn crashed(detail: &str) -> Self {
        Self::new("unknown", detail)
    }
}

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        match &error {
            Error::NotFound(detail) => Self::new("not_found", detail),
            Error::Unreadable(detail) => Self::new("unreadable_photo", detail),
            Error::ReadOnly(detail) => Self::new("read_only", detail),
            Error::DiskFull(detail) => Self::new("disk_full", detail),
            Error::NewerVersion => Self::new("newer_version", ""),
            Error::Other(detail) => Self::new("unknown", detail),
        }
    }
}

/// Bản thu nhỏ đã xoá vết, sửa ống kính và cắt.
struct Small {
    crop: Crop,
    lens: Option<Fix>,
    spots: Vec<Spot>,
    photo: Arc<Photo>,
}

/// Ảnh đang mở, và bản thu nhỏ của nó để kéo thanh cho nhanh.
struct Open {
    path: PathBuf,
    full: Photo,
    draft: Photo,
    /// Phần đã cắt và khử nhiễu của khung đang dùng, để kéo thanh màu không phải làm lại.
    exact: Mutex<Option<Stage>>,
    /// Bản thu nhỏ của phần đã cắt.
    small: Mutex<Option<Small>>,
    clean: Mutex<Option<Stage>>,
}

/// Ảnh sau khi cắt và khử nhiễu, và thông số đã dùng.
struct Stage {
    crop: Crop,
    lens: Option<Fix>,
    noise: f32,
    spots: Vec<Spot>,
    photo: Arc<Photo>,
}

impl Stage {
    fn find(stage: &Option<Stage>, params: &Params, lens: Option<Fix>) -> Option<Arc<Photo>> {
        let found = stage.as_ref().filter(|stage| {
            stage.crop == params.crop
                && stage.lens == lens
                && stage.noise == params.noise
                && stage.spots == params.spots
        });
        found.map(|stage| stage.photo.clone())
    }

    fn new(params: &Params, lens: Option<Fix>, photo: Arc<Photo>) -> Option<Self> {
        Some(Self { crop: params.crop, lens, noise: params.noise, spots: params.spots.clone(), photo })
    }
}

impl Open {
    fn long(&self) -> usize {
        self.full.width.max(self.full.height)
    }

    fn whole(&self) -> (usize, usize) {
        (self.full.width, self.full.height)
    }

    /// Như ảnh sẽ xuất.
    fn render_exact(&self, params: &Params) -> RgbImage {
        let lens = develop::lens_of(&self.full, params);
        if params.crop.is_none() && lens.is_none() && params.noise == 0.0 && params.spots.is_empty() {
            *lock(&self.exact) = None;
            return develop::develop(&self.full, params);
        }
        let photo = {
            let mut stage = lock(&self.exact);
            Stage::find(&stage, params, lens).unwrap_or_else(|| {
                // Bỏ bản cũ trước khi làm bản mới, để không giữ cả hai trong bộ nhớ.
                *stage = None;
                let photo = Arc::new(develop::prepare(&self.full, params, 1.0).photo.into_owned());
                *stage = Stage::new(params, lens, photo.clone());
                photo
            })
        };
        develop::render(
            &Ready { photo: Cow::Borrowed(&photo), long: self.long(), whole: self.whole(), scale: 1.0, lens },
            params,
        )
    }

    /// Ảnh thu nhỏ của phần đã xoá vết và cắt, và cỡ của nó so với ảnh thật.
    fn cut_small(&self, params: &Params) -> (Arc<Photo>, f32) {
        let (crop, spots, lens) = (&params.crop, &params.spots, develop::lens_of(&self.full, params));
        let mut small = lock(&self.small);
        let photo =
            match small.as_ref().filter(|small| small.crop == *crop && small.lens == lens && small.spots == *spots) {
                Some(small) => small.photo.clone(),
                None => {
                    let photo = Arc::new(match (crop.is_none(), &lens) {
                        (true, None) => heal::healed(&self.draft, spots).into_owned(),
                        (true, lens) => crop::cut_through(&heal::healed(&self.draft, spots), crop, lens.as_ref()),
                        (false, lens) => crop::cut_through(&heal::healed(&self.full, spots), crop, lens.as_ref())
                            .shrink(PREVIEW as usize),
                    });
                    *small = Some(Small { crop: *crop, lens, spots: spots.clone(), photo: photo.clone() });
                    photo
                }
            };
        let scale = photo.width as f32 / crop.size(self.full.width, self.full.height).0 as f32;
        (photo, scale)
    }

    /// Nhanh, để kéo thanh: áp màu trên bản đã thu nhỏ.
    fn render_draft(&self, params: &Params) -> RgbImage {
        let lens = develop::lens_of(&self.full, params);
        let small =
            (!params.crop.is_none() || lens.is_some() || !params.spots.is_empty()).then(|| self.cut_small(params));
        let (cut, scale) = match &small {
            Some((photo, scale)) => (&**photo, *scale),
            None => (&self.draft, self.draft.width as f32 / self.full.width as f32),
        };
        let long = (self.long() as f32 * scale).round() as usize;
        let ready = |photo| Ready { photo: Cow::Borrowed(photo), long, whole: self.whole(), scale, lens };
        if params.noise == 0.0 {
            return develop::render(&ready(cut), params);
        }
        let photo = {
            let mut stage = lock(&self.clean);
            Stage::find(&stage, params, lens).unwrap_or_else(|| {
                let photo = Arc::new(detail::clean(cut, params.noise, scale));
                *stage = Stage::new(params, lens, photo.clone());
                photo
            })
        };
        develop::render(&ready(&photo), params)
    }

    /// Cả ảnh sau khi xoay và nghiêng, chưa cắt: cho lúc đang chọn khung.
    fn render_frame(&self, params: &Params) -> RgbImage {
        let crop = Crop { x: 0.0, y: 0.0, width: 1.0, height: 1.0, ..params.crop };
        develop::develop(&self.draft, &Params { crop, noise: 0.0, vignette: 0.0, ..params.clone() })
    }
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub path: PathBuf,
    pub name: String,
    pub edited: bool,
}

/// Một ảnh vừa mở.
#[derive(Clone, Debug)]
pub struct Opened {
    pub width: usize,
    pub height: usize,
    pub camera: Option<String>,
    pub lens: Option<String>,
    pub taken: Option<String>,
    pub shot: Shot,
    /// Cách sửa ống kính của ảnh, để bấm và vẽ trên ảnh đã nắn vẫn trúng chỗ.
    pub lens_fix: Option<Fix>,
    pub lens_help: Help,
    /// Ảnh RAW này có học được màu của máy không. JPEG thì luôn không.
    pub colours: bool,
    pub edit: Option<Edit>,
    /// Vì sao không đọc được bản chỉnh đã lưu; ảnh vẫn mở được.
    pub warning: Option<Failure>,
}

/// Bản xem nhanh của một ảnh, chỉ để ngắm.
#[derive(Clone, Debug)]
pub struct Glance {
    pub image: RgbImage,
    pub shot: Shot,
    /// Cỡ của ảnh thật sau khi cắt, để đặt bản này đúng chỗ của ảnh thật.
    pub width: usize,
    pub height: usize,
}

/// Ảnh lớn tới đâu và chính xác tới đâu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Detail {
    /// Áp màu sau khi thu nhỏ: nhanh, dùng khi đang kéo thanh.
    Draft,
    /// Cả ảnh, chưa cắt, để chọn khung.
    Frame,
    /// Như ảnh xuất, thu nhỏ vừa màn hình.
    Preview,
    /// Đủ mọi điểm ảnh, đúng như sẽ xuất.
    Full,
    /// Ảnh mẫu nhỏ của một màu phim, cạnh dài tính bằng điểm ảnh.
    Sample(u32),
}

/// Kết quả áp thông số cho một ảnh. `before` để hoàn tác.
#[derive(Clone, Debug)]
pub struct Applied {
    pub path: PathBuf,
    pub before: Option<Params>,
    /// Đề xuất AI đã lưu cùng ảnh.
    pub ai: Option<Suggestion>,
    pub error: Option<Failure>,
}

#[derive(Clone, Debug)]
pub struct Failed {
    pub path: PathBuf,
    pub error: Failure,
}

#[derive(Clone, Debug, Default)]
pub struct Job {
    pub done: usize,
    pub total: usize,
    pub finished: bool,
    /// Người dùng đã bấm dừng.
    pub stopped: bool,
    pub files: Vec<PathBuf>,
    pub errors: Vec<Failed>,
}

#[derive(Clone, Default)]
pub struct Service {
    open: Arc<Mutex<Option<Arc<Open>>>>,
    jobs: Arc<Mutex<HashMap<u64, Job>>>,
    ai: Arc<Ai>,
    bin: bin::Bin,
    /// Nơi nhớ những gì đã xem; `None` thì không nhớ.
    shelf: Option<PathBuf>,
    /// Số ảnh thu nhỏ đang đọc, để cả dải ảnh không cùng chiếm bộ nhớ.
    thumbnails: Arc<(Mutex<usize>, Condvar)>,
}

#[derive(Clone, Debug)]
pub struct Item {
    pub path: PathBuf,
    /// Không có thì dùng bản chỉnh đã lưu của ảnh.
    pub params: Option<Params>,
}

impl Service {
    /// Dùng một chương trình `claude` khác và thời gian chờ khác: cho test và dev-server.
    pub fn with_claude(claude: PathBuf, patience: Duration) -> Self {
        Self { ai: Arc::new(Ai::new(claude, patience)), ..Self::default() }
    }

    /// Dùng một thư mục thay cho Thùng rác của máy: cho test.
    pub fn with_bin(mut self, folder: PathBuf) -> Self {
        self.bin = bin::Bin::Folder(folder);
        self
    }

    /// Nhớ phần đã xem trong `folder`, thuộc dữ liệu của app.
    pub fn with_seen(mut self, folder: PathBuf) -> Self {
        self.shelf = Some(folder);
        self
    }

    /// Chuyển từng ảnh vào Thùng rác, không bao giờ xoá hẳn. Một ảnh lỗi không chặn các ảnh khác.
    pub fn bin(&self, paths: &[PathBuf]) -> Vec<Binned> {
        paths.iter().map(|path| self.bin.take(path)).collect()
    }

    /// Ảnh CR2 và JPEG trong thư mục, xếp theo tên.
    pub fn list_folder(&self, folder: &Path) -> Result<Vec<Entry>, Failure> {
        let entry = |path: PathBuf| Entry {
            name: path.file_name().unwrap_or_default().to_string_lossy().into_owned(),
            edited: edits::file_for(&path).is_file(),
            path,
        };
        Ok(folder::list(folder)?.into_iter().map(entry).collect())
    }

    /// Ảnh thu nhỏ có sẵn trong file, dạng JPEG.
    pub fn thumbnail(&self, path: &Path) -> Result<Vec<u8>, Failure> {
        let (reading, free) = &*self.thumbnails;
        let mut count = free.wait_while(lock(reading), |count| *count >= THUMBNAILS).unwrap_or_else(|e| e.into_inner());
        *count += 1;
        drop(count);
        // Thư viện đọc ảnh có thể dừng đột ngột, và khi đó vẫn phải nhường chỗ.
        let made = catch_unwind(AssertUnwindSafe(|| folder::thumbnail(path, THUMBNAIL)));
        *lock(reading) -= 1;
        free.notify_one();
        Ok(made.map_err(|_| Failure::crashed("a thumbnail panicked"))??)
    }

    pub fn open_photo(&self, path: &Path) -> Result<Opened, Failure> {
        let open = self.open(path)?;
        let info = photo::info(path);
        let (edit, warning) = match edits::load(path) {
            Ok(edit) => (edit, None),
            Err(error) => (None, Some(error.into())),
        };
        Ok(Opened {
            width: open.full.width,
            height: open.full.height,
            camera: info.camera,
            lens: info.lens,
            taken: info.taken,
            shot: info.shot,
            lens_fix: open.full.lens,
            colours: open.full.colours.is_some(),
            lens_help: photo::lens_help(path, open.full.width, open.full.height),
            edit,
            warning,
        })
    }

    /// Dựng ảnh thành điểm ảnh.
    pub fn pixels(&self, path: &Path, params: &Params, detail: Detail) -> Result<RgbImage, Failure> {
        let open = self.open(path)?;
        let params = params.clone().in_range();
        let (source, size) = match detail {
            Detail::Draft => (open.render_draft(&params), PREVIEW),
            Detail::Frame => (open.render_frame(&params), PREVIEW),
            Detail::Preview => (open.render_exact(&params), PREVIEW),
            Detail::Full => return Ok(open.render_exact(&params)),
            Detail::Sample(size) => (open.render_draft(&params), size.clamp(16, PREVIEW)),
        };
        Ok(develop::shrink(&source, size))
    }

    /// Màu của ảnh gốc ở `at`, theo cạnh dài của ảnh chưa cắt.
    pub fn colour_at(&self, path: &Path, at: areas::At, params: &Params) -> Result<[f32; 3], Failure> {
        let open = self.open(path)?;
        // Vùng so màu trên ảnh đã sửa ống kính, nên màu mẫu ở góc cũng phải sáng lên theo.
        let map = Map::new(&Crop::default(), open.full.width, open.full.height);
        let light = develop::lens_of(&open.full, params).map_or(1.0, |fix| fix.light(map.centred(at)));
        Ok(areas::colour_at(&open.draft, at).map(|v| v * light.sqrt()))
    }

    /// Chỗ để lấp một vết mới, đứng sau `skip` chỗ hợp hơn.
    pub fn find_patch(
        &self,
        path: &Path,
        centre: [f32; 2],
        radius: f32,
        others: &[Spot],
        skip: usize,
    ) -> Result<Option<[f32; 2]>, Failure> {
        Ok(heal::find(&self.open(path)?.draft, centre, radius, others, skip))
    }

    /// Số cho các thanh sáng và màu, tính từ phần ảnh nằm trong khung cắt.
    pub fn auto_tone(&self, path: &Path, params: &Params) -> Result<Tone, Failure> {
        let open = self.open(path)?;
        let lens = develop::lens_of(&open.draft, params);
        let cut = crop::cut_through(&open.draft, &params.crop.in_range(), lens.as_ref());
        Ok(auto::tone(&Photo { colours: develop::colours_of(&open.draft, params), ..cut }))
    }

    /// Góc làm thẳng ảnh, khi ảnh đã xoay và lật như trong `params`.
    pub fn auto_level(&self, path: &Path, params: &Params) -> Result<Option<f32>, Failure> {
        let crop = Crop { turns: params.crop.turns, flip: params.crop.flip, ..Crop::default() };
        let open = self.open(path)?;
        let lens = develop::lens_of(&open.draft, params);
        Ok(auto::level(&crop::cut_through(&open.draft, &crop, lens.as_ref())))
    }

    /// Xem nhanh một ảnh khác với bản chỉnh của nó, không đụng tới ảnh đang mở.
    /// Ảnh RAW dùng bản JPEG có sẵn trong file, nên màu có thể lệch nhẹ so với bản xem chính.
    pub fn glance(&self, path: &Path, params: Option<Params>) -> Result<Glance, Failure> {
        let known = params.or_else(|| edits::load(path).ok().flatten().map(|edit| edit.params));
        let params = known.unwrap_or_default().in_range();
        // Cắt sâu thì cần đọc bản lớn hơn, để phần còn lại vẫn đủ nét.
        let part = params.crop.width.max(params.crop.height).clamp(0.25, 1.0);
        let made = catch_unwind(AssertUnwindSafe(|| {
            let (photo, whole) = photo::open_small(path, (PREVIEW as f32 / part) as u32)?;
            let image = develop::render(&develop::prepare(&photo, &params, 0.3), &params);
            Ok::<_, Error>((develop::shrink(&image, PREVIEW), whole))
        }));
        let (image, whole) = made.map_err(|_| Failure::crashed("a glance panicked"))??;
        let (width, height) = params.crop.size(whole.0, whole.1);
        Ok(Glance { image, shot: photo::info(path).shot, width, height })
    }

    pub fn save_edit(&self, path: &Path, edit: &Edit) -> Result<(), Failure> {
        Ok(edits::save(path, &Edit { params: edit.params.clone().in_range(), ..edit.clone() })?)
    }

    /// Áp cùng thông số cho nhiều ảnh, giữ đề xuất AI đã lưu của từng ảnh.
    pub fn apply_edit(&self, paths: &[PathBuf], params: &Params) -> Vec<Applied> {
        let params = params.clone().in_range();
        paths.iter().map(|path| apply(path, &params)).collect()
    }

    /// Chỉ chạy khi người dùng đã đồng ý gửi ảnh. Mỗi lúc một yêu cầu. AI thấy ảnh đã cắt, sửa ống kính
    /// và có nền màu như trong `params`, rồi thấy đúng ảnh sẽ xuất từ thông số nó đặt.
    #[allow(clippy::too_many_arguments)]
    pub fn suggest(
        &self,
        path: &Path,
        params: &Params,
        wish: &str,
        reference: Option<&Path>,
        consent: bool,
        lang: Lang,
        options: &ai::Options,
    ) -> Result<Suggestion, Failure> {
        if !consent {
            return Err(Failure::new("consent_needed", ""));
        }
        let turn = self.ai.begin()?;
        // Mã hoá lại từ điểm ảnh, nên thông tin chụp và vị trí không đi theo.
        let sent = |image: RgbImage| -> Result<ai::Picture, Failure> {
            let facts = measure::measure(&image).describe();
            Ok(ai::Picture { jpeg: develop::to_jpeg(&image, 85)?, facts })
        };
        let base = Params { soft: params.soft, ..Params::default() };
        let small = |photo: &Photo| sent(preview(photo, &base, ai::SENT));
        let shown = |params: &Params| sent(develop::shrink(&self.pixels(path, params, Detail::Preview)?, ai::SENT));
        let original = small(
            &self.open(path)?.cut_small(&Params { crop: params.crop, lens: params.lens, ..Params::default() }).0,
        )?;
        let current = options.refine.then(|| shown(params).map(|picture| (params.clone(), picture))).transpose()?;
        let reference = reference.map(|path| small(&photo::open(path)?)).transpose()?.map(|picture| picture.jpeg);
        let shots = ai::Shots { original, current, reference };
        turn.suggest(shots, wish, lang, options, |ai| shown(&params.with_suggested(ai)))
    }

    pub fn export_status(&self, job: u64) -> Result<Job, Failure> {
        lock(&self.jobs).get(&job).cloned().ok_or_else(|| Failure::new("unknown", "no such job"))
    }

    pub fn export_cancel(&self, job: u64) -> Result<(), Failure> {
        let mut jobs = lock(&self.jobs);
        let job = jobs.get_mut(&job).ok_or_else(|| Failure::new("unknown", "no such job"))?;
        job.stopped = !job.finished;
        Ok(())
    }

    fn open(&self, path: &Path) -> Result<Arc<Open>, Failure> {
        // Giữ khoá trong lúc đọc, để hai lệnh cho cùng một ảnh không đọc hai lần.
        let mut open = lock(&self.open);
        if let Some(open) = open.as_ref().filter(|o| o.path == path) {
            return Ok(open.clone());
        }
        let full = photo::open(path)?;
        let loaded = Arc::new(Open {
            path: path.into(),
            draft: full.shrink(PREVIEW as usize),
            full,
            exact: Mutex::default(),
            small: Mutex::default(),
            clean: Mutex::default(),
        });
        *open = Some(loaded.clone());
        Ok(loaded)
    }

    /// Xuất ở nền; trả về mã để hỏi tiến độ.
    pub fn export(&self, items: Vec<Item>, output: Output, folder: PathBuf) -> u64 {
        let id = {
            let mut jobs = lock(&self.jobs);
            let id = jobs.len() as u64 + 1;
            jobs.insert(id, Job { total: items.len(), ..Job::default() });
            id
        };
        let jobs = self.jobs.clone();
        thread::spawn(move || {
            for Item { path, params } in items {
                // Dừng giữa hai ảnh: ảnh đang ghi được ghi xong, nên không có file dở.
                if lock(&jobs)[&id].stopped {
                    break;
                }
                let one = || -> mau_phim_core::Result<PathBuf> {
                    let params = match params {
                        Some(params) => params,
                        None => edits::load(&path)?.map(|edit| edit.params).unwrap_or_default(),
                    };
                    export::export(&path, &photo::open(&path)?, &params.in_range(), output, &folder)
                };
                // Một file lạ làm thư viện đọc ảnh dừng đột ngột cũng chỉ là lỗi của ảnh đó.
                let result = catch_unwind(AssertUnwindSafe(one))
                    .unwrap_or_else(|_| Err(Error::Unreadable("the decoder panicked".into())));
                let mut jobs = lock(&jobs);
                let job = jobs.get_mut(&id).expect("việc vừa tạo");
                match result {
                    Ok(file) => job.files.push(file),
                    Err(error) => job.errors.push(Failed { path, error: error.into() }),
                }
                job.done += 1;
            }
            lock(&jobs).get_mut(&id).expect("việc vừa tạo").finished = true;
        });
        id
    }
}

/// Áp thông số cho một ảnh, giữ đề xuất AI đã lưu. Trả về bản trước đó để hoàn tác được.
fn apply(path: &Path, params: &Params) -> Applied {
    let done =
        |before, ai, error: Option<Error>| Applied { path: path.into(), before, ai, error: error.map(Failure::from) };
    let old = match edits::load(path) {
        Ok(old) => old,
        Err(error) => return done(None, None, Some(error)),
    };
    let before = old.as_ref().map(|edit| edit.params.clone()).unwrap_or_default();
    let edit = Edit { version: 1, params: before.with_look(params), ai: old.and_then(|edit| edit.ai) };
    let error = edits::save(path, &edit).err();
    done(Some(before), edit.ai, error)
}

/// Một luồng dừng đột ngột không được làm hỏng mọi lệnh sau đó.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}
