//! In số tự chỉnh của từng ảnh, và ghi bảng trước/sau: `auto <file ra.jpg> <ảnh>...`
use mau_phim_core::{auto, crop::Crop, develop::preview, edits::Params, photo};
fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().unwrap();
    let files: Vec<_> = args.collect();
    let (w, h) = (360, 360);
    let across = 4;
    let mut sheet = image::RgbImage::new(w * 2 * across, h * (files.len() as u32).div_ceil(across));
    for (i, file) in files.iter().enumerate() {
        let photo = photo::open(file.as_ref()).unwrap().shrink(1600);
        let start = std::time::Instant::now();
        let tone = auto::tone(&photo);
        let mid = start.elapsed();
        let angle = auto::level(&photo);
        println!("{i:2} {} {tone:?} góc {angle:?} ({mid:?}, {:?})", &file[file.len() - 12..], start.elapsed() - mid);
        let mut params = tone.apply(&Params::default());
        params.crop = Crop { angle: angle.unwrap_or(0.0), ..Crop::default() }.fitted(photo.width, photo.height);
        let (x, y) = ((i as u32 % across * 2 * w) as i64, (i as u32 / across * h) as i64);
        image::imageops::replace(&mut sheet, &preview(&photo, &Params::default(), w - 6), x, y);
        image::imageops::replace(&mut sheet, &preview(&photo, &params, w - 6), x + w as i64, y);
    }
    sheet.save(out).unwrap();
}
