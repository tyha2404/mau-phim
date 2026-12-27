//! Thông tin chụp bằng lời, để người mới hiểu vì sao ảnh nhiễu hay nhoè.

use mau_phim_core::{lang::tr, photo::Shot};

/// Từ mức này nhiễu của cảm biến thấy rõ.
const HIGH_ISO: u32 = 1600;
/// Cảm biến APS-C của Canon nhỏ hơn phim 35 mm chừng này lần, nên rung tay cũng lộ hơn.
const CROP: f32 = 1.6;

fn seconds(shutter: f32) -> String {
    let unit = tr("giây", "s");
    if shutter >= 0.3 {
        let text = format!("{shutter:.1}");
        let text = text.strip_suffix(".0").unwrap_or(&text).replace('.', tr(",", "."));
        return format!("{text} {unit}");
    }
    format!("1/{:.0} {unit}", 1.0 / shutter)
}

/// "1/80 giây · f/3.5 · ISO 5000 · 18 mm"; `None` khi máy không ghi gì.
pub fn facts(shot: &Shot) -> Option<String> {
    let plain = |v: f32| format!("{v:.1}").trim_end_matches(".0").to_owned();
    let parts = [
        shot.shutter.map(seconds),
        shot.aperture.map(|v| format!("f/{}", plain(v))),
        shot.iso.map(|iso| format!("ISO {iso}")),
        shot.focal.map(|v| format!("{} mm", plain(v))),
    ];
    let parts: Vec<_> = parts.into_iter().flatten().collect();
    (!parts.is_empty()).then(|| parts.join(" · "))
}

/// Điều đáng biết nhất về cách chụp ảnh này; không có gì đáng nói thì `None`.
pub fn advice(shot: &Shot) -> Option<&'static str> {
    // Không biết tiêu cự thì chỉ nhắc khi chậm tới mức tay ai cũng rung.
    let steady = shot.focal.map_or(1.0 / 30.0, |focal| 1.0 / (focal * CROP));
    let slow = shot.shutter.is_some_and(|shutter| shutter > steady * 1.05);
    let noisy = shot.iso.is_some_and(|iso| iso >= HIGH_ISO);
    match (slow, noisy) {
        (true, true) => Some(tr(
            "Chỗ chụp tối: ảnh dễ nhoè và nhiễu. Bấm Z để soi, rồi thử Khử nhiễu trong Nâng cao.",
            "It was dark: the photo may be blurry and noisy. Press Z to check, then try Noise reduction in More controls.",
        )),
        (true, false) => Some(tr(
            "Tốc độ chụp chậm nên ảnh dễ nhoè nếu cầm tay. Bấm Z để soi ở 100%.",
            "The shutter was slow, so a hand-held photo may be blurry. Press Z to check at 100%.",
        )),
        (false, true) => Some(tr(
            "ISO cao nên ảnh dễ nhiễu. Thử Khử nhiễu trong Nâng cao.",
            "The ISO was high, so the photo may be noisy. Try Noise reduction in More controls.",
        )),
        (false, false) => None,
    }
}

#[cfg(test)]
mod tests {
    use mau_phim_core::lang::{self, Lang};

    use super::*;

    #[test]
    fn explains_noise_and_blur() {
        let shot = Shot { shutter: Some(1.0 / 250.0), aperture: Some(3.5), iso: Some(200), focal: Some(18.0) };
        assert_eq!(facts(&shot).as_deref(), Some("1/250 giây · f/3.5 · ISO 200 · 18 mm"));
        assert_eq!(advice(&shot), None);
        assert!(advice(&Shot { iso: Some(1600), ..shot }).unwrap().contains("nhiễu"));
        // 1/60 giây đủ nhanh ở 18 mm nhưng chậm ở 55 mm.
        let slow = Shot { shutter: Some(1.0 / 60.0), ..shot };
        assert_eq!(advice(&slow), None);
        assert!(advice(&Shot { focal: Some(55.0), ..slow }).unwrap().contains("nhoè"));
        let dark = advice(&Shot { focal: Some(55.0), iso: Some(6400), ..slow }).unwrap();
        assert!(dark.contains("nhoè") && dark.contains("nhiễu"));

        // Máy không ghi gì thì không hiện dòng nào.
        assert_eq!((facts(&Shot::default()), advice(&Shot::default())), (None, None));
        let long = Shot { shutter: Some(2.0), ..Shot::default() };
        assert_eq!(facts(&long).as_deref(), Some("2 giây"));
        assert!(advice(&long).is_some());
        lang::use_lang(Lang::En);
        assert_eq!(
            facts(&Shot { shutter: Some(0.5), aperture: Some(8.0), ..Shot::default() }).as_deref(),
            Some("0.5 s · f/8")
        );
    }
}
