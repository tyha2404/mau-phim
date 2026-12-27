//! Mọi việc giao diện nhờ phần lõi làm. Có thể lâu vài giây, nên đừng gọi từ luồng của giao diện.

pub mod ai;

use std::{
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
    Error,
    develop::{self, preview},
    edits::{self, Edit, Params, Suggestion},
    export, folder,
    lang::{Lang, Say, both},
    photo::{self, Photo},
};

const PREVIEW: u32 = 1600;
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
                "Ảnh này được chỉnh bằng bản Màu Phim mới hơn. Cập nhật app để chỉnh tiếp.",
                "This photo was edited with a newer version of Màu Phim. Update the app to keep editing it.",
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

/// Ảnh đang mở, và bản thu nhỏ của nó để kéo thanh cho nhanh.
struct Open {
    path: PathBuf,
    full: Photo,
    draft: Photo,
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
    pub edit: Option<Edit>,
    /// Vì sao không đọc được bản chỉnh đã lưu; ảnh vẫn mở được.
    pub warning: Option<Failure>,
}

/// Ảnh lớn tới đâu và chính xác tới đâu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Detail {
    /// Áp màu sau khi thu nhỏ: nhanh, dùng khi đang kéo thanh.
    Draft,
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
            edit,
            warning,
        })
    }

    /// Dựng ảnh thành điểm ảnh.
    pub fn pixels(&self, path: &Path, params: &Params, detail: Detail) -> Result<RgbImage, Failure> {
        let open = self.open(path)?;
        let params = params.clone().in_range();
        let (source, size) = match detail {
            Detail::Draft => (&open.draft, PREVIEW),
            Detail::Preview => (&open.full, PREVIEW),
            Detail::Full => return Ok(develop::develop(&open.full, &params)),
            Detail::Sample(size) => (&open.draft, size.clamp(16, PREVIEW)),
        };
        Ok(preview(source, &params, size))
    }

    pub fn save_edit(&self, path: &Path, edit: &Edit) -> Result<(), Failure> {
        Ok(edits::save(path, &Edit { params: edit.params.clone().in_range(), ..edit.clone() })?)
    }

    /// Áp cùng thông số cho nhiều ảnh, giữ đề xuất AI đã lưu của từng ảnh.
    pub fn apply_edit(&self, paths: &[PathBuf], params: &Params) -> Vec<Applied> {
        let params = params.clone().in_range();
        paths.iter().map(|path| apply(path, &params)).collect()
    }

    /// Chỉ chạy khi người dùng đã đồng ý gửi ảnh. Mỗi lúc một yêu cầu.
    pub fn suggest(
        &self,
        path: &Path,
        wish: &str,
        reference: Option<&Path>,
        consent: bool,
        lang: Lang,
    ) -> Result<Suggestion, Failure> {
        if !consent {
            return Err(Failure::new("consent_needed", ""));
        }
        let turn = self.ai.begin()?;
        // Mã hoá lại từ điểm ảnh, nên thông tin chụp và vị trí không đi theo.
        let small = |photo: &Photo| develop::to_jpeg(&preview(photo, &Params::default(), ai::SENT), 85);
        let photo = small(&self.open(path)?.draft)?;
        let reference = reference.map(|path| small(&photo::open(path)?)).transpose()?;
        turn.suggest(&photo, reference.as_deref(), wish, lang)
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
        let loaded = Arc::new(Open { path: path.into(), draft: full.shrink(PREVIEW as usize), full });
        *open = Some(loaded.clone());
        Ok(loaded)
    }

    /// Xuất ở nền; trả về mã để hỏi tiến độ.
    pub fn export(&self, items: Vec<Item>, folder: PathBuf) -> u64 {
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
                    export::export(&path, &photo::open(&path)?, &params.in_range(), &folder)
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
    let edit = Edit { version: 1, params: params.clone(), ai: old.and_then(|edit| edit.ai) };
    let error = edits::save(path, &edit).err();
    done(Some(before), edit.ai, error)
}

/// Một luồng dừng đột ngột không được làm hỏng mọi lệnh sau đó.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}
