//! Spec 019: phần ảnh gửi cho AI.

#[path = "common/m3.rs"]
mod m3;

use image::{Rgb, RgbImage};
use mau_phim_core::best::crop;

#[test]
fn crops_around_the_focus_without_details() {
    let dir = tempfile::tempdir().unwrap();
    // Nền đen, một mảng trắng đúng chỗ máy lấy nét: lệch sang phải và xuống dưới.
    let image = RgbImage::from_fn(3000, 2000, |x, y| {
        Rgb([if (2100..2500).contains(&x) && (1200..1600).contains(&y) { 255 } else { 0 }; 3])
    });
    let path = dir.path().join("1.JPG");
    let shot = m3::Shot { focus: Some(((3000, 2000), [800, 400, 200, 200])), ..Default::default() };
    m3::write(&path, &image, &shot);
    let bytes = crop(&path).unwrap();
    assert!(!bytes.windows(4).any(|part| part == b"Exif"), "không mang thông tin chụp");
    let sent = image::load_from_memory(&bytes).unwrap().into_rgb8();
    assert_eq!(sent.dimensions(), (1000, 1000));
    assert!(sent.get_pixel(500, 500).0[0] > 200, "giữa phần cắt là chỗ lấy nét");
    // Ảnh nhỏ hơn thì lấy phần vuông lớn nhất có được; không ghi chỗ lấy nét thì lấy giữa ảnh.
    let small = dir.path().join("2.JPG");
    RgbImage::from_fn(900, 600, |x, _| Rgb([if (400..500).contains(&x) { 255 } else { 0 }; 3])).save(&small).unwrap();
    let sent = image::load_from_memory(&crop(&small).unwrap()).unwrap().into_rgb8();
    assert_eq!(sent.dimensions(), (600, 600));
    assert!(sent.get_pixel(300, 300).0[0] > 200);
}
