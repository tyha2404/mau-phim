//! Xuất ảnh đã chỉnh ra JPEG.

use std::{
    fs::{self, File, OpenOptions},
    io::{BufReader, Cursor, ErrorKind, Write},
    path::{Path, PathBuf},
};

use exif::{In, Tag, experimental::Writer};
use image::{ImageEncoder, codecs::jpeg::JpegEncoder};

use serde::{Deserialize, Serialize};

use crate::{
    Error, Result,
    develop::{develop, shrink},
    edits::Params,
    photo::Photo,
};

/// Độ nén JPEG của ảnh xuất.
pub const QUALITY: u8 = 95;

/// Cách xuất người dùng đã chọn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Output {
    pub size: Size,
    /// Ghi thông tin chụp vào ảnh xuất.
    pub info: bool,
}

impl Default for Output {
    fn default() -> Self {
        Self { size: Size::Full, info: true }
    }
}

/// Cỡ ảnh xuất, theo việc sẽ làm với ảnh.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Size {
    Share,
    Send,
    /// Cả khi file ghi một cỡ mà bản này chưa biết.
    #[default]
    #[serde(other)]
    Full,
}

impl Size {
    /// Cạnh dài tối đa; `None` là giữ nguyên cỡ.
    pub fn long_edge(self) -> Option<u32> {
        match self {
            Self::Full => None,
            Self::Share => Some(2048),
            Self::Send => Some(1280),
        }
    }

    fn quality(self) -> u8 {
        if self == Self::Send { 85 } else { QUALITY }
    }
}

/// Thông tin chụp được giữ lại. Không có vị trí, để không lộ chỗ chụp. Không có hướng ảnh, vì điểm ảnh đã được xoay.
const KEPT: [Tag; 14] = [
    Tag::Make,
    Tag::Model,
    Tag::DateTime,
    Tag::DateTimeOriginal,
    Tag::DateTimeDigitized,
    Tag::ExposureTime,
    Tag::FNumber,
    Tag::PhotographicSensitivity,
    Tag::ExposureBiasValue,
    Tag::ExposureProgram,
    Tag::Flash,
    Tag::FocalLength,
    Tag::LensModel,
    Tag::LensSpecification,
];

/// Ghi `photo` (đọc từ `source`) vào `folder`, và trả về file đã ghi. Không ghi đè file nào.
pub fn export(source: &Path, photo: &Photo, params: &Params, output: Output, folder: &Path) -> Result<PathBuf> {
    let mut image = develop(photo, params);
    if let Some(long_edge) = output.size.long_edge() {
        image = shrink(&image, long_edge);
    }
    let mut bytes = Vec::new();
    let mut encoder = JpegEncoder::new_with_quality(&mut bytes, output.size.quality());
    if let Some(info) = output.info.then(|| shooting_info(source)).flatten() {
        encoder.set_exif_metadata(info).map_err(|e| Error::Other(e.to_string()))?;
    }
    encoder
        .write_image(&image, image.width(), image.height(), image::ExtendedColorType::Rgb8)
        .map_err(|e| Error::Other(e.to_string()))?;

    let name = source.file_stem().unwrap_or_default().to_string_lossy();
    let target = reserve(folder, &name)?;
    let part = target.with_extension("jpg.part");
    let written = write(&part, &bytes).and_then(|()| Ok(fs::rename(&part, &target)?));
    if written.is_err() {
        let _ = fs::remove_file(&part);
        let _ = fs::remove_file(&target);
    }
    written.map(|()| target)
}

/// Tạo file trống với tên chưa ai dùng, để giữ chỗ.
fn reserve(folder: &Path, name: &str) -> Result<PathBuf> {
    for number in 1.. {
        let suffix = if number == 1 { String::new() } else { format!("-{number}") };
        let path = folder.join(format!("{name}{suffix}.jpg"));
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(_) => return Ok(path),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e.into()),
        }
    }
    unreachable!()
}

fn write(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut file = File::create(path)?;
    file.write_all(bytes)?;
    Ok(file.sync_all()?)
}

fn shooting_info(source: &Path) -> Option<Vec<u8>> {
    let read = exif::Reader::new().read_from_container(&mut BufReader::new(File::open(source).ok()?)).ok()?;
    let mut writer = Writer::new();
    let fields: Vec<_> = KEPT.iter().filter_map(|&tag| read.get_field(tag, In::PRIMARY)).collect();
    if fields.is_empty() {
        return None;
    }
    fields.iter().for_each(|field| writer.push_field(field));
    let mut bytes = Cursor::new(Vec::new());
    writer.write(&mut bytes, read.little_endian()).ok()?;
    Some(bytes.into_inner())
}
