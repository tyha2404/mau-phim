//! Bảng so sánh 34 màu phim của 6 hãng để duyệt bằng mắt:
//! cargo run --release -p mau-phim-core --example contact_sheet -- <thư mục ra> <ảnh>...

use std::{env, error::Error, fs, path::PathBuf};

use mau_phim_core::{
    develop::{preview, to_jpeg},
    edits::Params,
    film::{Maker, by_maker},
    photo,
};

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args_os().skip(1).map(PathBuf::from);
    let out = args.next().ok_or("thiếu thư mục ra")?;
    fs::create_dir_all(&out)?;
    let mut page = String::from(
        "<!doctype html><html lang=vi><meta charset=utf-8><title>Màu phim</title><style>\
         body{margin:24px;background:#2b2b2b;color:#ddd;font:15px system-ui}\
         h2{font-weight:700;margin-top:32px}h3{font-weight:600;color:#ffd21f;margin:24px 0 12px}\
         div{display:grid;grid-template-columns:repeat(auto-fill,minmax(360px,1fr));gap:18px}\
         figure{margin:0}img{width:100%;display:block}figcaption{margin-top:6px}small{color:#aaa;display:block}</style>",
    );
    for (i, path) in args.enumerate() {
        let photo = photo::open(&path)?;
        page += &format!("<h2>{}</h2>", path.file_name().unwrap_or_default().to_string_lossy());
        let plain_file = format!("{i}-none.jpg");
        fs::write(out.join(&plain_file), to_jpeg(&preview(&photo, &Params::default(), 1200), 92)?)?;
        page += &format!(
            "<h3>Ảnh gốc</h3><div><figure><a href={plain_file}><img src={plain_file}></a>\
             <figcaption>Không phim<small>Ảnh gốc sau khi đọc</small></figcaption></figure></div>"
        );
        for maker in Maker::ALL {
            page += &format!("<h3>{}</h3><div>", maker.name());
            for film in by_maker(maker) {
                let params = Params { film: film.id.into(), ..Params::default() };
                let file = format!("{i}-{}.jpg", film.id);
                fs::write(out.join(&file), to_jpeg(&preview(&photo, &params, 1200), 92)?)?;
                page += &format!(
                    "<figure><a href={file}><img src={file}></a><figcaption>{}<small>{}</small></figcaption></figure>",
                    film.title(),
                    film.description.vi
                );
            }
            page += "</div>";
        }
    }
    fs::write(out.join("index.html"), page)?;
    println!("{}", out.join("index.html").display());
    Ok(())
}
