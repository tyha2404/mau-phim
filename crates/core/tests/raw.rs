mod common;

use common::*;
use mau_phim_core::{Error, develop::develop, edits::Params, photo};

#[test]
fn opens_m3_raw() {
    let photo = photo::open(&sample("m3.CR2")).unwrap();
    assert_eq!((photo.width, photo.height), (6000, 4000));
    let ours = median_luma(&develop(&photo, &Params::default()));
    let camera = median_luma(&image::open(sample("m3.jpg")).unwrap().to_rgb8());
    assert!((ours / camera - 1.0).abs() < 0.15, "trung vị độ sáng {ours} so với máy ảnh {camera}");
}

#[test]
fn turns_portrait_photos() {
    let folder = tempfile::tempdir().unwrap();
    let flat = photo::open(&sample("m3.CR2")).unwrap();
    let turned = photo::open(&m3_turned(folder.path(), 6)).unwrap();
    assert_eq!((turned.width, turned.height), (4000, 6000));
    // Hướng 6: góc trên trái của ảnh gốc nằm ở góc trên phải.
    assert_eq!(turned.pixels[4000 - 1], flat.pixels[0]);
    assert_eq!(turned.pixels[4000 - 1 + 4000 * 5999], flat.pixels[5999]);

    let mut wide = image::RgbImage::new(40, 20);
    wide.put_pixel(0, 0, image::Rgb([255, 0, 0]));
    let path = folder.path().join("turned.png.jpg");
    let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(std::fs::File::create(&path).unwrap(), 100);
    // TIFF nhỏ nhất với một thẻ: hướng = 8.
    let exif = b"II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x08\0\0\0\0\0\0\0".to_vec();
    image::ImageEncoder::set_exif_metadata(&mut encoder, exif).unwrap();
    wide.write_with_encoder(encoder).unwrap();
    let turned = photo::open(&path).unwrap();
    assert_eq!((turned.width, turned.height), (20, 40));
    assert!(turned.pixels[20 * 39][0] > 0.3, "hướng 8: góc trên trái xuống góc dưới trái");
}

#[test]
fn broken_raw_is_an_error() {
    let folder = tempfile::tempdir().unwrap();
    let whole = std::fs::read(sample("m3.CR2")).unwrap();
    for (name, data) in [
        ("cut.CR2", &whole[..whole.len() / 2]),
        ("short.CR2", &whole[..5000]),
        ("empty.CR2", &[][..]),
        ("text.CR2", &b"khong phai anh"[..]),
        ("text.jpg", &b"khong phai anh"[..]),
    ] {
        let path = folder.path().join(name);
        std::fs::write(&path, data).unwrap();
        assert!(matches!(photo::open(&path), Err(Error::Unreadable(_))), "{name}");
    }
    assert!(matches!(photo::open(&folder.path().join("none.CR2")), Err(Error::NotFound(_))));
}
