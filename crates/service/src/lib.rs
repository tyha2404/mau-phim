//! Các lệnh mà giao diện gọi, dùng chung cho app Tauri và dev-server. Xem contracts/commands.md.

pub mod ai;

use std::{
    collections::HashMap,
    panic::{AssertUnwindSafe, catch_unwind},
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard},
    thread,
    time::Duration,
};

use ai::Ai;
use mau_phim_core::{
    Error,
    develop::{self, preview},
    edits::{self, Edit, Params},
    export, film, folder,
    photo::{self, Photo},
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

const PREVIEW: u32 = 1600;
const THUMBNAIL: u32 = 320;

#[derive(Clone, Debug, Serialize)]
pub struct Failure {
    pub kind: &'static str,
    pub message: String,
}

impl Failure {
    /// `detail` là chi tiết kỹ thuật: chỉ vào log, không lên màn hình.
    fn new(kind: &'static str, detail: &str) -> Self {
        eprintln!("mau-phim: {kind}: {detail}");
        let message = match kind {
            "not_found" => "Không tìm thấy ảnh hoặc thư mục này. Chọn lại thư mục ảnh.",
            "unreadable_photo" => "Không đọc được ảnh này, có thể file bị hỏng hoặc chép dở. Chép lại ảnh từ thẻ nhớ.",
            "read_only" => "Không ghi được vào thư mục này. Chọn một thư mục khác, hoặc mở khoá ghi.",
            "disk_full" => "Ổ đĩa đã đầy. Dọn bớt dung lượng rồi làm lại.",
            "newer_version" => "Ảnh này được chỉnh bằng bản Màu Phim mới hơn. Cập nhật app để chỉnh tiếp.",
            "consent_needed" => "Bạn cần đồng ý gửi ảnh trước khi nhờ AI chỉnh.",
            // Giao diện hiện lệnh cần chạy ngay dưới câu này.
            "ai_missing" => {
                "Máy chưa có Claude Code. Cài bằng cách mở Terminal và dán lệnh này, rồi chạy claude để đăng nhập."
            }
            "ai_login" => "Claude chưa đăng nhập. Mở Terminal, chạy claude và đăng nhập, rồi nhờ AI lại.",
            "ai_timeout" => "Claude trả lời quá lâu. Thử lại, và kiểm tra mạng nếu vẫn vậy.",
            "ai_failed" => "Claude chưa chỉnh được ảnh này. Thử lại, và kiểm tra mạng nếu vẫn lỗi.",
            "busy" => "AI đang chỉnh một ảnh khác. Đợi xong rồi bấm lại.",
            _ => "Có lỗi ngoài dự kiến. Thử lại, và nếu vẫn lỗi thì mở lại app.",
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

#[derive(Debug)]
pub enum Reply {
    Json(Value),
    Jpeg(Vec<u8>),
}

/// Ảnh đang mở, và bản thu nhỏ của nó để kéo thanh cho nhanh.
struct Open {
    path: PathBuf,
    full: Photo,
    draft: Photo,
}

#[derive(Clone, Default, Serialize)]
struct Job {
    done: usize,
    total: usize,
    finished: bool,
    /// Người dùng đã bấm dừng.
    stopped: bool,
    files: Vec<PathBuf>,
    errors: Vec<Value>,
}

#[derive(Clone, Default)]
pub struct Service {
    open: Arc<Mutex<Option<Arc<Open>>>>,
    jobs: Arc<Mutex<HashMap<u64, Job>>>,
    ai: Arc<Ai>,
}

#[derive(Deserialize)]
struct Item {
    path: PathBuf,
    /// Không có thì dùng bản chỉnh đã lưu của ảnh.
    params: Option<Params>,
}

impl Service {
    /// Dùng một chương trình `claude` khác và thời gian chờ khác: cho test và dev-server.
    pub fn with_claude(claude: PathBuf, patience: Duration) -> Self {
        Self { ai: Arc::new(Ai::new(claude, patience)), ..Self::default() }
    }

    /// Chạy một lệnh. Có thể lâu vài giây, nên đừng gọi từ luồng của giao diện.
    pub fn call(&self, command: &str, args: Value) -> Result<Reply, Failure> {
        #[derive(Deserialize)]
        struct Folder {
            folder: PathBuf,
        }
        #[derive(Deserialize)]
        struct OnePath {
            path: PathBuf,
        }
        #[derive(Deserialize)]
        struct Render {
            path: PathBuf,
            params: Params,
            #[serde(default)]
            draft: bool,
            size: Option<u32>,
        }
        #[derive(Deserialize)]
        struct Save {
            path: PathBuf,
            edit: Edit,
        }
        #[derive(Deserialize)]
        struct Apply {
            paths: Vec<PathBuf>,
            params: Params,
        }
        #[derive(Deserialize)]
        struct Suggest {
            path: PathBuf,
            #[serde(default)]
            wish: String,
            reference: Option<PathBuf>,
            #[serde(default)]
            consent: bool,
        }
        #[derive(Deserialize)]
        struct Export {
            items: Vec<Item>,
            folder: PathBuf,
        }
        #[derive(Deserialize)]
        struct OneJob {
            job: u64,
        }

        match command {
            "films" => {
                let films = film::FILMS.iter();
                let films = films.map(|f| json!({"id": f.id, "name": f.name, "description": f.description}));
                Ok(Reply::Json(films.collect()))
            }
            "list_folder" => {
                let photos = folder::list(&read::<Folder>(args)?.folder)?;
                let entry = |p: &PathBuf| json!({"path": p, "name": p.file_name().unwrap_or_default().to_string_lossy(), "edited": edits::file_for(p).is_file()});
                Ok(Reply::Json(photos.iter().map(entry).collect()))
            }
            "thumbnail" => Ok(Reply::Jpeg(folder::thumbnail(&read::<OnePath>(args)?.path, THUMBNAIL)?)),
            "open_photo" => {
                let path = read::<OnePath>(args)?.path;
                let open = self.open(&path)?;
                let info = photo::info(&path);
                let (edit, warning) = match edits::load(&path) {
                    Ok(edit) => (edit, None),
                    Err(error) => (None, Some(Failure::from(error))),
                };
                Ok(Reply::Json(json!({
                    "width": open.full.width,
                    "height": open.full.height,
                    "camera": info.camera,
                    "lens": info.lens,
                    "taken": info.taken,
                    "edit": edit,
                    "warning": warning,
                })))
            }
            "render" => {
                let Render { path, params, draft, size } = read(args)?;
                let open = self.open(&path)?;
                let source = if draft { &open.draft } else { &open.full };
                Ok(Reply::Jpeg(develop::to_jpeg(
                    &preview(source, &params.in_range(), size.unwrap_or(PREVIEW).clamp(16, PREVIEW)),
                    90,
                )?))
            }
            "save_edit" => {
                let Save { path, edit } = read(args)?;
                edits::save(&path, &Edit { params: edit.params.in_range(), ..edit })?;
                Ok(Reply::Json(Value::Null))
            }
            "apply_edit" => {
                let Apply { paths, params } = read(args)?;
                let params = params.in_range();
                Ok(Reply::Json(paths.iter().map(|path| apply(path, &params)).collect()))
            }
            "suggest" => {
                let Suggest { path, wish, reference, consent } = read(args)?;
                if !consent {
                    return Err(Failure::new("consent_needed", ""));
                }
                let turn = self.ai.begin()?;
                // Mã hoá lại từ điểm ảnh, nên thông tin chụp và vị trí không đi theo.
                let small = |photo: &Photo| develop::to_jpeg(&preview(photo, &Params::default(), ai::SENT), 85);
                let photo = small(&self.open(&path)?.draft)?;
                let reference = reference.map(|path| small(&photo::open(&path)?)).transpose()?;
                Ok(Reply::Json(json!(turn.suggest(&photo, reference.as_deref(), &wish)?)))
            }
            "export" => {
                let Export { items, folder } = read(args)?;
                Ok(Reply::Json(json!(self.export(items, folder))))
            }
            "export_status" => {
                let job = read::<OneJob>(args)?.job;
                let jobs = lock(&self.jobs);
                let job = jobs.get(&job).ok_or_else(|| Failure::new("unknown", "no such job"))?;
                Ok(Reply::Json(json!(job)))
            }
            "export_cancel" => {
                let job = read::<OneJob>(args)?.job;
                let mut jobs = lock(&self.jobs);
                let job = jobs.get_mut(&job).ok_or_else(|| Failure::new("unknown", "no such job"))?;
                job.stopped = !job.finished;
                Ok(Reply::Json(Value::Null))
            }
            _ => Err(Failure::new("unknown", &format!("no command {command}"))),
        }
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

    fn export(&self, items: Vec<Item>, folder: PathBuf) -> u64 {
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
                    Err(error) => job.errors.push(json!({"path": path, "error": Failure::from(error)})),
                }
                job.done += 1;
            }
            lock(&jobs).get_mut(&id).expect("việc vừa tạo").finished = true;
        });
        id
    }
}

/// Áp thông số cho một ảnh, giữ đề xuất AI đã lưu. Trả về bản trước đó để hoàn tác được.
fn apply(path: &Path, params: &Params) -> Value {
    let old = match edits::load(path) {
        Ok(old) => old,
        Err(error) => return json!({"path": path, "error": Failure::from(error)}),
    };
    let before = old.as_ref().map(|edit| edit.params.clone()).unwrap_or_default();
    let edit = Edit { version: 1, params: params.clone(), ai: old.and_then(|edit| edit.ai) };
    match edits::save(path, &edit) {
        Ok(()) => json!({"path": path, "before": before}),
        Err(error) => json!({"path": path, "before": before, "error": Failure::from(error)}),
    }
}

fn read<T: DeserializeOwned>(args: Value) -> Result<T, Failure> {
    serde_json::from_value(args).map_err(|e| Failure::new("unknown", &e.to_string()))
}

/// Một luồng dừng đột ngột không được làm hỏng mọi lệnh sau đó.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}
