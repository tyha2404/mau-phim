//! Ảnh trong một thư mục.

use std::{
    fs,
    path::{Path, PathBuf},
};

use crate::{Result, develop, edits::Params, photo};

/// Ảnh CR2 và JPEG nằm ngay trong thư mục, xếp theo tên.
pub fn list(folder: &Path) -> Result<Vec<PathBuf>> {
    let mut photos = Vec::new();
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        // Tên bắt đầu bằng dấu chấm gồm cả file phụ "._" mà macOS để lại trên thẻ nhớ.
        let hidden = path.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.'));
        if !hidden && (photo::is_raw(&path) || photo::is_jpeg(&path)) && path.is_file() {
            photos.push(path);
        }
    }
    photos.sort_by_key(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()));
    Ok(photos)
}

/// JPEG nhỏ, đúng chiều, lấy từ ảnh có sẵn trong RAW nên nhanh.
pub fn thumbnail(path: &Path, long_edge: u32) -> Result<Vec<u8>> {
    let small = develop::develop(&photo::open_small(path, long_edge)?.0, &Params::default());
    develop::to_jpeg(&small, 80)
}
