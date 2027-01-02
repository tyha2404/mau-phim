//! Xem cả thư mục để tìm ảnh giống nhau và ảnh mờ.

use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    path::{Path, PathBuf},
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread,
};

use mau_phim_core::{
    best::{self, Look, Opinions},
    lang::Lang,
    photo,
    seen::{self, Entry, Known},
};

use crate::{Failure, Service, lock};

/// Mỗi ảnh lớn chiếm khoảng 70 MB khi đọc, và giao diện vẫn phải mượt.
const READERS: usize = 6;

/// Một lần xem đang chạy: đã tới đâu, và có phải dừng không.
#[derive(Debug, Default)]
pub struct Survey {
    done: AtomicUsize,
    stopped: AtomicBool,
    /// Đo lại cả những ảnh đã nhớ.
    again: bool,
}

impl Survey {
    /// Đo lại mọi ảnh thay vì lấy kết quả đã nhớ.
    pub fn again() -> Self {
        Self { again: true, ..Self::default() }
    }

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
    /// Những ảnh trong `paths` đã xem từ trước và chưa đổi, theo đúng thứ tự. `paths` cùng một thư mục.
    pub fn recall(&self, paths: &[PathBuf]) -> Seen {
        let (_, known) = self.known(paths);
        let of = |path: &PathBuf| Some((path.clone(), recalled(&known, path)?));
        paths.iter().filter_map(of).collect()
    }

    /// Những gì AI đã nói về các ảnh chưa đổi. `paths` cùng một thư mục.
    pub fn opinions(&self, paths: &[PathBuf]) -> Opinions {
        let (_, known) = self.known(paths);
        let of = |path: &PathBuf| {
            let entry = known.get(path.file_name()?.to_str()?).filter(|entry| entry.is_of(path))?;
            Some((path.clone(), entry.ai.clone()?))
        };
        paths.iter().filter_map(of).collect()
    }

    /// Hỏi AI về một loạt: mỗi phần tử của `shots` là các file của một tấm. Chỉ chạy khi người dùng đã đồng ý.
    pub fn ask_sharpness(&self, shots: &[Vec<PathBuf>], consent: bool, lang: Lang) -> Result<Opinions, Failure> {
        if !consent {
            return Err(Failure::new("consent_needed", ""));
        }
        let turn = self.ai.begin()?;
        // Gửi JPEG của máy khi có, áp ý kiến cho mọi file của tấm đó.
        let crops = shots
            .iter()
            .map(|files| {
                let sent = files.iter().find(|file| !photo::is_raw(file)).or(files.first());
                best::crop(sent.ok_or_else(|| Failure::new("unknown", "a shot without files"))?).map_err(Failure::from)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let answers = turn.sharpness(&crops, lang)?;
        let said: Opinions = shots
            .iter()
            .zip(answers)
            .flat_map(|(files, opinion)| files.iter().map(move |file| (file.clone(), opinion.clone())))
            .collect();

        let (place, mut known) = self.known(&shots.concat());
        for (path, opinion) in &said {
            let entry = path.file_name().and_then(|name| name.to_str()).and_then(|name| known.get_mut(name));
            if let Some(entry) = entry.filter(|entry| entry.is_of(path)) {
                entry.ai = Some(opinion.clone());
            }
        }
        if let Some((file, folder)) = place
            && let Err(error) = seen::save(&file, &folder, &known)
        {
            eprintln!("mau-phim: seen: {error}");
        }
        Ok(said)
    }

    /// Chỗ nhớ của thư mục chứa `paths`, và những gì đang nhớ. Đọc không được thì coi như chưa xem.
    fn known(&self, paths: &[PathBuf]) -> (Option<(PathBuf, PathBuf)>, Known) {
        let folder = paths.first().and_then(|path| path.parent());
        let place = self.shelf.as_ref().zip(folder).map(|(dir, folder)| (seen::file_for(dir, folder), folder.into()));
        let known = place.as_ref().map(|(file, folder): &(PathBuf, PathBuf)| seen::load(file, folder));
        let known = known.and_then(|known| known.inspect_err(|error| eprintln!("mau-phim: seen: {error}")).ok());
        (place, known.unwrap_or_default())
    }

    /// Chỉ đọc ảnh, và chỉ những ảnh chưa xem. `None` khi bị dừng giữa chừng; phần đã đo vẫn được nhớ.
    pub fn survey(&self, paths: Vec<PathBuf>, survey: &Survey) -> Option<Seen> {
        let (place, mut known) = self.known(&paths);
        let mut looks: Vec<_> = paths.iter().map(|path| recalled(&known, path).filter(|_| !survey.again)).collect();
        let unknown: Vec<usize> = (0..paths.len()).filter(|at| looks[*at].is_none()).collect();
        survey.done.store(paths.len() - unknown.len(), Ordering::Relaxed);

        let (next, read) = (AtomicUsize::new(0), Mutex::new(Vec::new()));
        let work = || {
            while !survey.is_stopped() {
                let Some(&at) = unknown.get(next.fetch_add(1, Ordering::Relaxed)) else { break };
                let path = &paths[at];
                // Ghi dấu file trước khi đọc, để file đổi trong lúc đọc thì lần sau đo lại.
                let stamp = Entry::new(path, None);
                // Một file lạ làm thư viện đọc ảnh dừng đột ngột cũng chỉ là lỗi của ảnh đó.
                let seen = catch_unwind(AssertUnwindSafe(|| best::look(path)));
                let look = seen.ok().and_then(Result::ok);
                lock(&read).push((
                    at,
                    stamp.map(|mut entry| {
                        entry.look = look.clone();
                        entry
                    }),
                    look,
                ));
                survey.done.fetch_add(1, Ordering::Relaxed);
            }
        };
        thread::scope(|scope| (0..READERS).for_each(|_| drop(scope.spawn(work))));

        let read = read.into_inner().unwrap_or_else(|poisoned| poisoned.into_inner());
        let news = !read.is_empty();
        for (at, entry, look) in read {
            if let Some((name, mut entry)) = paths[at].file_name().and_then(|name| name.to_str()).zip(entry) {
                // Đo lại không làm quên ý kiến của AI về file không đổi.
                entry.ai = known.get(name).filter(|old| old.is_of(&paths[at])).and_then(|old| old.ai.clone());
                known.insert(name.to_owned(), entry);
            }
            looks[at] = Some(look);
        }
        if let Some((file, folder)) = place.filter(|_| news) {
            // Quên những file đã rời thư mục.
            known.retain(|name, _| folder.join(name).is_file());
            if let Err(error) = seen::save(&file, &folder, &known) {
                eprintln!("mau-phim: seen: {error}");
            }
        }
        (!survey.is_stopped()).then(|| paths.into_iter().zip(looks.into_iter().map(Option::flatten)).collect())
    }
}

fn recalled(known: &Known, path: &Path) -> Option<Option<Look>> {
    let name = path.file_name()?.to_str()?;
    known.get(name).filter(|entry| entry.is_of(path)).map(|entry| entry.look.clone())
}
