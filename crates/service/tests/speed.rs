//! Đo tốc độ, không phải test: `cargo test --release -p mau-phim-service --test speed -- --ignored --nocapture`

#[path = "../../core/tests/common/m3.rs"]
mod m3;

use std::{fs, path::PathBuf, time::Instant};

use mau_phim_core::export::{Output, Size};
use mau_phim_core::{
    areas::{Area, Near, Shape},
    crop::Crop,
    edits::Params,
    heal::Spot,
};
use mau_phim_service::{Detail, Item, Service};

fn timed<T>(what: &str, times: u32, mut run: impl FnMut(u32) -> T) {
    let mut spent: Vec<_> = (0..times)
        .map(|at| {
            let start = Instant::now();
            run(at);
            start.elapsed().as_secs_f64() * 1000.
        })
        .collect();
    spent.sort_by(f64::total_cmp);
    println!(
        "{what:<34} giữa {:>5.0} ms, chậm nhất {:>5.0} ms ({times} lần)",
        spent[spent.len() / 2],
        spent[spent.len() - 1]
    );
}

#[test]
#[ignore = "đo tốc độ, chạy tay bằng --release"]
fn speed() {
    let samples = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../samples"));
    let dir = tempfile::tempdir().unwrap();
    let copies: Vec<_> = (0..5)
        .map(|n| {
            let path = dir.path().join(format!("{n}.CR2"));
            fs::copy(samples.join("m3.CR2"), &path).expect("chạy scripts/fetch-sample.sh");
            path
        })
        .collect();
    let service = Service::default();
    let look = |at: u32| Params { film: "velvia".into(), exposure: at as f32 / 100., ..Params::default() };

    timed("Mở RAW tới lúc thấy ảnh", 5, |at| {
        let path = &copies[at as usize];
        service.open_photo(path).unwrap();
        service.pixels(path, &look(0), Detail::Preview).unwrap()
    });
    let path = &copies[4];
    timed("Kéo thanh, bản nháp", 100, |at| service.pixels(path, &look(at), Detail::Draft).unwrap());
    timed("Thả tay, bản chính xác", 20, |at| service.pixels(path, &look(at), Detail::Preview).unwrap());
    timed("Phóng 100%, đủ điểm ảnh", 20, |at| service.pixels(path, &look(at), Detail::Full).unwrap());
    timed("Xuất 24 MP", 5, |at| {
        let item = Item { path: path.clone(), params: Some(look(at)) };
        let job = service.export(vec![item], Output::default(), dir.path().into());
        while !service.export_status(job).unwrap().finished {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    });

    // Mọi phần của spec 004 cùng bật.
    let all = |at: u32| Params {
        noise: 50.0,
        sharpness: 40.0,
        clarity: 30.0,
        vignette: 20.0 + at as f32 / 10.0,
        mixer: [[10.0, 10.0, 0.0]; 8],
        crop: Crop { x: 0.05, y: 0.05, width: 0.9, height: 0.9, angle: 2.0, ..Crop::default() },
        ..look(at)
    };
    service.pixels(path, &all(0), Detail::Draft).unwrap();
    timed("Kéo thanh, mọi thứ bật", 100, |at| service.pixels(path, &all(at), Detail::Draft).unwrap());
    timed("Kéo khử nhiễu, bản nháp", 50, |at| {
        service.pixels(path, &Params { noise: at as f32 + 1.0, ..all(0) }, Detail::Draft).unwrap()
    });
    timed("Kéo góc nghiêng", 50, |at| {
        let crop = Crop { angle: at as f32 / 10.0, ..all(0).crop };
        service.pixels(path, &Params { crop, ..all(0) }, Detail::Frame).unwrap()
    });
    timed("Bản chính xác, mọi thứ bật", 10, |at| service.pixels(path, &all(at), Detail::Preview).unwrap());
    timed("Bản chính xác, đổi khử nhiễu", 5, |at| {
        service.pixels(path, &Params { noise: at as f32 + 1.0, ..all(0) }, Detail::Preview).unwrap()
    });
    timed("Xuất 24 MP, mọi thứ bật", 3, |at| {
        let item = Item { path: path.clone(), params: Some(all(at)) };
        let job = service.export(vec![item], Output::default(), dir.path().into());
        while !service.export_status(job).unwrap().finished {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    });
    timed("Xem nhanh ảnh RAW để so", 5, |_| service.glance(path, None).unwrap());

    // Ba vùng của spec 006, trên nền mọi thứ khác đang bật.
    let parts = |at: u32| {
        let round = |outside| Shape::Round { centre: [0.4, 0.3], radius: 0.2 + at as f32 / 1000., outside };
        let fade = Shape::Fade { from: [0.5, 0.1], to: [0.5, 0.4] };
        let area = |shape| Area { shape, exposure: 0.5, temperature: 20., saturation: 20., only: None };
        Params { areas: vec![area(round(false)), area(round(true)), area(fade)], ..all(1) }
    };
    timed("Kéo vùng, mọi thứ bật", 50, |at| service.pixels(path, &parts(at), Detail::Draft).unwrap());
    timed("Bản chính xác, ba vùng", 10, |at| service.pixels(path, &parts(at), Detail::Preview).unwrap());
    timed("Xuất 24 MP, ba vùng", 3, |at| {
        let item = Item { path: path.clone(), params: Some(parts(at)) };
        let job = service.export(vec![item], Output::default(), dir.path().into());
        while !service.export_status(job).unwrap().finished {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    });

    for size in [Size::Share, Size::Send] {
        timed(&format!("Xuất 24 MP, cỡ {size:?}"), 5, |_| {
            let item = Item { path: path.clone(), params: Some(Params::default()) };
            let job = service.export(vec![item], Output { size, info: true }, dir.path().into());
            while !service.export_status(job).unwrap().finished {
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            service.export_status(job).unwrap().files.iter().for_each(|file| {
                println!("{} KB", fs::metadata(file).unwrap().len() / 1000);
            });
        });
    }

    service.pixels(path, &Params::default(), Detail::Draft).unwrap();
    timed("Tự chỉnh", 20, |_| service.auto_tone(path, &Params::default()).unwrap());
    timed("Tự làm thẳng", 20, |_| service.auto_level(path, &Params::default()).unwrap());

    // Spec 009: 20 vết, trên ảnh chưa cắt và ảnh đã cắt.
    let spot = |at: u32| {
        let centre = [0.1 + at as f32 * 0.03, 0.2 + (at % 5) as f32 * 0.08];
        let from = service.find_patch(path, centre, 0.012, &[], 0).unwrap().unwrap();
        Spot { centre, radius: 0.012, from }
    };
    let spots: Vec<_> = (0..20).map(spot).collect();
    for (name, crop) in [("", Crop::default()), (", đã cắt", Crop { width: 0.9, ..Crop::default() })] {
        let with = |count: u32| Params { spots: spots[..count as usize].to_vec(), crop, ..Params::default() };
        timed(&format!("Thêm một vết, bản nháp{name}"), 20, |at| {
            service.pixels(path, &with(at + 1), Detail::Draft).unwrap()
        });
        timed(&format!("Kéo thanh, 20 vết{name}"), 50, |at| {
            service.pixels(path, &Params { exposure: at as f32 / 50., ..with(20) }, Detail::Draft).unwrap()
        });
        timed(&format!("Bản chính xác, 20 vết{name}"), 5, |at| {
            service.pixels(path, &with(20 - at), Detail::Preview).unwrap()
        });
    }

    // Spec 010: ba vùng, mỗi vùng theo một màu.
    let only = Some(Near { colour: service.colour_at(path, [0.7, 0.2], &Params::default()).unwrap(), spread: 40. });
    let fade = Shape::Fade { from: [0.0, 0.0], to: [0.0, 0.6] };
    let area = Area { shape: fade, exposure: 0.5, temperature: 20., saturation: 20., only };
    timed("Kéo thanh, ba vùng theo màu", 50, |at| {
        let params = Params { exposure: at as f32 / 50., areas: vec![area; 3], ..Params::default() };
        service.pixels(path, &params, Detail::Draft).unwrap()
    });
}

/// Dùng Thùng rác thật, rồi dọn đúng các file của nó. File là bản sao của ảnh RAW mẫu.
#[test]
#[ignore = "đo tốc độ, chạy tay bằng --release"]
fn bin_speed() {
    let sample = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../samples/m3.CR2"));
    let dir = tempfile::tempdir().unwrap();
    let names: Vec<_> = (0..100).map(|n| format!("mau-phim-speed-{}-{n}.CR2", std::process::id())).collect();
    let copy = |name: &String| {
        let path = dir.path().join(name);
        fs::copy(&sample, &path).expect("chạy scripts/fetch-sample.sh");
        path
    };
    let paths: Vec<_> = names.iter().map(copy).collect();
    timed("Dọn 100 ảnh RAW", 1, |_| {
        assert!(Service::default().bin(&paths).iter().all(|one| one.error.is_none()));
    });
    let system = PathBuf::from(std::env::var_os("HOME").unwrap()).join(".Trash");
    names.iter().for_each(|name| fs::remove_file(system.join(name)).unwrap());
}

#[test]
#[ignore = "đo tốc độ, chạy tay bằng --release"]
fn lens_speed() {
    let samples = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../samples"));
    let dir = tempfile::tempdir().unwrap();
    let raw = dir.path().join("1.CR2");
    m3::write_raw(&samples.join("m3.CR2"), &raw, &m3::Shot::default());
    let jpeg = dir.path().join("2.JPG");
    let image = image::open(samples.join("m3.jpg")).expect("chạy scripts/fetch-sample.sh").into_rgb8();
    m3::write(&jpeg, &image, &m3::Shot::default());
    for (kind, path) in [("RAW", &raw), ("JPEG", &jpeg)] {
        let service = Service::default();
        assert!(service.open_photo(path).unwrap().lens_fix.is_some());
        let look = |lens, at: u32| Params { lens, exposure: at as f32 / 100., ..Params::default() };
        timed(&format!("{kind}: bật sửa ống kính"), 8, |at| {
            service.pixels(path, &look(false, at), Detail::Preview).unwrap();
            let start = Instant::now();
            service.pixels(path, &look(true, at), Detail::Preview).unwrap();
            println!("    riêng lần bật {:.0} ms", start.elapsed().as_secs_f64() * 1000.);
        });
        timed(&format!("{kind}: kéo thanh khi đang bật"), 40, |at| {
            service.pixels(path, &look(true, at), Detail::Draft).unwrap()
        });
    }
}

#[test]
#[ignore = "đo tốc độ, chạy tay bằng --release"]
fn colour_speed() {
    let raw = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../samples/m3.CR2"));
    timed("Mở RAW", 8, |_| assert!(Service::default().open_photo(raw).unwrap().colours));
    let service = Service::default();
    service.open_photo(raw).unwrap();
    for soft in [true, false] {
        let look = |at: u32| Params { soft, exposure: at as f32 / 100., ..Params::default() };
        timed(&format!("nền dịu {soft}: kéo thanh"), 40, |at| {
            service.pixels(raw, &look(at), Detail::Draft).unwrap()
        });
        timed(&format!("nền dịu {soft}: bản chính xác"), 8, |at| {
            service.pixels(raw, &look(at), Detail::Preview).unwrap()
        });
    }
}

#[test]
#[ignore = "đo tốc độ, chạy tay bằng --release"]
fn survey_speed() {
    let samples = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../samples"));
    let service = Service::default();
    let paths: Vec<_> = service.list_folder(&samples).unwrap().into_iter().map(|photo| photo.path).collect();
    let count = paths.len();
    let start = Instant::now();
    let seen = service.survey(paths, &mau_phim_service::Survey::default()).unwrap();
    let mut verdicts: Vec<_> = mau_phim_core::best::judge(&seen).into_values().map(|v| format!("{v:?}")).collect();
    verdicts.sort();
    let kinds = verdicts.chunk_by(|a, b| a == b).map(|same| format!("{} {}", same.len(), same[0]));
    println!("{count} ảnh: {:.1} giây; {}", start.elapsed().as_secs_f64(), kinds.collect::<Vec<_>>().join(", "));
}
