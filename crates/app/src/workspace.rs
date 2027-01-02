//! View gốc: giữ thư mục, ảnh đang mở và các bản chỉnh; các file khác chỉ vẽ.

use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, HashMap, HashSet},
    panic::{AssertUnwindSafe, catch_unwind},
    path::{Path, PathBuf},
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

use gpui_kit::component::TitleBar;
use gpui_kit::{
    App, AsyncApp, Bounds, Context, FocusHandle, Focusable, FontWeight, IntoElement, MouseButton, PathPromptOptions,
    Pixels, Render, RenderImage, ScrollHandle, Task, UniformListScrollHandle, Window, base::TestSupportExt as _, div,
    prelude::*, px,
};
use mau_phim_core::{
    crop::Crop,
    edits::{Edit, Params, Suggestion},
    film,
    lang::{self, Lang, Say, both, photos, tr},
    marks::{self, Mark, Marks},
    photo, say,
};
use mau_phim_service::{Detail, Entry, Failure, Opened, Service};

use crate::{
    ai_panel::AiPanel,
    areas_view::AreaGrip,
    best_view::Best,
    bin_view::Doomed,
    commands::*,
    controls::{Look, button},
    crop_view::Cropping,
    curve_view::CurveState,
    export::Exporting,
    films,
    heal_view::Heal,
    history::History,
    light::Light,
    looks_panel::Looks,
    marks_bar::Show,
    notices::{Act, Kind, Notice, Notices},
    params::{Slider, is_edited},
    photo_view::to_render,
    render_queue::{Finished, RenderQueue, Turn},
    saver::Saver,
    settings::{Language, Settings},
    shot,
    sliders::Fold,
    strip::{Thumb, columns},
    theme::*,
    tools::Tool,
    versus::Versus,
    zoom::Zoom,
};

/// Từ bề rộng này dải ảnh có hai cột và lề rộng hơn.
const WIDE: f32 = 1280.;
/// Cạnh dài của ảnh mẫu trong khay màu.
const SAMPLE: u32 = 240;
/// Dừng tay chừng này thì thay bản nháp bằng bản chính xác.
const SETTLE: Duration = Duration::from_millis(180);
/// Ngừng chỉnh chừng này thì ghi bản chỉnh.
const AUTOSAVE: Duration = Duration::from_millis(300);

/// Một phím bấm đổi chừng này nấc của thanh, để thấy được khác biệt.
const KEY_LIGHT: f32 = 2.;
const KEY_WARMTH: f32 = 5.;

/// Các ảnh vừa nhận cùng một kiểu chỉnh.
pub struct Batch {
    pub paths: Vec<PathBuf>,
}

/// Bản xem nhanh, và cỡ của ảnh thật.
pub struct Glimpse {
    pub image: Arc<RenderImage>,
    pub width: usize,
    pub height: usize,
}

#[derive(Clone)]
struct Draw {
    params: Params,
    detail: Detail,
}

pub struct Workspace {
    pub(crate) service: Service,
    pub(crate) settings: Settings,
    settings_file: Option<PathBuf>,
    focus: FocusHandle,

    /// Tăng mỗi lần đọc lại thư mục; kết quả của lượt cũ bị bỏ.
    pub(crate) folder_round: usize,
    /// `None` là chưa đọc xong, khác với thư mục trống.
    pub(crate) all_photos: Option<Vec<Entry>>,
    /// Các ảnh qua được bộ lọc: dải ảnh, mũi tên và việc chọn đều theo đây.
    pub(crate) photos: Option<Vec<Entry>>,
    pub(crate) show: Show,
    pub(crate) marks: Marks,
    /// Dấu đang được ghi, và bản mới hơn đang đợi, cùng thư mục của chúng.
    pub(crate) marks_writing: Option<(PathBuf, Marks)>,
    pub(crate) marks_waiting: Option<(PathBuf, Marks)>,
    /// Đang so ảnh đang mở với một ảnh khác.
    pub(crate) versus: Option<Versus>,
    pub(crate) folder_error: Option<Say>,
    pub(crate) thumbs: HashMap<PathBuf, Thumb>,
    pub(crate) strip: UniformListScrollHandle,
    columns: usize,

    pub(crate) current: Option<PathBuf>,
    pub(crate) photo_round: usize,
    /// Bằng `photo_round`, để việc nền biết ảnh của nó đã bị lướt qua.
    live_round: Arc<AtomicUsize>,
    pub(crate) info: Option<Opened>,
    pub(crate) photo_error: Option<Say>,
    pub(crate) edits: HashMap<PathBuf, History<Params>>,
    pub(crate) edited: Option<Arc<RenderImage>>,
    /// Bản xem nhanh của ảnh RAW đang mở, chỉ tới khi có `edited`.
    pub(crate) glimpse: Option<Glimpse>,
    original: Option<Arc<RenderImage>>,
    /// Khung cắt và nền màu của ảnh gốc đang giữ, và của ảnh đang hiện.
    original_base: Base,
    shown_base: Base,
    /// Đang ở chế độ cắt.
    pub(crate) cropping: Option<Cropping>,
    pub(crate) comparing: bool,
    pub(crate) samples: HashMap<&'static str, Arc<RenderImage>>,
    sampling_films: HashSet<&'static str>,
    pub(crate) maker: film::Maker,
    queue: RenderQueue<Draw>,
    settle: Option<Task<()>>,
    pub(crate) zoom: Zoom,

    pub(crate) looks: Looks,
    pub(crate) best: Best,
    /// Mục đang mở của bảng; đang cắt thì xem `tool()`.
    pub(crate) tool: Tool,
    pub(crate) panel_scroll: ScrollHandle,
    /// Khay phim, và màu nó đã cuộn tới.
    pub(crate) films: ScrollHandle,
    pub(crate) film_at: Cell<usize>,
    /// Đang mở các lựa chọn xuất ảnh.
    pub(crate) output_open: bool,
    pub(crate) unfolded: Vec<Fold>,
    /// Màu đang chọn trong nhóm "Từng màu".
    pub(crate) mixing: u8,
    pub(crate) curve: CurveState,
    /// Vùng đang chọn trong nhóm "Từng vùng", và lần kéo đang dở.
    pub(crate) area: usize,
    pub(crate) heal: Heal,
    /// Đang tự chỉnh hoặc tự làm thẳng.
    pub(crate) fixing: bool,
    pub(crate) area_grip: Option<AreaGrip>,
    /// Đang chờ bấm vào ảnh để chọn màu cho vùng.
    pub(crate) sampling: bool,
    /// Tô dấu chỗ mất chi tiết lên ảnh.
    pub(crate) marking: bool,
    pub(crate) light: Option<Light>,
    /// Thanh đang được kéo bằng chuột.
    pub(crate) dragging: Option<Slider>,
    /// Thanh vừa đổi trong cùng một lần kéo, nên chưa phải bước mới.
    pub(crate) moving: Option<Slider>,
    /// Chỗ của từng rãnh trên màn hình.
    pub(crate) spots: Rc<RefCell<HashMap<Slider, Bounds<Pixels>>>>,

    /// Đề xuất AI đã áp cho từng ảnh.
    pub(crate) asked: HashMap<PathBuf, Suggestion>,
    pub(crate) ai: AiPanel,
    pub(crate) saver: Saver,
    autosave: Option<Task<()>>,
    /// Ảnh chưa lưu được, và vì sao.
    pub(crate) unsaved: BTreeMap<PathBuf, Say>,
    /// Ảnh có bản chỉnh của app mới hơn: không được ghi đè.
    locked: HashSet<PathBuf>,
    closing: bool,
    /// Đã báo ảnh chưa lưu được; lần đóng sau thì đóng luôn.
    warned: bool,

    window: Option<gpui_kit::AnyWindowHandle>,
    pub(crate) exporting: Option<Exporting>,
    /// Các ảnh được chọn; `None` khi không ở chế độ chọn nhiều.
    pub(crate) picked: Option<HashSet<PathBuf>>,
    pub(crate) last_picked: Option<PathBuf>,
    pub(crate) applying: bool,
    /// Kiểu chỉnh vừa chép, và ảnh của nó.
    pub(crate) copied: Option<Params>,
    /// Lần áp kiểu cho nhiều ảnh vừa rồi, để một lần hoàn tác trả lại tất cả.
    pub(crate) group: Option<Batch>,
    /// Như trên, sau khi đã hoàn tác.
    pub(crate) undone: Option<Batch>,
    /// Hộp chọn thư mục hoặc file đang mở.
    prompting: bool,
    /// Đang đếm giờ cho thông báo tự mất.
    pub(crate) fading: Option<Task<()>>,
    /// Cửa sổ đang ở phía trước.
    pub(crate) active: bool,
    /// Bảng phím tắt đang mở.
    pub(crate) listing: bool,
    pub(crate) list_focus: FocusHandle,
    /// Đang hỏi có dọn ảnh đã loại không, và đang dọn.
    pub(crate) asking_bin: Option<Doomed>,
    pub(crate) bin_focus: FocusHandle,
    pub(crate) binning: bool,
    pub(crate) notices: Notices,
}

/// Chạy việc nặng ở nền. Thư viện đọc ảnh dừng đột ngột thì cũng chỉ là một lỗi.
pub fn work<T: Send + 'static>(
    cx: &AsyncApp,
    run: impl FnOnce() -> Result<T, Failure> + Send + 'static,
) -> Task<Result<T, Failure>> {
    cx.background_spawn(async move {
        catch_unwind(AssertUnwindSafe(run)).unwrap_or_else(|_| Err(Failure::crashed("a background job panicked")))
    })
}

/// Như `work`, nhưng ở luồng riêng: cho việc phải chờ lâu như gọi Claude.
pub async fn work_apart<T: Send + 'static>(
    run: impl FnOnce() -> Result<T, Failure> + Send + 'static,
) -> Result<T, Failure> {
    let (send, receive) = futures_channel::oneshot::channel();
    std::thread::spawn(move || send.send(run()));
    receive.await.unwrap_or_else(|_| Err(Failure::crashed("a waiting job panicked")))
}

/// Bỏ ảnh khỏi bộ nhớ đồ hoạ khi cửa sổ vẽ xong; GPUI không tự bỏ.
pub fn drop_later(image: Arc<RenderImage>, cx: &mut App) {
    cx.defer(move |cx| cx.drop_image(image, None));
}

pub fn file_name(path: &Path) -> String {
    path.file_name().unwrap_or(path.as_os_str()).to_string_lossy().into_owned()
}

pub fn stem(path: &Path) -> String {
    path.file_stem().unwrap_or_default().to_string_lossy().into_owned()
}

fn use_language(language: Language, maker: film::Maker, cx: &App) {
    lang::use_lang(match language {
        Language::System => lang::system(),
        Language::Vi => Lang::Vi,
        Language::En => Lang::En,
    });
    cx.set_menus(menus_for(language, maker));
}

fn why_not_saved(error: &Failure) -> Say {
    if error.kind == "read_only" {
        return both(
            "Chưa lưu được bản chỉnh vì thư mục ảnh đang bị khoá ghi. Bạn vẫn chỉnh tiếp và xuất ra chỗ khác được.",
            "Your edit is not saved because the photo folder is locked. You can keep editing and export elsewhere.",
        )
        .into();
    }
    let Say { vi, en } = &error.message;
    say!("Chưa lưu được bản chỉnh. {vi}", "Your edit is not saved. {en}")
}

/// Như `short`, nhưng giữ đuôi file.
pub fn short_file(path: &Path) -> String {
    let kind = path.extension().map(|kind| format!(".{}", kind.to_string_lossy()));
    short(path) + &kind.unwrap_or_default()
}

/// Tên ảnh cho một câu thông báo: tên quá dài thì giữ đầu và cuối.
pub fn short(path: &Path) -> String {
    let name: Vec<char> = stem(path).chars().collect();
    if name.len() <= 28 {
        return name.into_iter().collect();
    }
    let (start, end) = (&name[..16], &name[name.len() - 8..]);
    start.iter().chain(&['…']).chain(end).collect()
}

/// Những gì ảnh gốc phải có giống ảnh đang hiện thì mới so được: khung cắt và nền dịu.
type Base = (Crop, bool);

fn base_of(params: &Params) -> Base {
    (params.crop, params.soft)
}

impl Workspace {
    pub fn new(service: Service, settings_file: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let settings = settings_file.as_deref().map(Settings::load).unwrap_or_default();
        let shelf = settings_file.as_deref().and_then(Path::parent).map(|folder| folder.join("looks"));
        let looks = Looks::new(shelf, window, cx);
        let service = match settings_file.as_deref().and_then(Path::parent) {
            Some(data) => service.with_seen(data.join("seen")),
            None => service,
        };
        let maker = film::Maker::default();
        use_language(settings.language, maker, cx);
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        // Nút đang được chọn biến mất thì phím vẫn phải có chỗ nhận.
        cx.on_focus_lost(window, |this, window, cx| window.focus(&this.focus, cx)).detach();
        cx.observe_window_activation(window, |this, window, cx| {
            this.active = window.is_window_active();
            this.compare(false, cx);
        })
        .detach();
        let view = cx.weak_entity();
        window.on_window_should_close(cx, move |window, cx| {
            view.update(cx, |this, cx| this.may_close(window, cx)).unwrap_or(true)
        });
        // Thoát từ Dock không hỏi cửa sổ, nên ghi nốt ngay tại chỗ.
        cx.on_app_quit(|this, cx| {
            this.finish_crop(cx);
            this.flush_marks();
            this.saver.flush();
            while let Some((path, edit)) = this.saver.next() {
                let saved = this.service.save_edit(&path, &edit).is_ok();
                this.saver.done(path, edit, saved);
            }
            async {}
        })
        .detach();
        let mut this = Self {
            service,
            settings,
            settings_file,
            focus,
            folder_round: 0,
            all_photos: None,
            photos: None,
            best: Best::default(),
            show: Show::All,
            marks: Marks::new(),
            marks_writing: None,
            marks_waiting: None,
            versus: None,
            folder_error: None,
            thumbs: HashMap::new(),
            strip: UniformListScrollHandle::new(),
            columns: 2,
            current: None,
            photo_round: 0,
            live_round: Arc::default(),
            info: None,
            photo_error: None,
            edits: HashMap::new(),
            edited: None,
            glimpse: None,
            original: None,
            original_base: Base::default(),
            shown_base: Base::default(),
            cropping: None,
            comparing: false,
            samples: HashMap::new(),
            sampling_films: HashSet::new(),
            maker,
            queue: RenderQueue::default(),
            settle: None,
            zoom: Zoom::default(),
            looks,
            tool: Tool::default(),
            panel_scroll: ScrollHandle::new(),
            films: ScrollHandle::new(),
            film_at: Cell::new(0),
            output_open: false,
            unfolded: Vec::new(),
            mixing: 0,
            curve: CurveState::default(),
            area: 0,
            heal: Heal::default(),
            fixing: false,
            area_grip: None,
            sampling: false,
            marking: false,
            light: None,
            dragging: None,
            moving: None,
            spots: Rc::default(),
            asked: HashMap::new(),
            saver: Saver::default(),
            autosave: None,
            unsaved: BTreeMap::new(),
            locked: Default::default(),
            closing: false,
            warned: false,
            window: Some(window.window_handle()),
            exporting: None,
            picked: None,
            last_picked: None,
            applying: false,
            copied: None,
            group: None,
            undone: None,
            prompting: false,
            fading: None,
            active: window.is_window_active(),
            listing: false,
            list_focus: cx.focus_handle(),
            asking_bin: None,
            bin_focus: cx.focus_handle(),
            binning: false,
            ai: AiPanel::new(window, cx),
            notices: Notices::default(),
        };
        this.load_folder(cx);
        this
    }

    pub fn say(&mut self, key: &'static str, kind: Kind, text: impl Into<Say>, cx: &mut Context<Self>) {
        self.tell(Notice::new(key, kind, text), cx);
    }

    pub fn set_language(&mut self, language: Language, window: &mut Window, cx: &mut Context<Self>) {
        self.settings.language = language;
        self.save_settings(cx);
        use_language(language, self.maker, cx);
        self.ai.translate(window, cx);
        cx.notify();
    }

    // Thư mục

    pub fn choose_folder(&mut self, cx: &mut Context<Self>) {
        self.ask_path(tr("Chọn thư mục ảnh", "Choose photo folder"), true, cx, |this, folder, cx| {
            this.settings.folder = Some(folder);
            this.save_settings(cx);
            this.load_folder(cx);
        });
    }

    /// Hỏi một thư mục, hoặc một file khi `folder` là `false`.
    pub fn ask_path(
        &mut self,
        title: &'static str,
        folder: bool,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, PathBuf, &mut Context<Self>) + 'static,
    ) {
        // Giữ phím thì hộp chọn cũng chỉ mở một lần.
        if std::mem::replace(&mut self.prompting, true) {
            return;
        }
        let options =
            PathPromptOptions { files: !folder, directories: folder, multiple: false, prompt: Some(title.into()) };
        let answer = cx.prompt_for_paths(options);
        cx.spawn(async move |this, cx| {
            let answer = answer.await;
            this.update(cx, |this, cx| {
                this.prompting = false;
                match answer {
                    Ok(Ok(Some(paths))) => {
                        if let Some(folder) = paths.into_iter().next() {
                            then(this, folder, cx);
                        }
                    }
                    Ok(Err(error)) => {
                        eprintln!("mau-phim: folder dialog: {error}");
                        this.say(
                            "folder",
                            Kind::Error,
                            both("Không mở được hộp chọn. Thử lại.", "The chooser could not be opened. Try again."),
                            cx,
                        );
                    }
                    // Người dùng bấm Huỷ.
                    _ => {}
                }
            })
            .ok();
        })
        .detach();
    }

    pub fn save_settings(&self, cx: &mut Context<Self>) {
        let Some(file) = self.settings_file.clone() else { return };
        let settings = self.settings.clone();
        cx.background_spawn(async move {
            // Chỉ là không nhớ được cho lần mở sau, nên không làm phiền người dùng.
            if let Err(error) = settings.save(&file) {
                eprintln!("mau-phim: settings: {error}");
            }
        })
        .detach();
    }

    pub fn load_folder(&mut self, cx: &mut Context<Self>) {
        self.folder_round += 1;
        self.forget_best();
        self.close_photo(cx);
        self.notices.dismiss("group-marks");
        self.all_photos = None;
        self.photos = None;
        self.show = Show::All;
        self.picked = None;
        self.last_picked = None;
        self.folder_error = None;
        for (_, thumb) in self.thumbs.drain() {
            if let Thumb::Ready(image) = thumb {
                drop_later(image, cx);
            }
        }
        cx.notify();
        let Some(folder) = self.settings.folder.clone() else { return };
        let (service, round) = (self.service.clone(), self.folder_round);
        cx.spawn(async move |this, cx| {
            let home = folder.clone();
            let found = work(cx, move || {
                let photos = service.list_folder(&folder)?;
                let paths: Vec<_> = photos.iter().map(|photo| photo.path.clone()).collect();
                Ok((photos, marks::load(&folder), service.recall(&paths), service.opinions(&paths)))
            })
            .await;
            this.update(cx, |this, cx| {
                if this.folder_round != round {
                    return;
                }
                match found {
                    Ok((photos, marks, seen, opinions)) => {
                        let first = photos.first().map(|photo| photo.path.clone());
                        this.all_photos = Some(photos);
                        this.take_marks(&home, marks, cx);
                        this.remember(seen, opinions);
                        if let Some(first) = first {
                            this.open_photo(first, cx);
                        }
                    }
                    Err(error) => this.folder_error = Some(error.message),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    // Ảnh đang mở

    pub fn position(&self) -> Option<usize> {
        let current = self.current.as_ref()?;
        self.photos.as_ref()?.iter().position(|photo| photo.path == *current)
    }

    fn step(&mut self, by: isize, cx: &mut Context<Self>) {
        if self.versus.is_some() {
            return self.step_beside(by, cx);
        }
        if let Some(path) = self.current.as_ref().and_then(|current| self.along(current, by)) {
            self.open_photo(path, cx);
        }
    }

    pub fn retry_photo(&mut self, cx: &mut Context<Self>) {
        if let Some(path) = self.current.clone() {
            self.forget_thumb(&path, cx);
            self.close_photo(cx);
            self.open_photo(path, cx);
        }
    }

    pub(crate) fn close_photo(&mut self, cx: &mut Context<Self>) {
        // Khung đang chọn dở thì được nhận, không mất.
        self.finish_crop(cx);
        self.end_versus(cx);
        self.photo_round += 1;
        self.live_round.store(self.photo_round, Ordering::Relaxed);
        self.drop_glimpse(cx);
        self.queue.clear();
        self.current = None;
        self.info = None;
        self.photo_error = None;
        self.comparing = false;
        self.settle = None;
        self.dragging = None;
        self.moving = None;
        self.curve.forget();
        self.area = 0;
        self.area_grip = None;
        self.sampling = false;
        self.stop_glide();
        self.leave_zoom(cx);
        self.save_now(cx);
        self.drop_samples(cx);
        for image in self.edited.take().into_iter().chain(self.original.take()) {
            drop_later(image, cx);
        }
    }

    fn drop_samples(&mut self, cx: &mut Context<Self>) {
        self.sampling_films.clear();
        std::mem::take(&mut self.samples).into_values().for_each(|image| drop_later(image, cx));
    }

    fn drop_glimpse(&mut self, cx: &mut Context<Self>) {
        if let Some(glimpse) = self.glimpse.take() {
            drop_later(glimpse.image, cx);
        }
    }

    /// Người dùng đã nhìn thấy ảnh đang mở, hoặc lời báo là không đọc được nó.
    pub fn is_seen(&self) -> bool {
        self.glimpse.is_some() || self.edited.is_some() || self.photo_error.is_some()
    }

    pub fn open_photo(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if self.current.as_ref() == Some(&path) {
            return;
        }
        self.close_photo(cx);
        self.current = Some(path.clone());
        self.scroll_to_open(self.columns);
        cx.notify();
        let (service, round) = (self.service.clone(), self.photo_round);
        let known = self.edits.get(&path).map(|history| history.now().clone());
        let live = self.live_round.clone();
        let passed = move || live.load(Ordering::Relaxed) != round;
        cx.spawn(async move |this, cx| {
            // Đọc cả ảnh RAW lâu gấp nhiều lần bản JPEG nằm sẵn trong nó, nên cho xem bản đó trước.
            // Làm lần lượt chứ không song song, để ảnh lướt qua không bắt máy đọc cả file.
            if photo::is_raw(&path) {
                let (service, path, known, passed) = (service.clone(), path.clone(), known.clone(), passed.clone());
                let seen = work(cx, move || {
                    if passed() {
                        return Ok(None);
                    }
                    let seen = service.glance(&path, known)?;
                    Ok(Some(Glimpse { image: to_render(seen.image), width: seen.width, height: seen.height }))
                });
                // Không có bản xem nhanh thì đợi cả ảnh; lỗi, nếu có, được báo ở đó.
                let seen = seen.await.ok().flatten();
                let current = this.update(cx, |this, cx| {
                    let current = this.photo_round == round;
                    if current {
                        this.glimpse = seen;
                        cx.notify();
                    }
                    current
                });
                if !current.unwrap_or(false) {
                    return;
                }
            }
            let draw = |params: Params, detail| {
                let (service, path) = (service.clone(), path.clone());
                move || Ok(to_render(service.pixels(&path, &params, detail)?))
            };
            let opening = {
                let (service, path) = (service.clone(), path.clone());
                work(cx, move || {
                    if passed() {
                        return Ok(None);
                    }
                    let opened = service.open_photo(&path)?;
                    let saved = opened.edit.as_ref().map(|edit| edit.params.clone());
                    let params = known.or(saved).unwrap_or_default();
                    let picture = to_render(service.pixels(&path, &params, Detail::Preview)?);
                    Ok(Some((opened, params, picture)))
                })
            };
            let (opened, params, picture) = match opening.await {
                Ok(Some(found)) => found,
                Ok(None) => return,
                Err(error) => {
                    this.update(cx, |this, cx| {
                        if this.photo_round == round {
                            this.drop_glimpse(cx);
                            this.photo_error = Some(error.message);
                            cx.notify();
                        }
                    })
                    .ok();
                    return;
                }
            };
            let (plain, untouched) = (!is_edited(&params), params.untouched());
            let base = base_of(&params);
            let current = this.update(cx, |this, cx| {
                if this.photo_round != round {
                    return false;
                }
                if let Some(asked) = opened.edit.as_ref().and_then(|edit| edit.ai.clone()) {
                    this.asked.entry(path.clone()).or_insert(asked);
                }
                match &opened.warning {
                    Some(warning) => {
                        this.locked.insert(path.clone());
                        this.say("locked", Kind::Error, warning.message.clone(), cx);
                    }
                    None => this.notices.dismiss("locked"),
                }
                let shown = params.clone();
                let history = this.edits.entry(path.clone()).or_insert_with(|| History::new(params));
                let latest = history.now().clone();
                let latest_film = latest.film.clone();
                this.info = Some(opened);
                this.original = plain.then(|| picture.clone());
                this.shown_base = base;
                this.original_base = base;
                this.drop_glimpse(cx);
                this.edited = Some(picture);
                this.sync_maker(&latest_film, cx);
                // AI có thể vừa trả lời cho ảnh này trong lúc ảnh đang được đọc.
                if latest != shown {
                    this.draw(Draw { params: latest, detail: Detail::Preview }, cx);
                }
                cx.notify();
                true
            });
            if !current.unwrap_or(false) {
                return;
            }
            if !plain && let Ok(image) = work(cx, draw(untouched, Detail::Preview)).await {
                let kept = this.update(cx, |this, cx| {
                    if this.photo_round == round && this.original_base == base {
                        this.original = Some(image);
                        cx.notify();
                    }
                });
                if kept.is_err() {
                    return;
                }
            }
            this.update(cx, |this, cx| {
                if this.photo_round == round {
                    this.ensure_samples(cx);
                }
            })
            .ok();
        })
        .detach();
    }

    pub fn pick_maker(&mut self, maker: film::Maker, cx: &mut Context<Self>) {
        if self.maker == maker {
            return;
        }
        self.maker = maker;
        self.film_at.set(0);
        self.films.scroll_to_item(0);
        cx.set_menus(menus_for(self.settings.language, self.maker));
        self.ensure_samples(cx);
        cx.notify();
    }

    /// Chuyển khay sang hãng của `film_id`; nếu ảnh chưa dùng phim (`none`) thì giữ hãng đang xem.
    pub fn sync_maker(&mut self, film_id: &str, cx: &mut Context<Self>) {
        if let Some(film) = film::by_id(film_id) {
            self.pick_maker(film.maker, cx);
        }
    }

    /// Như `sync_maker` cho màu đang áp: vừa nhận một kiểu thì khay phải cho thấy màu của kiểu đó,
    /// kể cả khi nó trùng với màu cũ.
    pub fn show_maker_in_use(&mut self, cx: &mut Context<Self>) {
        self.sync_maker(&self.params().film, cx);
    }

    /// Dựng bổ sung các ảnh mẫu còn thiếu của hãng đang xem cho ảnh hiện tại.
    pub fn ensure_samples(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.current.clone().filter(|_| self.info.is_some()) else { return };
        let needed: Vec<&'static str> = films::for_maker(self.maker)
            .map(|(id, _, _)| id)
            .filter(|id| !self.samples.contains_key(id) && self.sampling_films.insert(id))
            .collect();
        if needed.is_empty() {
            return;
        }
        let (service, round, soft) = (self.service.clone(), self.photo_round, self.shown_base.1);
        cx.spawn(async move |this, cx| {
            for id in needed {
                let params = Params { film: id.into(), soft, ..Params::default() };
                let job = {
                    let (service, path) = (service.clone(), path.clone());
                    move || Ok(to_render(service.pixels(&path, &params, Detail::Sample(SAMPLE))?))
                };
                // Thiếu một ảnh mẫu thì vẫn chọn được màu đó bằng tên.
                let drawn = work(cx, job).await.ok();
                let current = this.update(cx, |this, cx| {
                    // Đổi nền màu thì các mẫu được dựng lại từ đầu.
                    let current = this.photo_round == round && this.shown_base.1 == soft;
                    if current {
                        this.sampling_films.remove(id);
                        if let Some(image) = drawn {
                            this.samples.insert(id, image);
                            cx.notify();
                        }
                    }
                    current
                });
                if !current.unwrap_or(false) {
                    return;
                }
            }
        })
        .detach();
    }

    pub fn picture(&self) -> Option<Arc<RenderImage>> {
        if let Some(cropping) = &self.cropping
            && cropping.picture.is_some()
        {
            return cropping.picture.clone();
        }
        if self.comparing && self.original.is_some() && self.original_base == self.shown_base {
            return self.zoom.full_original.as_ref().or(self.original.as_ref()).cloned();
        }
        // Vừa thu về mà bản vừa khung chưa dựng xong thì bản cỡ đầy đủ vẫn đúng màu hơn.
        self.zoom.full.as_ref().or(self.edited.as_ref()).cloned()
    }

    pub fn compare(&mut self, on: bool, cx: &mut Context<Self>) {
        let on = on && self.info.is_some() && self.cropping.is_none() && self.has_look();
        if self.comparing != on {
            self.comparing = on;
            if on {
                self.want_full_original(cx);
            }
            cx.notify();
        }
    }

    // Chỉnh ảnh

    pub fn shown_crop(&self) -> Crop {
        self.shown_base.0
    }

    pub fn params(&self) -> Params {
        let history = self.current.as_ref().and_then(|path| self.edits.get(path));
        history.map(|history| history.now().clone()).unwrap_or_default()
    }

    /// Có gì khác ngoài khung cắt và nền màu, để so với ảnh gốc.
    pub fn has_look(&self) -> bool {
        is_edited(&Params { crop: Crop::default(), soft: false, ..self.params() })
    }

    pub fn pick_film(&mut self, id: &str, cx: &mut Context<Self>) {
        let params = Params { film: id.into(), ..self.params() };
        self.change(params, cx);
    }

    /// Một bước mới, trừ khi vẫn đang trong cùng một lần kéo.
    pub fn change(&mut self, params: Params, cx: &mut Context<Self>) {
        self.edit(cx, false, |history| {
            let new = params != *history.now();
            if new {
                history.change(params, false);
            }
            new
        });
    }

    /// `step` sửa lịch sử của ảnh đang mở và cho biết có gì đổi không.
    pub(crate) fn edit(
        &mut self,
        cx: &mut Context<Self>,
        dragging: bool,
        step: impl FnOnce(&mut History<Params>) -> bool,
    ) {
        if let Some(path) = self.current.clone().filter(|_| self.info.is_some()) {
            self.undone = None;
            if self.group.take().is_some() {
                // Nút hoàn tác cả nhóm không còn đúng nữa.
                self.notices.withdraw("apply", &Act::UndoGroup);
            }
            self.edit_photo(&path, cx, dragging, step);
        }
    }

    /// Như `edit`, cho một ảnh bất kỳ đã mở trong phiên này.
    pub fn edit_photo(
        &mut self,
        path: &Path,
        cx: &mut Context<Self>,
        dragging: bool,
        step: impl FnOnce(&mut History<Params>) -> bool,
    ) {
        let Some(history) = self.edits.get_mut(path) else { return };
        let old_film = history.now().film.clone();
        if !step(history) {
            return;
        }
        let params = history.now().clone();
        self.keep(path, params.clone(), cx);
        cx.notify();
        // Ảnh khác đang trên màn hình, hoặc ảnh này còn đang được đọc.
        if self.current.as_deref() != Some(path) || self.info.is_none() {
            return;
        }
        if params.film != old_film {
            self.sync_maker(&params.film, cx);
        }
        let exact = Draw { params: params.clone(), detail: self.exact() };
        // Lúc phóng thì bản nháp quá mờ để soi, nên dựng thẳng cỡ đầy đủ.
        if !dragging || self.wants_full() {
            self.settle = None;
            return self.draw(exact, cx);
        }
        self.draw(Draw { params, detail: Detail::Draft }, cx);
        self.settle = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SETTLE).await;
            this.update(cx, |this, cx| {
                this.settle = None;
                this.redraw(cx);
            })
            .ok();
        }));
    }

    pub fn undo(&mut self, cx: &mut Context<Self>) {
        match self.group.take() {
            Some(group) => {
                self.step_group(&group, History::undo, cx);
                let count = group.paths.len();
                let en = photos(count);
                self.say("apply", Kind::Done, say!("Đã hoàn tác cho {count} ảnh.", "Undone for {en}."), cx);
                self.undone = Some(group);
            }
            None => self.undo_one(cx),
        }
    }

    /// Hoàn tác riêng ảnh đang mở.
    pub fn undo_one(&mut self, cx: &mut Context<Self>) {
        self.moving = None;
        self.edit(cx, false, History::undo);
    }

    pub fn redo(&mut self, cx: &mut Context<Self>) {
        if let Some(group) = self.undone.take() {
            self.step_group(&group, History::redo, cx);
            let count = group.paths.len();
            let en = photos(count);
            self.say("apply", Kind::Done, say!("Đã áp lại cho {count} ảnh.", "Applied to {en} again."), cx);
            self.group = Some(group);
            return;
        }
        self.moving = None;
        self.edit(cx, false, History::redo);
    }

    fn step_group(&mut self, group: &Batch, step: fn(&mut History<Params>) -> bool, cx: &mut Context<Self>) {
        self.moving = None;
        for path in &group.paths {
            self.edit_photo(path, cx, false, step);
        }
    }

    pub fn reset(&mut self, cx: &mut Context<Self>) {
        self.change(Params::default(), cx);
    }

    /// Đặt một thanh; các lần đặt trong cùng một lần kéo là một bước.
    pub fn slide(&mut self, slider: Slider, value: f32, cx: &mut Context<Self>) {
        self.stop_glide();
        if slider == Slider::Angle {
            return self.straighten(value, cx);
        }
        let same = self.moving == Some(slider);
        let mut changed = false;
        self.edit(cx, true, |history| {
            let mut params = history.now().clone();
            slider.set(&mut params, value);
            changed = params != *history.now();
            if changed {
                history.change(params, same);
            }
            changed
        });
        if changed {
            self.moving = Some(slider);
        }
    }

    pub fn nudge(&mut self, slider: Slider, steps: f32, cx: &mut Context<Self>) {
        let now = match &self.cropping {
            Some(cropping) if slider == Slider::Angle => cropping.crop.angle,
            _ => slider.get(&self.params()),
        };
        self.slide(slider, now + slider.step() * steps, cx);
    }

    pub fn let_go(&mut self, cx: &mut Context<Self>) {
        self.dragging = None;
        self.moving = None;
        cx.notify();
    }

    pub fn is_comparing(&self) -> bool {
        self.comparing
    }

    /// Bản chỉnh đang hiện, dù người dùng đang giữ xem ảnh gốc.
    pub fn lit_picture(&self) -> Option<Arc<RenderImage>> {
        let full = self.zoom.full.as_ref().filter(|_| self.is_zoomed());
        full.or(self.edited.as_ref()).cloned()
    }

    pub fn is_open(&self) -> bool {
        self.info.is_some()
    }

    /// Các thanh AI đã kéo trên ảnh đang mở, kèm vị trí cũ.
    pub fn marks(&self) -> Vec<(Slider, f32)> {
        let asked = self.current.as_ref().and_then(|path| self.asked.get(path));
        let found = asked.and_then(|asked| Some((asked.before.as_ref()?, &asked.params)));
        found.map(|(before, put)| crate::ai_marks::marks(before, put, &self.params())).unwrap_or_default()
    }

    // Lưu

    fn keep(&mut self, path: &Path, params: Params, cx: &mut Context<Self>) {
        if self.locked.contains(path) {
            return;
        }
        self.warned = false;
        self.saver.queue(path, Edit { version: 1, params, ai: self.asked.get(path).cloned() });
        self.autosave = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(AUTOSAVE).await;
            this.update(cx, |this, cx| this.save_now(cx)).ok();
        }));
    }

    pub fn save_now(&mut self, cx: &mut Context<Self>) {
        self.saver.flush();
        self.save_next(cx);
    }

    fn save_next(&mut self, cx: &mut Context<Self>) {
        let Some((path, edit)) = self.saver.next() else { return };
        let service = self.service.clone();
        cx.spawn(async move |this, cx| {
            let (file, content) = (path.clone(), edit.clone());
            let saved = work(cx, move || service.save_edit(&file, &content)).await;
            this.update(cx, |this, cx| {
                match &saved {
                    Ok(()) => this.unsaved.remove(&path),
                    Err(error) => this.unsaved.insert(path.clone(), why_not_saved(error)),
                };
                this.saver.done(path, edit, saved.is_ok());
                this.tell_unsaved(cx);
                this.save_next(cx);
                this.close_if_done(cx);
            })
            .ok();
        })
        .detach();
    }

    pub fn tell_unsaved(&mut self, cx: &mut Context<Self>) {
        let first = self.unsaved.iter().next().map(|(path, why)| why.after(&format!("{}: ", short(path))));
        match first {
            Some(text) => self.tell(Notice::new("save", Kind::Error, text).act(Act::SaveAgain), cx),
            None => {
                self.notices.dismiss("save");
                cx.notify();
            }
        }
    }

    // Đóng app

    /// Còn bản chỉnh chưa ghi thì ghi xong đã; `close_if_done` đóng cửa sổ sau.
    fn may_close(&mut self, _: &mut Window, cx: &mut Context<Self>) -> bool {
        self.finish_crop(cx);
        if self.saver.is_empty() || self.warned {
            return true;
        }
        self.closing = true;
        self.save_now(cx);
        false
    }

    fn close_if_done(&mut self, cx: &mut Context<Self>) {
        if !self.closing || self.saver.is_busy() {
            return;
        }
        self.closing = false;
        if !self.saver.is_empty() {
            // Vẫn chưa lưu được: để người dùng thấy lỗi, lần đóng sau mới đóng thật.
            self.warned = true;
            return;
        }
        let Some(window) = self.window else { return };
        cx.defer(move |cx| {
            window.update(cx, |_, window, _| window.remove_window()).ok();
        });
    }

    /// Dựng lại ảnh đang mở sau một lần lỗi.
    pub fn redraw(&mut self, cx: &mut Context<Self>) {
        self.draw(Draw { params: self.params(), detail: self.exact() }, cx);
    }

    fn draw(&mut self, mut job: Draw, cx: &mut Context<Self>) {
        if let Some(cropping) = &self.cropping {
            job = Draw { params: Params { crop: cropping.crop, ..job.params }, detail: Detail::Frame };
        }
        if let Some(turn) = self.queue.request(job) {
            self.run(turn, cx);
        }
    }

    fn run(&mut self, Turn { round, job }: Turn<Draw>, cx: &mut Context<Self>) {
        let Some(path) = self.current.clone() else { return };
        let service = self.service.clone();
        cx.spawn(async move |this, cx| {
            let (detail, params) = (job.detail, job.params.untouched());
            let drawn = work(cx, move || Ok(to_render(service.pixels(&path, &job.params, detail)?))).await;
            this.update(cx, |this, cx| {
                let Finished { show, next } = this.queue.finish(round);
                match drawn {
                    Ok(image) if show => this.show(image, detail, params, cx),
                    Err(error) if show => {
                        this.tell(Notice::new("draw", Kind::Error, error.message).act(Act::RetryDraw), cx)
                    }
                    _ => {}
                }
                if let Some(turn) = next {
                    this.run(turn, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    fn show(&mut self, image: Arc<RenderImage>, detail: Detail, untouched: Params, cx: &mut Context<Self>) {
        self.notices.dismiss("draw");
        if detail == Detail::Frame {
            // Vừa rời chế độ cắt thì bản này không còn chỗ dùng.
            let unused = match &mut self.cropping {
                Some(cropping) => cropping.picture.replace(image),
                None => Some(image),
            };
            unused.into_iter().for_each(|image| drop_later(image, cx));
            return cx.notify();
        }
        let base = base_of(&untouched);
        let rebased = self.shown_base.1 != base.1;
        self.shown_base = base;
        if rebased {
            self.drop_samples(cx);
            self.ensure_samples(cx);
        }
        self.want_original(untouched, cx);
        if detail == Detail::Full {
            // Thu về rồi thì bản cỡ đầy đủ tới trễ không còn cần nữa.
            let unused = if self.wants_full() { self.zoom.full.replace(image) } else { Some(image) };
            unused.into_iter().for_each(|image| drop_later(image, cx));
            return cx.notify();
        }
        if !self.wants_full() {
            self.drop_full(cx);
        }
        let old = self.edited.replace(image);
        // Ảnh chưa chỉnh dùng chung một bản với ảnh gốc.
        if let Some(old) = old.filter(|old| !self.original.as_ref().is_some_and(|original| Arc::ptr_eq(old, original)))
        {
            drop_later(old, cx);
        }
        cx.notify();
    }

    /// Ảnh gốc để so sánh phải có cùng khung cắt và nền màu.
    fn want_original(&mut self, untouched: Params, cx: &mut Context<Self>) {
        let base = base_of(&untouched);
        if self.original_base == base {
            return;
        }
        self.original_base = base;
        self.zoom.full_original.take().into_iter().for_each(|image| drop_later(image, cx));
        let Some(path) = self.current.clone() else { return };
        let (service, round) = (self.service.clone(), self.photo_round);
        let old = self.original.take();
        old.into_iter()
            .filter(|old| !self.edited.as_ref().is_some_and(|edited| Arc::ptr_eq(old, edited)))
            .for_each(|image| drop_later(image, cx));
        cx.spawn(async move |this, cx| {
            let drawn = work(cx, move || Ok(to_render(service.pixels(&path, &untouched, Detail::Preview)?))).await;
            this.update(cx, |this, cx| {
                // Lỗi thì chỉ là chưa so sánh được với ảnh gốc.
                if let Ok(image) = drawn
                    && this.photo_round == round
                    && this.original_base == base
                {
                    this.original = Some(image);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    pub fn is_wide(&self) -> bool {
        self.columns == 2
    }

    pub fn focus_photo(&self, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus, cx);
    }

    // Vẽ

    fn render_panel(&self, wide: bool, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let params = self.params();
        let edited = is_edited(&params);
        let ready = self.info.is_some();
        let pad = px(if wide { 24. } else { 16. });
        let (name, description) = film::by_id(&params.film).map_or(
            (
                tr("Không phim", "No film").to_string(),
                tr("Chọn một màu phim ở dưới ảnh để bắt đầu.", "Pick a film look below the photo to start."),
            ),
            |film| (film.title(), film.description.text()),
        );
        let details = self.info.as_ref().zip(self.current.as_ref()).map(|(info, path)| {
            let (width, height) = params.crop.size(info.width, info.height);
            let size = Some(format!("{width} × {height}"));
            let facts: Vec<String> = [info.camera.clone(), info.lens.clone(), size].into_iter().flatten().collect();
            div()
                .caption()
                .text_color(colour(QUIET))
                .child(
                    div()
                        .line_clamp(2)
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(colour(INK))
                        .child(file_name(path)),
                )
                .child(facts.join(" · "))
                .children(shot::facts(&info.shot).map(|facts| div().id("shot").test_support().child(facts)))
                .children(
                    shot::advice(&info.shot)
                        .map(|text| div().id("shot-advice").test_support().mt_1().text_color(colour(INK)).child(text)),
                )
        });
        let reset = button(
            "reset",
            tr("Đặt lại", "Reset"),
            Look::Plain,
            !ready || !edited,
            Some(tip(&Reset)),
            cx.listener(|this, _, _, cx| this.reset(cx)),
        );
        let export = self.render_export(edited || self.picked.is_some(), cx);
        let above = match &self.picked {
            Some(picked) => {
                let others = self.others().len();
                let en = photos(others);
                let label = if self.applying {
                    tr("Đang áp…", "Applying…").to_string()
                } else {
                    say!("Áp kiểu này cho {others} ảnh", "Apply this look to {en}").to_string()
                };
                let off = !ready || self.applying || self.binning || self.is_exporting() || others == 0;
                let apply = cx.listener(|this, _, _, cx| this.apply_to_picked(cx));
                let marks = (!picked.is_empty()).then(|| self.render_group_marks(cx).into_any_element());
                std::iter::once(self.render_picked_header(cx).into_any_element())
                    .chain(marks)
                    .chain([button("apply", label, Look::Plain, off, None, apply).into_any_element()])
                    .collect()
            }
            None => Vec::new(),
        };
        let body = match self.tool() {
            _ if !self.has_tools() => {
                let text = tr("Mở được ảnh thì các phần chỉnh hiện ở đây.", "Open a photo to edit it here.");
                vec![div().id("no-tools").test_support().text_color(colour(QUIET)).child(text).into_any_element()]
            }
            Tool::Colour => vec![
                self.render_ai(cx).into_any_element(),
                div()
                    .id("film-heading")
                    .test_support()
                    .aria_label(name.clone())
                    .aria_description(description)
                    .child(div().title().child(name))
                    .child(div().text_color(colour(QUIET)).child(description))
                    .into_any_element(),
                self.render_basic(cx).into_any_element(),
                self.render_looks(cx).into_any_element(),
            ],
            Tool::Detail => {
                let mut parts = vec![self.render_detail(cx).into_any_element()];
                parts.extend(details.map(IntoElement::into_any_element));
                parts
            }
            Tool::Areas => vec![self.render_areas(cx).into_any_element()],
            Tool::Spots => vec![self.render_heal(cx).into_any_element()],
            // Mục này có bảng riêng, xem `render_crop_panel`.
            Tool::Crop => Vec::new(),
        };
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .h_full()
            .w(px(if wide { 330. } else { 264. }))
            .bg(colour(PANEL))
            .child(self.render_tools(cx))
            .child(
                div()
                    .id("panel")
                    .test_support()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.panel_scroll)
                    .p(pad)
                    .flex()
                    .flex_col()
                    .gap_5()
                    .children(body),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .border_t_1()
                    .border_color(colour(RAISED))
                    .px(pad)
                    .py_3()
                    .children(above)
                    .child(self.render_output(cx))
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .when(self.picked.is_none(), |this| this.child(reset))
                            .child(div().flex_1().min_w_0().flex().flex_col().child(export)),
                    ),
            )
    }
}

impl Focusable for Workspace {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for Workspace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let width = f32::from(window.viewport_size().width);
        let wide = width >= WIDE;
        self.columns = columns(wide);
        self.refresh_light(cx);
        let margin = if wide { 24. } else { 16. };
        // Có hộp thoại thì không phím nào của cửa sổ chạy; đang gõ chữ thì phím không có ⌘ là của ô chữ.
        let blocked =
            self.ai.is_consenting() || self.is_consenting_sharpness() || self.listing || self.asking_bin.is_some();
        let cropping = self.cropping.is_some();
        let versus = self.versus.is_some();
        let context = match (blocked, self.ai.is_typing(window, cx) || self.looks.is_typing(window, cx)) {
            (true, _) => "Blocked",
            _ if cropping => "Workspace Crop",
            _ if versus => "Workspace Photo Versus",
            (_, true) => "Workspace",
            _ => "Workspace Photo",
        };
        let photo_keys = context == "Workspace Photo";
        let root = div()
            .key_context(context)
            .relative()
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .font_family(FONT)
            .text_size(px(14.))
            .line_height(px(20.))
            .text_color(colour(INK))
            .bg(colour(TABLE))
            // Menu gửi thẳng lệnh, nên có hộp thoại thì phải bỏ hẳn chỗ nhận.
            .when(!blocked, |this| {
                this.on_action(cx.listener(|this, _: &OpenFolder, _, cx| this.choose_folder(cx)))
                    .on_action(cx.listener(|this, _: &Export, _, cx| this.export(cx)))
                    .on_action(cx.listener(|this, _: &AutoFix, _, cx| this.auto_fix(cx)))
                    .on_action(cx.listener(|this, _: &AskAi, window, cx| this.ask_ai(window, cx)))
                    .on_action(cx.listener(|this, _: &ShowShortcuts, window, cx| this.show_shortcuts(window, cx)))
            })
            .when(!blocked && !versus, |this| {
                this.on_action(cx.listener(|this, tool: &PickTool, window, cx| {
                    if let Some(tool) = Tool::ALL.get(tool.0) {
                        this.pick_tool(*tool, window, cx);
                    }
                }))
                .on_action(cx.listener(|this, _: &TurnLeft, _, cx| this.turn(false, cx)))
                .on_action(cx.listener(|this, _: &TurnRight, _, cx| this.turn(true, cx)))
            })
            .when(!blocked && versus, |this| {
                this.on_action(cx.listener(|this, _: &PreferRight, _, cx| this.prefer_right(cx)))
                    .on_action(cx.listener(|this, _: &EndCompare, _, cx| this.end_versus(cx)))
                    .on_action(cx.listener(|this, _: &Compare, _, cx| this.end_versus(cx)))
            })
            .when(!blocked && !cropping, |this| {
                this.on_action(cx.listener(|this, _: &PreviousPhoto, _, cx| this.step(-1, cx)))
                    .on_action(cx.listener(|this, _: &NextPhoto, _, cx| this.step(1, cx)))
                    .on_action(cx.listener(|this, _: &PhotoAbove, _, cx| this.step(-(this.columns as isize), cx)))
                    .on_action(cx.listener(|this, _: &PhotoBelow, _, cx| this.step(this.columns as isize, cx)))
                    .on_action(cx.listener(|this, _: &Keep, _, cx| this.mark(Mark::Keep, cx)))
                    .on_action(cx.listener(|this, _: &Reject, _, cx| this.mark(Mark::Reject, cx)))
                    .on_action(cx.listener(|this, _: &KeepAndGo, _, cx| this.mark_and_go(Mark::Keep, cx)))
                    .on_action(cx.listener(|this, _: &RejectAndGo, _, cx| this.mark_and_go(Mark::Reject, cx)))
            })
            // Khi so hai ảnh thì không thấy bảng chỉnh, nên phím không được chỉnh ngầm.
            .when(!blocked && !cropping && !versus, |this| {
                this.on_action(cx.listener(|this, _: &Compare, window, cx| this.start_versus(window, cx)))
                    .on_action(cx.listener(|this, _: &ToggleZoom, _, cx| this.toggle_zoom(None, cx)))
                    .on_action(cx.listener(|this, film: &PickFilm, _, cx| {
                        if let Some((id, _, _)) = films::for_maker(this.maker).nth(film.0) {
                            this.pick_film(id, cx);
                        }
                    }))
                    .on_action(cx.listener(|this, chosen: &ChooseFilm, _, cx| {
                        if let Some(film) = film::FILMS.get(chosen.0) {
                            this.pick_maker(film.maker, cx);
                            this.pick_film(film.id, cx);
                        }
                    }))
                    .on_action(cx.listener(|this, _: &Undo, _, cx| this.undo(cx)))
                    .on_action(cx.listener(|this, _: &Redo, _, cx| this.redo(cx)))
                    .on_action(cx.listener(|this, _: &Reset, _, cx| this.reset(cx)))
                    .on_action(cx.listener(|this, _: &Darker, _, cx| this.nudge(Slider::Exposure, -KEY_LIGHT, cx)))
                    .on_action(cx.listener(|this, _: &Brighter, _, cx| this.nudge(Slider::Exposure, KEY_LIGHT, cx)))
                    .on_action(cx.listener(|this, _: &Cooler, _, cx| this.nudge(Slider::Temperature, -KEY_WARMTH, cx)))
                    .on_action(cx.listener(|this, _: &Warmer, _, cx| this.nudge(Slider::Temperature, KEY_WARMTH, cx)))
                    .on_action(cx.listener(|this, _: &CopyLook, _, cx| this.copy_look(cx)))
                    .on_action(cx.listener(|this, _: &PasteLook, _, cx| this.paste_look(cx)))
                    .on_action(cx.listener(|this, _: &TogglePick, _, cx| this.toggle_pick(cx)))
                    .on_action(cx.listener(|this, _: &PickAll, _, cx| this.pick_all(cx)))
                    .on_action(cx.listener(|this, _: &StopPicking, _, cx| this.stop_picking(cx)))
                    .on_action(cx.listener(|this, _: &TrashPhotos, window, cx| this.ask_trash(window, cx)))
                    .on_action(cx.listener(|this, _: &ToggleMarks, _, cx| this.toggle_marks(cx)))
                    .on_action(cx.listener(|this, _: &StartCrop, window, cx| this.start_crop(window, cx)))
            })
            .when(!blocked && cropping, |this| {
                this.on_action(cx.listener(|this, _: &FinishCrop, _, cx| this.finish_crop(cx)))
                    .on_action(cx.listener(|this, _: &CancelCrop, _, cx| this.cancel_crop(cx)))
            })
            .on_action(
                cx.listener(|this, language: &SetLanguage, window, cx| this.set_language(language.0, window, cx)),
            )
            .on_action(|_: &HideApp, _, cx| cx.hide())
            .on_action(|_: &Minimize, window, _| window.minimize_window())
            .on_action(cx.listener(|this, _: &Quit, window, cx| {
                if this.may_close(window, cx) {
                    window.remove_window();
                }
            }))
            .on_key_down(cx.listener(move |this, event: &gpui_kit::KeyDownEvent, _, cx| {
                if photo_keys && event.keystroke.key == "\\" && !event.keystroke.modifiers.modified() {
                    this.compare(true, cx);
                }
            }))
            .on_key_up(cx.listener(|this, event: &gpui_kit::KeyUpEvent, _, cx| {
                if event.keystroke.key == "\\" {
                    this.compare(false, cx);
                }
            }))
            .on_mouse_move(cx.listener(|this, event, window, cx| this.drag_photo(event, window.scale_factor(), cx)))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.compare(false, cx);
                    this.release_photo(cx);
                }),
            );
        if self.settings.folder.is_none() {
            return root
                .child(self.render_photo(margin, cx))
                .child(title_bar())
                .child(div().absolute().top(px(TITLE_BAR)).right_4().w(px(220.)).child(self.render_language(false, cx)))
                .child(self.render_notices(cx))
                .children(self.render_shortcuts(cx));
        }
        root.child(self.render_strip(wide, cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .min_h_0()
                            .pt(px(TITLE_BAR))
                            .flex()
                            .flex_col()
                            .when(!cropping && !versus, |this| this.children(self.render_marks_bar(margin, cx)))
                            .child(match self.render_versus(margin, cx) {
                                Some(two) => two,
                                None => self.render_photo(margin, cx).into_any_element(),
                            })
                            .child(self.render_notices(cx)),
                    )
                    .when(
                        (self.is_open() || self.glimpse.is_some()) && self.tool() == Tool::Colour && !versus,
                        |this| this.child(self.render_films(width, cx)),
                    ),
            )
            .children(match self.render_crop_panel(wide, cx) {
                Some(panel) => Some(panel),
                None => (!versus).then(|| self.render_panel(wide, cx).into_any_element()),
            })
            .child(title_bar())
            .children(self.render_consent(cx))
            .children(self.render_sharp_consent(cx))
            .children(self.render_bin_dialog(cx))
            .children(self.render_shortcuts(cx))
    }
}

/// Dải trong suốt trên cùng để kéo cửa sổ; mỗi cột tự chừa chỗ cho nó, nên nền cột chạy tới đỉnh.
fn title_bar() -> impl IntoElement {
    let clear = gpui_kit::transparent_black();
    div().absolute().top_0().left_0().w_full().child(TitleBar::new().bg(clear).border_color(clear))
}

#[cfg(test)]
impl Workspace {
    pub fn is_ready(&self) -> bool {
        self.info.is_some() && self.edited.is_some()
    }
    pub fn has_glimpse(&self) -> bool {
        self.glimpse.is_some()
    }
    pub fn is_settled(&self) -> bool {
        self.queue.is_idle() && self.settle.is_none()
    }
    pub fn has_original(&self) -> bool {
        self.original.is_some()
    }
    pub fn picture_id(&self) -> Option<gpui_kit::ImageId> {
        self.picture().map(|image| image.id)
    }
    pub fn problem(&self) -> Option<gpui_kit::SharedString> {
        self.trouble().map(|problem| problem.title)
    }
    pub fn current_name(&self) -> Option<String> {
        self.current.as_deref().map(stem)
    }
    pub fn notice(&self, key: &str) -> Option<&Notice> {
        self.notices.get(key)
    }
}
