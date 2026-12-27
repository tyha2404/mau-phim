mod common;

use common::sample;
use mau_phim_core::{develop::develop, edits::Params, photo};

#[test]
fn jpeg_is_unchanged_without_edits() {
    let original = image::open(sample("m3.jpg")).unwrap().to_rgb8();
    let photo = photo::open(&sample("m3.jpg")).unwrap();
    let shown = develop(&photo, &Params::default());
    assert_eq!(shown.dimensions(), original.dimensions());
    let worst = shown.as_raw().iter().zip(original.as_raw()).map(|(a, b)| a.abs_diff(*b)).max();
    assert!(worst <= Some(1), "lệch tới {worst:?}/255");
}
