//! Bản chỉnh của một ảnh: thông số và giới hạn của chúng.

use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::{
    Error, Result,
    areas::{self, Area},
    crop::Crop,
    curves::Curves,
    heal::{self, Spot},
    photo,
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub film: String,
    pub strength: f32,
    pub exposure: f32,
    pub contrast: f32,
    pub highlights: f32,
    pub shadows: f32,
    pub temperature: f32,
    pub tint: f32,
    pub saturation: f32,
    pub grain: f32,
    // Có từ bản chỉnh số 2; chỉ ghi khi khác mặc định, để app cũ vẫn mở được ảnh không dùng tới.
    #[serde(skip_serializing_if = "is_zero")]
    pub noise: f32,
    #[serde(skip_serializing_if = "is_zero")]
    pub sharpness: f32,
    #[serde(skip_serializing_if = "is_zero")]
    pub clarity: f32,
    /// Dương là tối dần ra góc.
    #[serde(skip_serializing_if = "is_zero")]
    pub vignette: f32,
    /// Sửa ống kính theo tiêu cự của chính ảnh. Có từ bản chỉnh số 6.
    #[serde(skip_serializing_if = "is_off")]
    pub lens: bool,
    /// Nền dịu của app thay cho màu như máy ảnh, chỉ có tác dụng với RAW. Có từ bản chỉnh số 7.
    #[serde(skip_serializing_if = "is_off")]
    pub soft: bool,
    #[serde(skip_serializing_if = "is_unmixed")]
    pub mixer: Mixer,
    #[serde(skip_serializing_if = "Curves::is_none")]
    pub curves: Curves,
    #[serde(skip_serializing_if = "Crop::is_none")]
    pub crop: Crop,
    /// Có từ bản chỉnh số 3.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub areas: Vec<Area>,
    /// Có từ bản chỉnh số 4.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub spots: Vec<Spot>,
}

/// Mỗi màu trong `film::MIXED`: đổi sắc, độ đậm, độ sáng, đều −100..100.
pub type Mixer = [[f32; 3]; 8];

fn is_zero(v: &f32) -> bool {
    *v == 0.0
}

fn is_off(v: &bool) -> bool {
    !v
}

fn is_unmixed(mixer: &Mixer) -> bool {
    *mixer == Mixer::default()
}

impl Default for Params {
    fn default() -> Self {
        Self {
            film: "none".into(),
            strength: 100.0,
            exposure: 0.0,
            contrast: 0.0,
            highlights: 0.0,
            shadows: 0.0,
            temperature: 0.0,
            tint: 0.0,
            saturation: 0.0,
            grain: 0.0,
            noise: 0.0,
            sharpness: 0.0,
            clarity: 0.0,
            vignette: 0.0,
            lens: false,
            soft: false,
            mixer: Mixer::default(),
            curves: Curves::default(),
            crop: Crop::default(),
            areas: Vec::new(),
            spots: Vec::new(),
        }
    }
}

impl Params {
    /// Số ngoài giới hạn về giới hạn gần nhất, NaN về mặc định.
    pub fn in_range(self) -> Self {
        let keep = |v: f32, low: f32, high: f32, default: f32| if v.is_nan() { default } else { v.clamp(low, high) };
        let both = |v: f32| keep(v, -100.0, 100.0, 0.0);
        Self {
            film: self.film,
            strength: keep(self.strength, 0.0, 100.0, 100.0),
            exposure: keep(self.exposure, -3.0, 3.0, 0.0),
            contrast: both(self.contrast),
            highlights: both(self.highlights),
            shadows: both(self.shadows),
            temperature: both(self.temperature),
            tint: both(self.tint),
            saturation: both(self.saturation),
            grain: keep(self.grain, 0.0, 100.0, 0.0),
            noise: keep(self.noise, 0.0, 100.0, 0.0),
            sharpness: keep(self.sharpness, 0.0, 100.0, 0.0),
            clarity: both(self.clarity),
            vignette: both(self.vignette),
            lens: self.lens,
            soft: self.soft,
            mixer: self.mixer.map(|colour| colour.map(both)),
            curves: self.curves.in_range(),
            crop: self.crop.in_range(),
            areas: areas::in_range(self.areas),
            spots: heal::in_range(self.spots),
        }
    }

    /// Kiểu chỉnh `look` trên ảnh này: khung cắt, các vùng, các vết và nền màu là của riêng từng ảnh nên giữ nguyên.
    pub fn with_look(&self, look: &Params) -> Self {
        Self { crop: self.crop, areas: self.areas.clone(), spots: self.spots.clone(), soft: self.soft, ..look.clone() }
    }

    /// Ảnh gốc để so sánh: cùng khung cắt và nền màu, chưa chỉnh gì khác.
    pub fn untouched(&self) -> Self {
        Self { crop: self.crop, soft: self.soft, ..Self::default() }
    }

    /// Mọi chỉnh màu AI được đặt; khung cắt, ống kính, nền màu, các vùng và vết giữ nguyên.
    pub fn with_suggested(&self, ai: &Params) -> Self {
        Self {
            noise: ai.noise,
            sharpness: ai.sharpness,
            clarity: ai.clarity,
            vignette: ai.vignette,
            mixer: ai.mixer,
            curves: ai.curves.clone(),
            ..self.with_first_fields(ai)
        }
    }

    /// Màu phim và chín thanh mà app đời đầu (bản chỉnh số 1) đã biết.
    fn with_first_fields(&self, ai: &Params) -> Self {
        Self {
            film: ai.film.clone(),
            strength: ai.strength,
            exposure: ai.exposure,
            contrast: ai.contrast,
            highlights: ai.highlights,
            shadows: ai.shadows,
            temperature: ai.temperature,
            tint: ai.tint,
            saturation: ai.saturation,
            grain: ai.grain,
            ..self.clone()
        }
    }
}

/// Đề xuất gần nhất của AI, giữ lại để biết người dùng đã sửa gì.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Suggestion {
    pub params: Params,
    /// Thông số ngay trước khi áp đề xuất, để cho thấy AI đã kéo thanh nào từ đâu.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<Params>,
    pub reason: String,
    #[serde(default)]
    pub wish: String,
    #[serde(default)]
    pub at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Edit {
    #[serde(default = "version")]
    pub version: u32,
    pub params: Params,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ai: Option<Suggestion>,
}

pub const VERSION: u32 = 7;

/// File không ghi số phiên bản là của app đầu tiên.
fn version() -> u32 {
    1
}

/// Nơi lưu bản chỉnh của một ảnh, ngay cạnh ảnh.
pub fn file_for(photo: &Path) -> PathBuf {
    let name = photo.file_name().unwrap_or_default().to_string_lossy();
    photo.with_file_name(".mauphim").join(format!("{name}.json"))
}

/// Bản chỉnh đã lưu, nếu có. File hỏng thì coi như chưa chỉnh.
pub fn load(photo: &Path) -> Result<Option<Edit>> {
    let text = match fs::read_to_string(file_for(photo)) {
        Ok(text) => text,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else { return Ok(None) };
    if value["version"].as_u64().is_some_and(|v| v > VERSION as u64) {
        return Err(Error::NewerVersion);
    }
    let edit = serde_json::from_value::<Edit>(value).ok();
    Ok(edit.map(|edit| {
        let old = edit.version < 7;
        based(photo, Edit { params: edit.params.in_range(), ..edit }, |soft| soft || old)
    }))
}

/// Đặt nền màu cho mọi thông số trong bản chỉnh. JPEG không có nền để chọn.
fn based(photo: &Path, mut edit: Edit, soft: impl Fn(bool) -> bool) -> Edit {
    let raw = photo::is_raw(photo);
    let ai = edit.ai.iter_mut().flat_map(|ai| std::iter::once(&mut ai.params).chain(&mut ai.before));
    std::iter::once(&mut edit.params).chain(ai).for_each(|params| params.soft = raw && soft(params.soft));
    edit
}

/// Số nhỏ nhất mà app biết số đó giữ được mọi thứ trong bản chỉnh.
fn needed(edit: &Edit) -> u32 {
    let of = |params: &Params| match params {
        _ if params.lens => 6,
        _ if params.areas.iter().any(|area| area.only.is_some()) => 5,
        _ if !params.spots.is_empty() => 4,
        _ if !params.areas.is_empty() => 3,
        _ if *params != Params::default().with_first_fields(params) => 2,
        _ => 1,
    };
    let ai = edit.ai.iter().flat_map(|ai| std::iter::once(&ai.params).chain(&ai.before));
    std::iter::once(&edit.params).chain(ai).map(of).max().unwrap_or(1)
}

/// Ghi file tạm rồi đổi tên, nên ghi hỏng giữa chừng vẫn còn bản cũ.
pub fn save(photo: &Path, edit: &Edit) -> Result<()> {
    if let Err(Error::NewerVersion) = load(photo) {
        return Err(Error::NewerVersion);
    }
    let file = file_for(photo);
    // App cũ từ chối file có số lớn hơn, nên chỉ dùng số mới khi có thứ mà nó sẽ làm mất.
    // Bản chỉnh của RAW luôn cần số 7: app cũ chỉ biết nền dịu, và sẽ làm mất lựa chọn.
    let edit = based(photo, edit.clone(), |soft| soft);
    let edit = Edit { version: if photo::is_raw(photo) { 7 } else { needed(&edit) }, ..edit };
    let text = serde_json::to_vec_pretty(&edit).map_err(|e| Error::Other(e.to_string()))?;
    fs::create_dir_all(file.parent().unwrap_or(photo))?;
    let part = file.with_extension("json.part");
    let written = fs::write(&part, text).and_then(|()| fs::rename(&part, &file));
    if written.is_err() {
        let _ = fs::remove_file(&part);
    }
    Ok(written?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn params_are_kept_in_range() {
        let missing: Params = serde_json::from_str(r#"{"exposure": 9, "shadows": -500, "grain": -1}"#).unwrap();
        let kept = missing.in_range();
        assert_eq!((kept.exposure, kept.shadows, kept.grain), (3.0, -100.0, 0.0));
        assert_eq!((kept.film.as_str(), kept.strength), ("none", 100.0));
        let odd = Params { strength: f32::NAN, exposure: f32::NAN, contrast: 101.0, tint: 12.5, ..Params::default() }
            .in_range();
        assert_eq!((odd.strength, odd.exposure, odd.contrast, odd.tint), (100.0, 0.0, 100.0, 12.5));
        let high =
            Params { strength: 200.0, highlights: 200.0, temperature: 200.0, saturation: -200.0, ..Params::default() }
                .in_range();
        assert_eq!((high.strength, high.highlights, high.temperature, high.saturation), (100.0, 100.0, 100.0, -100.0));
    }

    #[test]
    fn lens_needs_a_new_number() {
        use crate::looks::Look;

        let on = Params { lens: true, ..Params::default() };
        let edit = |params: &Params| Edit { version: 1, params: params.clone(), ai: None };
        assert_eq!((needed(&edit(&on)), needed(&edit(&Params::default()))), (6, 1));
        let asked = Suggestion {
            params: Params::default(),
            before: Some(on.clone()),
            reason: String::new(),
            wish: String::new(),
            at: String::new(),
        };
        assert_eq!(needed(&Edit { ai: Some(asked), ..edit(&Params::default()) }), 6);
        assert!(!serde_json::to_string(&Params::default()).unwrap().contains("lens"));

        let dir = std::env::temp_dir().join(format!("mau-phim-lens-{}", std::process::id()));
        let photo = dir.join("IMG_1.JPG");
        save(&photo, &edit(&on)).unwrap();
        assert!(load(&photo).unwrap().unwrap().params.lens);
        for (params, number) in [(&on, 3), (&Params::default(), 2)] {
            let file = dir.join("look.mauphim");
            crate::looks::write(&file, &Look::new("Nhà cửa", params).unwrap()).unwrap();
            let text: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
            assert_eq!(text["version"], number);
            assert_eq!(crate::looks::read(&file).unwrap().params.lens, params.lens);
        }
        fs::remove_dir_all(&dir).unwrap();

        // Kiểu chỉnh mang lựa chọn này theo; AI thì không đụng tới.
        assert!(Params::default().with_look(&on).lens && on.with_suggested(&Params::default()).lens);
    }

    #[test]
    fn old_raw_edits_keep_the_soft_base() {
        let dir = std::env::temp_dir().join(format!("mau-phim-soft-{}", std::process::id()));
        let (raw, jpeg) = (dir.join("IMG_1.CR2"), dir.join("IMG_2.JPG"));
        let number = |photo: &Path| {
            serde_json::from_slice::<serde_json::Value>(&fs::read(file_for(photo)).unwrap()).unwrap()["version"].clone()
        };
        fs::create_dir_all(file_for(&raw).parent().unwrap()).unwrap();
        let old = r#"{"version": 2, "params": {"film": "velvia"}, "ai": {"params": {}, "before": {}, "reason": ""}}"#;
        for photo in [&raw, &jpeg] {
            fs::write(file_for(photo), old).unwrap();
        }
        // Bản cũ: RAW giữ nền dịu, kể cả trong đề xuất AI; JPEG thì như trước.
        let edit = load(&raw).unwrap().unwrap();
        let ai = edit.ai.clone().unwrap();
        assert!(edit.params.soft && ai.params.soft && ai.before.unwrap().soft);
        assert!(!load(&jpeg).unwrap().unwrap().params.soft);

        // Ghi lại: lựa chọn nào cũng còn, và app cũ không mở được bản chỉnh của RAW.
        for soft in [true, false] {
            let params = Params { soft, ..edit.params.clone() };
            save(&raw, &Edit { params: params.clone(), ai: None, ..edit.clone() }).unwrap();
            assert_eq!((load(&raw).unwrap().unwrap().params, number(&raw)), (params.clone(), 7.into()));
            save(&jpeg, &Edit { params, ai: None, ..edit.clone() }).unwrap();
            assert_eq!((load(&jpeg).unwrap().unwrap().params.soft, number(&jpeg)), (false, 1.into()));
        }
        fs::remove_dir_all(&dir).unwrap();

        // EC7: nền thuộc về từng ảnh, nên kiểu chỉnh và AI không đổi nó.
        let (soft, plain) = (Params { soft: true, ..Params::default() }, Params::default());
        assert!(soft.with_look(&plain).soft && !plain.with_look(&soft).soft);
        assert!(soft.with_suggested(&plain).soft);
        assert!(!crate::looks::Look::new("Nhà", &soft).unwrap().params.soft);
    }
}
