//! Xem trước/sau khi xoá vết: `heal <ra.jpg> <ảnh> <bán kính> x,y [x,y ...]`, theo cạnh dài.
use mau_phim_core::{
    develop::develop,
    edits::Params,
    heal::{Spot, find},
    photo,
};
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let photo = photo::open(args[1].as_ref()).unwrap().shrink(1600);
    let radius: f32 = args[2].parse().unwrap();
    let mut spots: Vec<Spot> = Vec::new();
    for at in &args[3..] {
        let (x, y) = at.split_once(',').unwrap();
        let centre = [x.parse().unwrap(), y.parse().unwrap()];
        let start = std::time::Instant::now();
        let from = find(&photo, centre, radius, &spots, 0).unwrap();
        println!("{centre:?} <- {from:?} {:?}", start.elapsed());
        spots.push(Spot { centre, radius, from });
    }
    let before = develop(&photo, &Params::default());
    let after = develop(&photo, &Params { spots, ..Params::default() });
    let mut sheet = image::RgbImage::new(before.width() * 2, before.height());
    image::imageops::replace(&mut sheet, &before, 0, 0);
    image::imageops::replace(&mut sheet, &after, before.width() as i64, 0);
    sheet.save(&args[0]).unwrap();
}
