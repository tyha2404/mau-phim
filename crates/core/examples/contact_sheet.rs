//! Bảng so sánh màu phim để duyệt bằng mắt:
//! cargo run --release -p mau-phim-core --example contact_sheet -- <thư mục ra> <ảnh>...

use std::{env, error::Error, fs, path::PathBuf};

use mau_phim_core::{
    develop::{preview, to_jpeg},
    edits::Params,
    film::FILMS,
    photo,
};

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args_os().skip(1).map(PathBuf::from);
    let out = args.next().ok_or("thiếu thư mục ra")?;
    fs::create_dir_all(&out)?;
    let mut page = String::from(
        "<!doctype html><html lang=vi><meta charset=utf-8><title>Màu phim</title><style>\
         body{margin:24px;background:#2b2b2b;color:#ddd;font:15px system-ui}h2{font-weight:600}\
         div{display:grid;grid-template-columns:repeat(auto-fill,minmax(440px,1fr));gap:20px}\
         figure{margin:0}img{width:100%;display:block}figcaption{margin-top:6px}small{color:#aaa;display:block}</style>",
    );
    for (i, path) in args.enumerate() {
        let photo = photo::open(&path)?;
        page += &format!("<h2>{}</h2><div>", path.file_name().unwrap_or_default().to_string_lossy());
        let plain = ("none", "Không phim", "Ảnh gốc sau khi đọc");
        for (id, name, description) in
            std::iter::once(plain).chain(FILMS.iter().map(|f| (f.id, f.name, f.description.vi)))
        {
            let params = Params { film: id.into(), ..Params::default() };
            let file = format!("{i}-{id}.jpg");
            fs::write(out.join(&file), to_jpeg(&preview(&photo, &params, 1600), 92)?)?;
            page += &format!(
                "<figure><a href={file}><img src={file}></a><figcaption>{name}<small>{description}</small></figcaption></figure>"
            );
        }
        page += "</div>";
    }
    fs::write(out.join("index.html"), page)?;
    println!("{}", out.join("index.html").display());
    Ok(())
}
