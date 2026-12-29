//! Chuyển ảnh vào Thùng rác.

use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

use crate::Failure;

/// Kết quả của một ảnh.
#[derive(Clone, Debug)]
pub struct Binned {
    pub path: PathBuf,
    /// Ảnh đã bị xoá hay đổi tên từ trước, nên không có gì để dọn.
    pub missing: bool,
    /// `None` là ảnh không còn trong thư mục.
    pub error: Option<Failure>,
}

/// Nơi nhận ảnh: Thùng rác của máy, hoặc một thư mục khi chạy test.
#[derive(Clone, Debug, Default)]
pub enum Bin {
    #[default]
    System,
    Folder(PathBuf),
}

impl Bin {
    pub fn take(&self, path: &Path) -> Binned {
        // Mất cả thư mục, như khi rút thẻ nhớ, thì không phải là đã dọn xong.
        let missing = path.symlink_metadata().is_err_and(|error| error.kind() == ErrorKind::NotFound)
            && path.parent().is_some_and(Path::is_dir);
        let error = if missing { None } else { self.put(path).err() };
        Binned { path: path.into(), missing, error }
    }

    fn put(&self, path: &Path) -> Result<(), Failure> {
        match self {
            Self::System => system(path),
            Self::Folder(folder) if !folder.is_dir() => Err(Failure::new("no_bin", "no test bin")),
            Self::Folder(folder) => {
                let moved = fs::rename(path, folder.join(path.file_name().unwrap_or_default()));
                moved.map_err(|error| match error.kind() {
                    ErrorKind::PermissionDenied => Failure::new("photo_locked", &error.to_string()),
                    _ => mau_phim_core::Error::from(error).into(),
                })
            }
        }
    }
}

#[cfg(target_os = "macos")]
fn system(path: &Path) -> Result<(), Failure> {
    use objc2_foundation::{NSFileManager, NSURL};
    objc2::rc::autoreleasepool(|_| {
        let url = NSURL::from_file_path(path).ok_or_else(|| Failure::new("not_found", "not an absolute path"))?;
        NSFileManager::defaultManager()
            .trashItemAtURL_resultingItemURL_error(&url, None)
            .map_err(|error| Failure::new(kind_of(error.code()), &error.to_string()))
    })
}

#[cfg(not(target_os = "macos"))]
fn system(_: &Path) -> Result<(), Failure> {
    Err(Failure::new("no_bin", "only macOS is supported"))
}

/// Loại lỗi theo mã của Foundation (`NSCocoaErrorDomain`).
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn kind_of(code: isize) -> &'static str {
    match code {
        // NSFeatureUnsupportedError: ổ đĩa không có Thùng rác.
        3328 => "no_bin",
        // NSFileWriteNoPermissionError, NSFileWriteVolumeReadOnlyError.
        513 | 642 => "photo_locked",
        // NSFileNoSuchFileError, NSFileReadNoSuchFileError.
        4 | 260 => "not_found",
        // NSFileWriteOutOfSpaceError.
        640 => "disk_full",
        _ => "unknown",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_refusal_has_a_reason() {
        for (code, kind) in
            [(3328, "no_bin"), (513, "photo_locked"), (642, "photo_locked"), (4, "not_found"), (640, "disk_full")]
        {
            assert_eq!(kind_of(code), kind, "{code}");
        }
        assert_eq!(kind_of(1), "unknown");
        let said: std::collections::HashSet<_> =
            ["no_bin", "photo_locked", "unknown"].map(|kind| Failure::new(kind, "").message.vi).into();
        assert_eq!(said.len(), 3, "mỗi lý do một câu riêng");
    }
}
