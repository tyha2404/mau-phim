//! Trời đậm hơn trên nhiều ảnh: gốc, cả vùng, chỉ màu ở `x,y`. `area <ra.jpg> <ảnh> x,y [<ảnh> x,y ...]`, theo cạnh dài.
use mau_phim_core::{
    areas::{Area, Near, Shape, colour_at},
    develop::develop,
    edits::Params,
    photo,
};
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let mut rows = Vec::new();
    for pair in args[1..].chunks(2) {
        let photo = photo::open(pair[0].as_ref()).unwrap().shrink(640);
        let (x, y) = pair[1].split_once(',').unwrap();
        let colour = colour_at(&photo, [x.parse().unwrap(), y.parse().unwrap()]);
        let tall = photo.height as f32 / photo.width.max(photo.height) as f32;
        let shape = Shape::Fade { from: [0.5, tall * 0.4], to: [0.5, tall * 0.9] };
        let area = |only| Area { shape, exposure: -1.0, temperature: -10.0, saturation: 20.0, only };
        let made = |areas| develop(&photo, &Params { areas, ..Params::default() });
        let near = Some(Near { colour, spread: Near::SPREAD });
        rows.push([made(vec![]), made(vec![area(None)]), made(vec![area(near)])]);
    }
    let tall: u32 = rows.iter().map(|row| row[0].height()).sum();
    let mut sheet = image::RgbImage::new(640 * 3, tall);
    let mut y = 0;
    for row in rows {
        for (i, image) in row.iter().enumerate() {
            image::imageops::replace(&mut sheet, image, 640 * i as i64, y);
        }
        y += row[0].height() as i64;
    }
    sheet.save(&args[0]).unwrap();
}
