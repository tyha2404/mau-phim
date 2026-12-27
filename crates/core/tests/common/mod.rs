#![allow(dead_code)]
use std::path::{Path, PathBuf};

use image::RgbImage;

/// File trong samples/. Thiếu thì test thất bại: một test tự bỏ qua không chứng minh gì.
pub fn sample(name: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples").join(name);
    assert!(path.is_file(), "thiếu samples/{name}: chạy scripts/fetch-sample.sh");
    path
}

pub fn luma(p: [u8; 3]) -> f32 {
    let linear = |v: u8| {
        let v = v as f32 / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * linear(p[0]) + 0.7152 * linear(p[1]) + 0.0722 * linear(p[2])
}

pub fn median_luma(image: &RgbImage) -> f32 {
    let mut all: Vec<f32> = image.pixels().step_by(17).map(|p| luma(p.0)).collect();
    all.sort_by(f32::total_cmp);
    all[all.len() / 2]
}

/// Bản sao của ảnh M3 với thẻ hướng trong IFD0 được đổi.
pub fn m3_turned(folder: &Path, orientation: u16) -> PathBuf {
    let mut data = std::fs::read(sample("m3.CR2")).unwrap();
    let u16_at = |data: &[u8], at: usize| u16::from_le_bytes([data[at], data[at + 1]]);
    let start = u32::from_le_bytes(data[4..8].try_into().unwrap()) as usize;
    let entry = (0..u16_at(&data, start) as usize)
        .map(|i| start + 2 + 12 * i)
        .find(|&at| u16_at(&data, at) == 0x0112)
        .expect("thẻ hướng");
    data[entry + 8..entry + 10].copy_from_slice(&orientation.to_le_bytes());
    let path = folder.join("turned.CR2");
    std::fs::write(&path, data).unwrap();
    path
}
