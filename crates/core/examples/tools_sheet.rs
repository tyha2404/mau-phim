//! Xem bằng mắt các phần chỉnh nâng cao trên một ảnh: `cargo run --release --example tools_sheet -- <ảnh> <thư mục>`

use std::{env, path::Path};

use mau_phim_core::{
    crop::Crop,
    develop::{develop, shrink},
    edits::{Mixer, Params},
    photo,
};

fn main() {
    let args: Vec<_> = env::args().collect();
    let photo = photo::open(Path::new(&args[1])).expect("không đọc được ảnh");
    let mut mixer = Mixer::default();
    mixer[1] = [0.0, -80.0, 0.0];
    mixer[0] = [60.0, 0.0, 0.0];
    let plain = Params::default();
    let close = Crop { x: 0.4, y: 0.35, width: 0.12, height: 0.12, ..Crop::default() };
    for (name, params) in [
        ("goc", plain.clone()),
        ("ro", Params { clarity: 60.0, ..plain.clone() }),
        ("diu", Params { clarity: -60.0, ..plain.clone() }),
        ("mau", Params { mixer, ..plain.clone() }),
        ("goc-toi", Params { vignette: 60.0, ..plain.clone() }),
        ("gan", Params { crop: close, exposure: 1.0, ..plain.clone() }),
        ("gan-net", Params { crop: close, exposure: 1.0, sharpness: 60.0, ..plain.clone() }),
        ("gan-sach", Params { crop: close, exposure: 1.0, noise: 60.0, ..plain.clone() }),
        ("gan-sach-net", Params { crop: close, exposure: 1.0, noise: 60.0, sharpness: 60.0, ..plain }),
    ] {
        let made = shrink(&develop(&photo, &params), 720);
        made.save(Path::new(&args[2]).join(format!("{name}.jpg"))).expect("không ghi được");
    }
}
