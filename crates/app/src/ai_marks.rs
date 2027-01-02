//! Thanh nào AI đã kéo, kèm vị trí trước đó của nó.

use mau_phim_core::edits::Params;

use crate::params::{DETAIL, Slider};

/// Một thanh hết là của AI ngay khi người dùng kéo nó đi chỗ khác.
pub fn marks(before: &Params, suggested: &Params, now: &Params) -> Vec<(Slider, f32)> {
    let by_ai = |slider: &Slider| {
        let put = slider.get(suggested);
        put != slider.get(before) && slider.get(now) == put
    };
    let detail = DETAIL.into_iter();
    let mixed = (0..8).flat_map(|colour| (0..3).map(move |way| Slider::Mix(colour, way)));
    Slider::all().chain(detail).chain(mixed).filter(by_ai).map(|slider| (slider, slider.get(before))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_what_ai_moved() {
        let before = Params { exposure: 0.2, grain: 10.0, ..Params::default() };
        let suggested = Params { film: "astia".into(), exposure: 0.8, shadows: 30.0, grain: 10.0, ..Params::default() };
        // Mỗi dấu nhớ vị trí cũ của thanh.
        assert_eq!(marks(&before, &suggested, &suggested), [(Slider::Exposure, 0.2), (Slider::Shadows, 0.0)]);
        // Người dùng sửa một thanh: thanh đó hết là của AI, các thanh khác giữ nguyên.
        let touched = Params { exposure: 1.0, ..suggested.clone() };
        assert_eq!(marks(&before, &suggested, &touched), [(Slider::Shadows, 0.0)]);
        assert!(marks(&before, &suggested, &before).is_empty());
    }
}
