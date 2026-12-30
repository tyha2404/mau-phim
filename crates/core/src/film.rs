//! Ba mươi tư màu phim của sáu hãng máy ảnh, tự dựng theo mắt nhìn. Đây là bản xấp xỉ, không phải dữ liệu của các hãng.

use crate::{
    develop::{decode, encode},
    edits::Mixer,
    lang::{Both, both},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Maker {
    #[default]
    Fujifilm,
    Ricoh,
    Leica,
    Nikon,
    Sony,
    Canon,
}

impl Maker {
    pub const ALL: [Maker; 6] = [Self::Fujifilm, Self::Ricoh, Self::Leica, Self::Nikon, Self::Sony, Self::Canon];

    pub fn id(self) -> &'static str {
        match self {
            Self::Fujifilm => "fujifilm",
            Self::Ricoh => "ricoh",
            Self::Leica => "leica",
            Self::Nikon => "nikon",
            Self::Sony => "sony",
            Self::Canon => "canon",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Fujifilm => "Fujifilm",
            Self::Ricoh => "Ricoh GR",
            Self::Leica => "Leica",
            Self::Nikon => "Nikon",
            Self::Sony => "Sony",
            Self::Canon => "Canon",
        }
    }
}

pub struct Film {
    pub id: &'static str,
    pub maker: Maker,
    pub name: &'static str,
    pub description: Both,
    /// Đường cong sáng qua các mức 0, ¼, ½, ¾, 1.
    curve: [f32; 5],
    tone: Tone,
}

enum Tone {
    Colour(Colours),
    /// Trọng số đỏ, lục, lam khi đổi sang đen trắng.
    Mono([f32; 3]),
}

struct Colours {
    /// Độ đậm chung.
    chroma: f32,
    /// Phim rực thì giữ lại, 0..1: (da không bị đỏ gắt, trời xanh thẫm không bị bệt).
    spare: (f32, f32),
    /// Màu đậm thì tối đi, như thuốc nhuộm trên phim.
    density: f32,
    /// Theo `HUES`: (xoay sắc tính bằng độ, nhân độ đậm, cộng độ sáng).
    bands: [(f32, f32, f32); 8],
    /// Màu pha vào vùng tối và vùng sáng, theo trục a (lục–hồng) và b (lam–vàng) của OKLab.
    shadows: (f32, f32),
    highlights: (f32, f32),
}

/// Tâm các dải sắc trong OKLCh: hồng, đỏ, cam (da), vàng, lục, lục lam, lam, tím.
const HUES: [f32; 8] = [0.0, 28.0, 58.0, 100.0, 140.0, 195.0, 255.0, 310.0];
const SAME: (f32, f32, f32) = (0.0, 1.0, 0.0);
/// Mỗi dải thuộc về da và trời tới mức nào, theo `Colours::spare`.
const SPARED: [(f32, f32, f32); 8] = [
    (1.0, 0.0, 0.0),
    (1.0, 0.0, 0.0),
    (1.0, 0.0, 0.0),
    (0.0, 0.0, 0.0),
    (0.0, 0.0, 0.0),
    (0.0, 0.3, 0.0),
    (0.0, 1.0, 0.0),
    (0.3, 0.3, 0.0),
];

pub static FILMS: [Film; 34] = [
    Film {
        id: "provia",
        maker: Maker::Fujifilm,
        name: "Provia",
        description: both("Trung thực, trong trẻo, hợp mọi ảnh", "True to life and clear, good for any photo"),
        curve: [0.0, 0.22, 0.51, 0.79, 1.0],
        tone: Tone::Colour(Colours {
            chroma: 1.08,
            spare: (0.0, 0.0),
            density: 0.02,
            bands: [SAME, SAME, SAME, SAME, (0.0, 1.03, 0.0), SAME, (0.0, 1.06, -0.005), SAME],
            shadows: (0.0, 0.0),
            highlights: (0.0, 0.0),
        }),
    },
    Film {
        id: "velvia",
        maker: Maker::Fujifilm,
        name: "Velvia",
        description: both("Rực rỡ, tương phản mạnh, hợp phong cảnh", "Vivid with strong contrast, good for landscapes"),
        curve: [0.0, 0.185, 0.5, 0.815, 1.0],
        tone: Tone::Colour(Colours {
            chroma: 1.32,
            spare: (1.0, 0.35),
            density: 0.09,
            bands: [
                (0.0, 1.05, 0.0),
                (0.0, 1.06, -0.01),
                (0.0, 0.95, 0.0),
                (0.0, 1.05, 0.0),
                (3.0, 1.12, -0.01),
                (0.0, 1.08, 0.0),
                (2.0, 1.12, -0.02),
                (0.0, 1.08, 0.0),
            ],
            shadows: (0.0, -0.002),
            highlights: (0.0, 0.0),
        }),
    },
    Film {
        id: "astia",
        maker: Maker::Fujifilm,
        name: "Astia",
        description: both("Mềm mại, da mịn, hợp chân dung", "Soft with smooth skin, good for portraits"),
        curve: [0.008, 0.25, 0.535, 0.79, 0.998],
        tone: Tone::Colour(Colours {
            chroma: 1.07,
            spare: (0.0, 0.0),
            density: 0.0,
            bands: [
                (0.0, 1.02, 0.0),
                (0.0, 1.0, 0.005),
                (-2.0, 0.92, 0.012),
                SAME,
                (0.0, 1.08, 0.0),
                (0.0, 1.05, 0.0),
                (0.0, 1.08, 0.0),
                SAME,
            ],
            shadows: (0.001, 0.0),
            highlights: (0.001, 0.001),
        }),
    },
    Film {
        id: "classic-chrome",
        maker: Maker::Fujifilm,
        name: "Classic Chrome",
        description: both("Trầm, ít màu, chất phóng sự", "Muted, less colour, a documentary feel"),
        curve: [0.0, 0.215, 0.475, 0.745, 0.975],
        tone: Tone::Colour(Colours {
            chroma: 0.8,
            spare: (0.0, 0.0),
            density: 0.06,
            bands: [
                (0.0, 0.9, 0.0),
                (3.0, 1.0, -0.005),
                (0.0, 0.88, 0.0),
                (-6.0, 0.8, 0.0),
                (-9.0, 0.66, -0.01),
                (0.0, 0.88, 0.0),
                (-9.0, 0.95, -0.03),
                (0.0, 0.85, 0.0),
            ],
            shadows: (0.0, -0.002),
            highlights: (0.0, 0.002),
        }),
    },
    Film {
        id: "classic-neg",
        maker: Maker::Fujifilm,
        name: "Classic Negative",
        description: both(
            "Hoài cổ như phim âm bản, tối ngả lục lam, sáng ngả ấm",
            "Nostalgic like negative film: teal shadows, warm highlights",
        ),
        curve: [0.018, 0.2, 0.49, 0.79, 0.988],
        tone: Tone::Colour(Colours {
            chroma: 0.9,
            spare: (0.0, 0.0),
            density: 0.05,
            bands: [
                (0.0, 1.05, 0.0),
                (-4.0, 1.12, -0.01),
                (-2.0, 0.92, 0.0),
                (-5.0, 0.82, 0.0),
                (14.0, 0.72, -0.03),
                (0.0, 0.85, -0.01),
                (-14.0, 0.8, -0.01),
                (0.0, 0.85, 0.0),
            ],
            shadows: (-0.014, -0.004),
            highlights: (0.003, 0.012),
        }),
    },
    Film {
        id: "pro-neg-std",
        maker: Maker::Fujifilm,
        name: "Pro Neg Std",
        description: both("Dịu, sắc độ da êm, hợp ánh sáng trong phòng", "Gentle skin tones, good for indoor light"),
        curve: [0.014, 0.25, 0.51, 0.76, 0.985],
        tone: Tone::Colour(Colours {
            chroma: 0.86,
            spare: (0.0, 0.0),
            density: 0.0,
            bands: [SAME, (0.0, 0.96, 0.0), (0.0, 0.92, 0.005), SAME, (2.0, 0.92, 0.0), SAME, (0.0, 0.94, 0.0), SAME],
            shadows: (0.0, 0.0),
            highlights: (0.0, 0.001),
        }),
    },
    Film {
        id: "eterna",
        maker: Maker::Fujifilm,
        name: "Eterna",
        description: both("Chất điện ảnh, nhạt màu, tương phản thấp", "Cinematic, pale colour, low contrast"),
        curve: [0.045, 0.27, 0.49, 0.7, 0.93],
        tone: Tone::Colour(Colours {
            chroma: 0.68,
            spare: (0.0, 0.0),
            density: 0.0,
            bands: [SAME, SAME, SAME, (0.0, 0.92, 0.0), (6.0, 0.88, 0.0), SAME, (-4.0, 0.95, 0.0), SAME],
            shadows: (-0.003, -0.005),
            highlights: (0.0, 0.001),
        }),
    },
    Film {
        id: "nostalgic-neg",
        maker: Maker::Fujifilm,
        name: "Nostalgic Negative",
        description: both("Ấm, vùng sáng ngả hổ phách như ảnh album cũ", "Warm, amber highlights like an old album"),
        curve: [0.012, 0.235, 0.52, 0.785, 0.99],
        tone: Tone::Colour(Colours {
            chroma: 0.98,
            spare: (0.0, 0.0),
            density: 0.03,
            bands: [
                SAME,
                (3.0, 1.05, 0.0),
                (2.0, 1.0, 0.0),
                (-6.0, 1.05, 0.0),
                (-6.0, 0.82, 0.0),
                (0.0, 0.85, 0.0),
                (-7.0, 0.76, 0.0),
                (0.0, 0.9, 0.0),
            ],
            shadows: (0.004, 0.006),
            highlights: (0.006, 0.03),
        }),
    },
    Film {
        id: "acros",
        maker: Maker::Fujifilm,
        name: "Acros",
        description: both("Đen trắng, chuyển sắc mịn, đen sâu", "Black and white, smooth tones, deep blacks"),
        curve: [0.0, 0.2, 0.5, 0.8, 1.0],
        tone: Tone::Mono([0.3, 0.56, 0.14]),
    },
    // Ricoh GR (Image Control)
    Film {
        id: "ricoh-positive",
        maker: Maker::Ricoh,
        name: "Positive Film",
        description: both(
            "Tương phản sâu, đỏ và lam đậm, chất ảnh đường phố",
            "Deep contrast with rich reds and blues, a street-photo feel",
        ),
        curve: [0.0, 0.17, 0.475, 0.805, 0.99],
        tone: Tone::Colour(Colours {
            chroma: 1.1,
            spare: (0.75, 0.25),
            density: 0.07,
            bands: [
                (0.0, 1.04, 0.0),
                (2.0, 1.12, -0.01),
                (0.0, 0.96, 0.0),
                (-3.0, 0.94, 0.0),
                (-4.0, 0.92, -0.01),
                (0.0, 1.02, 0.0),
                (-3.0, 1.12, -0.02),
                (0.0, 1.04, 0.0),
            ],
            shadows: (-0.001, -0.012),
            highlights: (0.003, 0.008),
        }),
    },
    Film {
        id: "ricoh-negative",
        maker: Maker::Ricoh,
        name: "Negative Film",
        description: both(
            "Êm dịu, vùng tối nâng nhẹ và ấm áp cho đời thường",
            "Gentle with lifted shadows and mild warmth for everyday scenes",
        ),
        curve: [0.03, 0.265, 0.5, 0.75, 0.975],
        tone: Tone::Colour(Colours {
            chroma: 0.88,
            spare: (0.0, 0.0),
            density: 0.02,
            bands: [
                SAME,
                (1.0, 0.96, 0.0),
                (0.0, 0.94, 0.008),
                (-2.0, 0.96, 0.0),
                (2.0, 0.90, 0.0),
                SAME,
                (-3.0, 0.94, 0.0),
                SAME,
            ],
            shadows: (-0.001, 0.008),
            highlights: (0.0, 0.019),
        }),
    },
    Film {
        id: "ricoh-bleach",
        maker: Maker::Ricoh,
        name: "Bleach Bypass",
        description: both(
            "Bạc màu, tương phản gắt và bóng tối lạnh gai góc",
            "Faded colour, gritty contrast and cool metallic shadows",
        ),
        curve: [0.005, 0.175, 0.49, 0.82, 0.99],
        tone: Tone::Colour(Colours {
            chroma: 0.52,
            spare: (0.0, 0.0),
            density: 0.08,
            bands: [
                (0.0, 0.92, 0.0),
                (2.0, 0.98, -0.01),
                (0.0, 0.95, 0.0),
                (-4.0, 0.88, 0.0),
                (-6.0, 0.82, -0.015),
                (0.0, 0.92, 0.0),
                (-4.0, 0.96, -0.02),
                (0.0, 0.90, 0.0),
            ],
            shadows: (-0.003, -0.009),
            highlights: (0.0, 0.002),
        }),
    },
    Film {
        id: "ricoh-cross",
        maker: Maker::Ricoh,
        name: "Cross Process",
        description: both(
            "Pha màu tráng chéo: tối ngả lam lục, sáng ngả vàng nắng",
            "Cross-processed tint: cyan-green shadows and sunny yellow highlights",
        ),
        curve: [0.01, 0.20, 0.505, 0.805, 0.992],
        tone: Tone::Colour(Colours {
            chroma: 1.08,
            spare: (0.55, 0.2),
            density: 0.04,
            bands: [
                (0.0, 1.04, 0.0),
                (-3.0, 1.06, 0.0),
                (0.0, 0.95, 0.0),
                (-5.0, 1.08, 0.005),
                (10.0, 0.96, -0.01),
                (4.0, 1.04, 0.0),
                (-10.0, 0.94, -0.01),
                (0.0, 0.96, 0.0),
            ],
            shadows: (-0.016, -0.006),
            highlights: (0.003, 0.028),
        }),
    },
    Film {
        id: "ricoh-bw",
        maker: Maker::Ricoh,
        name: "High-Contrast B&W",
        description: both(
            "Đen trắng gắt, đen đặc và trắng sáng kiểu đường phố",
            "Punchy black and white with crushed blacks and crisp whites",
        ),
        curve: [0.0, 0.14, 0.49, 0.84, 1.0],
        tone: Tone::Mono([0.32, 0.56, 0.12]),
    },
    // Leica (Leica Looks)
    Film {
        id: "leica-classic",
        maker: Maker::Leica,
        name: "Classic",
        description: both(
            "Trầm ấm, tương phản vừa và chuyển sáng cổ điển",
            "Subtle warmth, balanced contrast and classic tonal roll-off",
        ),
        curve: [0.01, 0.21, 0.475, 0.755, 0.982],
        tone: Tone::Colour(Colours {
            chroma: 0.92,
            spare: (0.0, 0.0),
            density: 0.04,
            bands: [
                (0.0, 0.96, 0.0),
                (2.0, 1.02, -0.005),
                (1.0, 0.95, 0.004),
                (-4.0, 0.94, 0.0),
                (-5.0, 0.86, -0.008),
                (0.0, 0.92, 0.0),
                (-5.0, 0.92, -0.015),
                (0.0, 0.92, 0.0),
            ],
            shadows: (0.004, 0.009),
            highlights: (0.003, 0.014),
        }),
    },
    Film {
        id: "leica-contemporary",
        maker: Maker::Leica,
        name: "Contemporary",
        description: both(
            "Trong trẻo, da ấm nhẹ trên nền bóng tối hơi mát",
            "Clean and modern: warm skin tones over slightly cool shadows",
        ),
        curve: [0.004, 0.212, 0.53, 0.83, 0.998],
        tone: Tone::Colour(Colours {
            chroma: 1.02,
            spare: (0.3, 0.15),
            density: 0.03,
            bands: [
                SAME,
                (1.0, 1.03, 0.0),
                (1.0, 0.98, 0.006),
                SAME,
                (3.0, 0.94, 0.0),
                (0.0, 1.02, 0.0),
                (-3.0, 1.02, -0.008),
                SAME,
            ],
            shadows: (-0.007, -0.018),
            highlights: (0.002, 0.002),
        }),
    },
    Film {
        id: "leica-eternal",
        maker: Maker::Leica,
        name: "Eternal",
        description: both(
            "Đậm đà, tương phản rõ làm nổi khối đỏ và lam",
            "Bold colour and firm contrast that make reds and blues stand out",
        ),
        curve: [0.0, 0.17, 0.455, 0.77, 0.985],
        tone: Tone::Colour(Colours {
            chroma: 1.16,
            spare: (0.8, 0.3),
            density: 0.09,
            bands: [
                (0.0, 1.04, 0.0),
                (2.0, 1.10, -0.01),
                (0.0, 0.95, 0.0),
                (-2.0, 1.04, 0.0),
                (2.0, 1.02, -0.01),
                (0.0, 1.05, 0.0),
                (-2.0, 1.10, -0.02),
                (0.0, 1.04, 0.0),
            ],
            shadows: (0.003, 0.004),
            highlights: (0.002, 0.007),
        }),
    },
    Film {
        id: "leica-blue",
        maker: Maker::Leica,
        name: "Blue",
        description: both(
            "Trầm tĩnh, vùng tối và trung tính thấm sắc lam mát",
            "Calm and cool, with a soft blue wash across shadows and midtones",
        ),
        curve: [0.01, 0.225, 0.50, 0.78, 0.99],
        tone: Tone::Colour(Colours {
            chroma: 0.88,
            spare: (0.0, 0.0),
            density: 0.03,
            bands: [
                (0.0, 0.94, 0.0),
                (0.0, 0.95, 0.0),
                (0.0, 0.94, 0.005),
                (-3.0, 0.88, 0.0),
                (6.0, 0.88, -0.005),
                (2.0, 1.04, 0.0),
                (0.0, 1.08, -0.01),
                (0.0, 0.96, 0.0),
            ],
            shadows: (-0.004, -0.022),
            highlights: (-0.002, -0.008),
        }),
    },
    Film {
        id: "leica-monochrome",
        maker: Maker::Leica,
        name: "Monochrome",
        description: both(
            "Đen trắng sắc sảo, da sáng mịn và bầu trời có chiều sâu",
            "Crisp black and white with luminous skin and deep skies",
        ),
        curve: [0.0, 0.185, 0.505, 0.815, 1.0],
        tone: Tone::Mono([0.44, 0.46, 0.10]),
    },
    // Nikon (Creative Picture Control)
    Film {
        id: "nikon-rich-portrait",
        maker: Maker::Nikon,
        name: "Rich Tone Portrait",
        description: both(
            "Da hồng hào có chiều sâu, giữ chi tiết vùng sáng không bị gắt",
            "Rich skin gradation while keeping bright highlights from blowing out",
        ),
        curve: [0.006, 0.215, 0.48, 0.73, 0.965],
        tone: Tone::Colour(Colours {
            chroma: 1.08,
            spare: (0.35, 0.0),
            density: 0.04,
            bands: [
                (0.0, 1.02, 0.0),
                (-1.0, 1.01, 0.004),
                (-1.0, 0.95, 0.008),
                SAME,
                (0.0, 0.98, 0.0),
                SAME,
                (0.0, 1.02, 0.0),
                SAME,
            ],
            shadows: (0.005, 0.002),
            highlights: (0.006, 0.004),
        }),
    },
    Film {
        id: "nikon-dream",
        maker: Maker::Nikon,
        name: "Dream",
        description: both(
            "Mơ màng, tương phản mềm với ánh hồng ấm ở vùng sáng",
            "Dreamy and soft, with a gentle warm-pink glow in the highlights",
        ),
        curve: [0.025, 0.265, 0.53, 0.775, 0.985],
        tone: Tone::Colour(Colours {
            chroma: 0.90,
            spare: (0.0, 0.0),
            density: 0.0,
            bands: [
                (0.0, 1.02, 0.005),
                (-2.0, 0.98, 0.006),
                (-2.0, 0.93, 0.01),
                (-3.0, 0.92, 0.005),
                (2.0, 0.88, 0.005),
                (0.0, 0.92, 0.005),
                (-4.0, 0.92, 0.0),
                (0.0, 0.96, 0.005),
            ],
            shadows: (0.004, 0.002),
            highlights: (0.010, 0.012),
        }),
    },
    Film {
        id: "nikon-melancholic",
        maker: Maker::Nikon,
        name: "Melancholic",
        description: both(
            "Lắng đọng, bớt rực và ngả lạnh hợp ngày nhiều mây",
            "Quiet, low saturation and cool tones suited to overcast days",
        ),
        curve: [0.015, 0.22, 0.48, 0.745, 0.97],
        tone: Tone::Colour(Colours {
            chroma: 0.68,
            spare: (0.0, 0.0),
            density: 0.04,
            bands: [
                (0.0, 0.92, 0.0),
                (0.0, 0.94, 0.0),
                (0.0, 0.92, 0.0),
                (-4.0, 0.86, 0.0),
                (6.0, 0.82, -0.01),
                (2.0, 0.96, 0.0),
                (-2.0, 1.02, -0.01),
                (0.0, 0.92, 0.0),
            ],
            shadows: (-0.004, -0.014),
            highlights: (-0.002, -0.006),
        }),
    },
    Film {
        id: "nikon-sunday",
        maker: Maker::Nikon,
        name: "Sunday",
        description: both(
            "Trong sáng, nắng sớm ấm nhẹ và bóng tối thoáng đãng",
            "Airy morning light with gentle warmth and open shadows",
        ),
        curve: [0.018, 0.27, 0.545, 0.80, 0.995],
        tone: Tone::Colour(Colours {
            chroma: 0.98,
            spare: (0.0, 0.0),
            density: 0.01,
            bands: [
                SAME,
                (1.0, 1.0, 0.004),
                (1.0, 0.96, 0.008),
                (-2.0, 1.04, 0.006),
                (2.0, 0.96, 0.004),
                (0.0, 1.0, 0.004),
                (-3.0, 0.96, 0.0),
                SAME,
            ],
            shadows: (0.001, 0.004),
            highlights: (0.002, 0.014),
        }),
    },
    Film {
        id: "nikon-charcoal",
        maker: Maker::Nikon,
        name: "Charcoal",
        description: both(
            "Đen trắng than chì, bóng tối dày nhưng giữ chất liệu trầm",
            "Charcoal black and white with dense, textured dark tones",
        ),
        curve: [0.02, 0.195, 0.43, 0.69, 0.945],
        tone: Tone::Mono([0.31, 0.55, 0.14]),
    },
    // Sony (Creative Look)
    Film {
        id: "sony-fl",
        maker: Maker::Sony,
        name: "FL",
        description: both(
            "Màu kiểu phim: trời trầm, lá dịu và tương phản dứt khoát",
            "Film look: calm skies, subdued greens and decisive contrast",
        ),
        curve: [0.012, 0.175, 0.455, 0.765, 0.98],
        tone: Tone::Colour(Colours {
            chroma: 0.84,
            spare: (0.0, 0.0),
            density: 0.05,
            bands: [
                (0.0, 0.96, 0.0),
                (2.0, 1.04, -0.005),
                (1.0, 0.95, 0.0),
                (-4.0, 0.90, 0.0),
                (6.0, 0.74, -0.015),
                (0.0, 0.92, -0.005),
                (-8.0, 0.96, -0.02),
                (0.0, 0.90, 0.0),
            ],
            shadows: (-0.007, -0.014),
            highlights: (0.0, 0.004),
        }),
    },
    Film {
        id: "sony-in",
        maker: Maker::Sony,
        name: "IN",
        description: both(
            "Mờ dịu như ảnh lấy liền, bớt rực và nâng nhẹ vùng tối",
            "Matte like instant film, with softer colour and lifted blacks",
        ),
        curve: [0.05, 0.29, 0.525, 0.75, 0.955],
        tone: Tone::Colour(Colours {
            chroma: 0.76,
            spare: (0.0, 0.0),
            density: 0.01,
            bands: [
                (0.0, 0.95, 0.0),
                (0.0, 0.96, 0.0),
                (0.0, 0.94, 0.005),
                (-3.0, 0.92, 0.0),
                (4.0, 0.86, 0.0),
                (0.0, 0.90, 0.0),
                (-5.0, 0.90, 0.0),
                (0.0, 0.92, 0.0),
            ],
            shadows: (-0.004, 0.004),
            highlights: (0.001, 0.012),
        }),
    },
    Film {
        id: "sony-sh",
        maker: Maker::Sony,
        name: "SH",
        description: both(
            "Sáng trong, mềm và thoáng, hợp chân dung hay cảnh ngược sáng",
            "Bright, airy and soft, great for portraits and backlit scenes",
        ),
        curve: [0.028, 0.30, 0.575, 0.815, 0.996],
        tone: Tone::Colour(Colours {
            chroma: 0.88,
            spare: (0.0, 0.0),
            density: 0.0,
            bands: [
                (0.0, 0.98, 0.005),
                (0.0, 0.96, 0.006),
                (-1.0, 0.92, 0.012),
                (0.0, 0.96, 0.006),
                (2.0, 0.94, 0.006),
                (0.0, 0.98, 0.006),
                (-2.0, 0.98, 0.004),
                (0.0, 0.96, 0.005),
            ],
            shadows: (-0.001, 0.001),
            highlights: (0.001, 0.004),
        }),
    },
    Film {
        id: "sony-vv2",
        maker: Maker::Sony,
        name: "VV2",
        description: both(
            "Tươi sáng và rực rỡ rõ nét mà không làm sậm màu da",
            "Bright, crisp and vivid colour without darkening skin tones",
        ),
        curve: [0.0, 0.23, 0.53, 0.815, 1.0],
        tone: Tone::Colour(Colours {
            chroma: 1.26,
            spare: (0.92, 0.28),
            density: 0.03,
            bands: [
                (0.0, 1.04, 0.0),
                (0.0, 1.05, 0.0),
                (0.0, 0.94, 0.008),
                (0.0, 1.04, 0.004),
                (2.0, 1.10, 0.0),
                (0.0, 1.08, 0.0),
                (1.0, 1.12, -0.008),
                (0.0, 1.05, 0.0),
            ],
            shadows: (0.0, -0.001),
            highlights: (0.0, 0.001),
        }),
    },
    Film {
        id: "sony-bw",
        maker: Maker::Sony,
        name: "BW",
        description: both(
            "Đen trắng cân bằng, dải xám rộng từ tối tới sáng",
            "Balanced black and white with an even grey scale from dark to bright",
        ),
        curve: [0.0, 0.25, 0.51, 0.765, 1.0],
        tone: Tone::Mono([0.2, 0.68, 0.12]),
    },
    // Canon (Picture Style)
    Film {
        id: "canon-portrait",
        maker: Maker::Canon,
        name: "Portrait",
        description: both(
            "Tôn sắc da hồng ấm tự nhiên, tương phản vừa phải",
            "Warm, flattering skin tones with moderate contrast",
        ),
        curve: [0.006, 0.25, 0.55, 0.81, 0.998],
        tone: Tone::Colour(Colours {
            chroma: 1.04,
            spare: (0.3, 0.0),
            density: 0.01,
            bands: [
                (0.0, 1.03, 0.004),
                (-2.0, 1.03, 0.005),
                (-3.0, 0.95, 0.012),
                SAME,
                (0.0, 1.0, 0.0),
                SAME,
                (0.0, 1.02, 0.0),
                SAME,
            ],
            shadows: (0.008, 0.002),
            highlights: (0.013, 0.003),
        }),
    },
    Film {
        id: "canon-landscape",
        maker: Maker::Canon,
        name: "Landscape",
        description: both(
            "Trời xanh thẫm và cây lá xanh tươi, tương phản khoẻ khoắn",
            "Deep blue skies and lush green foliage with crisp contrast",
        ),
        curve: [0.0, 0.19, 0.482, 0.795, 1.0],
        tone: Tone::Colour(Colours {
            chroma: 1.12,
            spare: (0.85, 0.25),
            density: 0.08,
            bands: [
                SAME,
                (0.0, 1.02, 0.0),
                (0.0, 0.95, 0.0),
                (0.0, 1.02, 0.0),
                (2.0, 1.16, -0.01),
                (0.0, 1.08, -0.005),
                (2.0, 1.18, -0.02),
                (0.0, 1.04, 0.0),
            ],
            shadows: (-0.007, -0.009),
            highlights: (-0.004, -0.004),
        }),
    },
    Film {
        id: "canon-faithful",
        maker: Maker::Canon,
        name: "Faithful",
        description: both(
            "Sát màu thực ngoài nắng ban ngày, trung tính và không nịnh mắt",
            "Neutral, true-to-subject daylight colour without exaggeration",
        ),
        curve: [0.0, 0.235, 0.483, 0.75, 0.995],
        tone: Tone::Colour(Colours {
            chroma: 0.98,
            spare: (0.0, 0.0),
            density: 0.01,
            bands: [SAME, (0.0, 0.98, 0.0), (0.0, 0.98, 0.0), SAME, (0.0, 0.97, 0.0), SAME, (0.0, 0.97, 0.0), SAME],
            shadows: (0.0, 0.001),
            highlights: (0.0, 0.001),
        }),
    },
    Film {
        id: "canon-autumn",
        maker: Maker::Canon,
        name: "Autumn Hues",
        description: both(
            "Nhấn đỏ, cam và vàng lá thu ấm áp, tiết chế xanh lá",
            "Highlights warm autumn reds, oranges and yellows while taming greens",
        ),
        curve: [0.004, 0.21, 0.505, 0.795, 0.996],
        tone: Tone::Colour(Colours {
            chroma: 1.06,
            spare: (0.45, 0.2),
            density: 0.05,
            bands: [
                (0.0, 1.04, 0.0),
                (2.0, 1.18, -0.005),
                (2.0, 1.12, 0.0),
                (-4.0, 1.18, 0.005),
                (-12.0, 0.74, -0.01),
                (0.0, 0.92, 0.0),
                (-2.0, 0.98, -0.01),
                (0.0, 0.96, 0.0),
            ],
            shadows: (0.003, 0.004),
            highlights: (0.004, 0.014),
        }),
    },
    Film {
        id: "canon-monochrome",
        maker: Maker::Canon,
        name: "Monochrome",
        description: both(
            "Đen trắng truyền thống như gắn kính lọc vàng nhẹ làm nổi mây",
            "Classic black and white with a mild yellow-filter feel that lifts clouds",
        ),
        curve: [0.0, 0.21, 0.535, 0.835, 1.0],
        tone: Tone::Mono([0.42, 0.50, 0.08]),
    },
];

pub fn by_id(id: &str) -> Option<&'static Film> {
    FILMS.iter().find(|film| film.id == id)
}

pub fn by_maker(maker: Maker) -> impl Iterator<Item = &'static Film> {
    FILMS.iter().filter(move |film| film.maker == maker)
}

impl Film {
    pub fn title(&self) -> String {
        format!("{} · {}", self.maker.name(), self.name)
    }

    /// Màu hiển thị (sRGB 0..1) sau khi qua phim này.
    pub fn colour(&self, rgb: [f32; 3]) -> [f32; 3] {
        let colours = match &self.tone {
            Tone::Mono(weights) => {
                let grey = (0..3).map(|c| weights[c] * decode(rgb[c])).sum::<f32>();
                return [curve(&self.curve, encode(grey)); 3];
            }
            Tone::Colour(colours) => colours,
        };
        let [mut l, mut a, mut b] = to_oklab(rgb.map(|v| decode(curve(&self.curve, v))));
        let (turn, depth, light) = band(&HUES, &colours.bands, b.atan2(a).to_degrees());
        let chroma = a.hypot(b);
        // Màu gần xám thì sắc không rõ, nên tác động tăng dần theo độ đậm.
        let sure = (chroma / 0.06).min(1.0);
        let (sin, cos) = (turn.to_radians() * sure).sin_cos();
        let mut scale = colours.chroma * (1.0 + (depth - 1.0) * sure);
        let (skin, sky, _) = band(&HUES, &SPARED, b.atan2(a).to_degrees());
        scale += (1.0 - scale) * colours.spare.0 * skin * (1.0 - smooth((chroma - 0.09) / 0.09));
        scale *= 1.0 - colours.spare.1 * sky * smooth((chroma - 0.09) / 0.07);
        (a, b) = ((a * cos - b * sin) * scale, (a * sin + b * cos) * scale);
        l += (light * sure - colours.density * chroma) * l;
        // Đen tuyền và trắng tinh không bị pha màu.
        let (dark, bright) =
            ((1.0 - l).max(0.0).powi(2) * (l * 5.0).min(1.0), l * l * ((1.0 - l) * 6.0).clamp(0.0, 1.0));
        a += colours.shadows.0 * dark * 2.0 + colours.highlights.0 * bright * 2.0;
        b += colours.shadows.1 * dark * 2.0 + colours.highlights.1 * bright * 2.0;
        in_gamut([l, a, b]).map(encode)
    }
}

/// Tám màu chỉnh riêng được, theo góc sắc OKLCh: đỏ, cam, vàng, lục, lam ngọc, lam, tím, hồng.
pub const MIXED: [f32; 8] = [27.0, 55.0, 100.0, 142.0, 195.0, 255.0, 302.0, 345.0];

/// Đổi riêng từng màu; màu xám đứng yên.
pub fn remix(rgb: [f32; 3], mixer: &Mixer) -> [f32; 3] {
    let [l, a, b] = to_oklab(rgb.map(decode));
    let (turn, depth, light) =
        band(&MIXED, &mixer.map(|[hue, depth, light]| (hue, depth, light)), b.atan2(a).to_degrees());
    let chroma = a.hypot(b);
    let sure = smooth((chroma - 0.01) / 0.06);
    let (sin, cos) = (turn / 100.0 * 35.0 * sure).to_radians().sin_cos();
    let depth = depth / 100.0 * sure;
    let scale = 1.0 + if depth < 0.0 { depth } else { depth * 0.9 };
    let l = l * (1.0 + light / 100.0 * 0.28 * sure);
    in_gamut([l.min(1.0), (a * cos - b * sin) * scale, (a * sin + b * cos) * scale]).map(encode)
}

/// Đổi độ đậm màu: −1 thì hết màu, 0 giữ nguyên.
pub fn saturate(rgb: [f32; 3], amount: f32) -> [f32; 3] {
    if amount == 0.0 {
        return rgb;
    }
    let [l, a, b] = to_oklab(rgb.map(decode));
    let scale = 1.0 + if amount < 0.0 { amount } else { amount * 0.8 };
    in_gamut([l, a * scale, b * scale]).map(encode)
}

/// Chuyển êm từ 0 tới 1.
pub fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Đường cong đơn điệu, trơn, qua năm mức cách đều.
fn curve(points: &[f32; 5], x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0) * 4.0;
    let i = (x as usize).min(3);
    let t = x - i as f32;
    let slope = |i: usize| points[i + 1] - points[i];
    let tangent = |i: usize| match i {
        0 => slope(0),
        4 => slope(3),
        _ => 2.0 * slope(i - 1) * slope(i) / (slope(i - 1) + slope(i)),
    };
    let (t2, t3) = (t * t, t * t * t);
    points[i] * (2.0 * t3 - 3.0 * t2 + 1.0)
        + tangent(i) * (t3 - 2.0 * t2 + t)
        + points[i + 1] * (3.0 * t2 - 2.0 * t3)
        + tangent(i + 1) * (t3 - t2)
}

/// Thông số ở một góc sắc, chuyển êm giữa hai dải gần nhất.
fn band(hues: &[f32; 8], bands: &[(f32, f32, f32); 8], hue: f32) -> (f32, f32, f32) {
    let hue = hue.rem_euclid(360.0);
    let i = hues.iter().rposition(|&h| h <= hue).unwrap_or(7);
    let next = (i + 1) % 8;
    let width = (hues[next] - hues[i]).rem_euclid(360.0);
    let t = (hue - hues[i]).rem_euclid(360.0) / width;
    let t = t * t * (3.0 - 2.0 * t);
    let blend = |a: f32, b: f32| a + (b - a) * t;
    let (a, b) = (bands[i], bands[next]);
    (blend(a.0, b.0), blend(a.1, b.1), blend(a.2, b.2))
}

pub(crate) fn to_oklab([r, g, b]: [f32; 3]) -> [f32; 3] {
    let l = (0.41222146 * r + 0.53633255 * g + 0.051445995 * b).cbrt();
    let m = (0.2119035 * r + 0.6806995 * g + 0.10739696 * b).cbrt();
    let s = (0.08830246 * r + 0.28171885 * g + 0.6299787 * b).cbrt();
    [
        0.21045426 * l + 0.7936178 * m - 0.004072047 * s,
        1.9779985 * l - 2.4285922 * m + 0.4505937 * s,
        0.025904037 * l + 0.78277177 * m - 0.80867577 * s,
    ]
}

fn from_oklab([l, a, b]: [f32; 3]) -> [f32; 3] {
    let x = (l + 0.39633778 * a + 0.21580376 * b).powi(3);
    let y = (l - 0.105561346 * a - 0.06385417 * b).powi(3);
    let z = (l - 0.08948418 * a - 1.2914855 * b).powi(3);
    [
        4.0767417 * x - 3.3077116 * y + 0.23096994 * z,
        -1.268438 * x + 2.6097574 * y - 0.34131938 * z,
        -0.0041960863 * x - 0.7034186 * y + 1.7076147 * z,
    ]
}

/// Về sRGB tuyến tính. Màu đậm quá mức hiển thị thì giảm độ đậm chứ không cắt kênh, để không đổi sắc.
pub(crate) fn in_gamut([l, a, b]: [f32; 3]) -> [f32; 3] {
    let at = |amount: f32| from_oklab([l, a * amount, b * amount]);
    let fits = |p: [f32; 3]| p.iter().all(|v| (-0.0005..=1.0005).contains(v));
    let full = at(1.0);
    let colour = if fits(full) {
        full
    } else {
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..12 {
            let middle = (low + high) / 2.0;
            if fits(at(middle)) { low = middle } else { high = middle }
        }
        at(low)
    };
    colour.map(|v| v.clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        develop::{decode, develop, luma},
        edits::Params,
        photo::Photo,
    };

    const GREEN: [f32; 3] = [0.35, 0.5, 0.2];
    const RED: [f32; 3] = [0.7, 0.2, 0.18];
    const SKY: [f32; 3] = [0.4, 0.55, 0.8];
    const SKIN: [f32; 3] = [0.85, 0.65, 0.55];

    fn film(id: &str) -> &'static Film {
        by_id(id).unwrap_or_else(|| panic!("chưa có {id}"))
    }

    /// Đủ màu, từ đen tới trắng.
    fn chart(gain: f32) -> Photo {
        let step = |i: usize| decode(i as f32 / 15.0);
        let pixels = (0..4096).map(|i| [step(i % 16), step(i / 16 % 16), step(i / 256)]).collect();
        Photo { width: 64, height: 64, pixels, gain, lens: None, colours: None }
    }

    fn with(film: &str, strength: f32) -> Params {
        Params { film: film.into(), strength, ..Params::default() }
    }

    /// Độ đậm: khoảng cách giữa kênh mạnh nhất và yếu nhất.
    fn depth(p: [f32; 3]) -> f32 {
        p.iter().copied().fold(0.0, f32::max) - p.iter().copied().fold(1.0, f32::min)
    }

    fn contrast(film: &Film) -> f32 {
        luma(film.colour([0.75; 3])) - luma(film.colour([0.25; 3]))
    }

    #[test]
    fn no_strength_is_no_film() {
        for gain in [1.0, 2.5] {
            let photo = chart(gain);
            let plain = develop(&photo, &Params::default());
            assert!(develop(&photo, &with("velvia", 0.0)) == plain, "cường độ 0%");
            assert!(develop(&photo, &with("khong-co", 100.0)) == plain, "màu phim lạ");
            let (half, full) = (develop(&photo, &with("velvia", 50.0)), develop(&photo, &with("velvia", 100.0)));
            assert!(half != plain && half != full);
            for ((p, h), f) in plain.as_raw().iter().zip(half.as_raw()).zip(full.as_raw()) {
                let middle = (*p as f32 + *f as f32) / 2.0;
                assert!((*h as f32 - middle).abs() <= 1.5, "50% nằm giữa: {p} {h} {f}");
            }
        }
    }

    #[test]
    fn mixer_changes_one_colour() {
        const SKY_BLUE: usize = 5;
        let one = |colour: usize, change: [f32; 3]| {
            let mut mixer = Mixer::default();
            mixer[colour] = change;
            Params { mixer, ..Params::default() }
        };
        let shown = |rgb: [f32; 3], params: &Params| {
            let photo =
                Photo { width: 1, height: 1, pixels: vec![rgb.map(decode)], gain: 1.0, lens: None, colours: None };
            develop(&photo, params).get_pixel(0, 0).0.map(|v| v as f32 / 255.0)
        };
        let far = |a: [f32; 3], b: [f32; 3]| (0..3).map(|c| (a[c] - b[c]).abs()).fold(0.0, f32::max);
        let plain = |rgb| shown(rgb, &Params::default());

        let deep = one(SKY_BLUE, [0.0, 80.0, 0.0]);
        assert!(depth(shown(SKY, &deep)) > depth(plain(SKY)) * 1.2);
        for other in [GREEN, RED, SKIN, [0.5; 3]] {
            assert!(far(shown(other, &deep), plain(other)) < 0.02, "{other:?}");
        }
        assert!(depth(shown(SKY, &one(SKY_BLUE, [0.0, -100.0, 0.0]))) < depth(plain(SKY)) * 0.4);
        assert!(luma(shown(SKY, &one(SKY_BLUE, [0.0, 0.0, -80.0]))) < luma(plain(SKY)) - 0.06);
        assert!(luma(shown(SKY, &one(SKY_BLUE, [0.0, 0.0, 80.0]))) > luma(plain(SKY)) + 0.05);
        // Đỏ kéo sang phải thì ngả cam, sang trái thì ngả hồng.
        let turned = |by| shown(RED, &one(0, [by, 0.0, 0.0]));
        assert!(turned(80.0)[1] > plain(RED)[1] + 0.03 && turned(-80.0)[2] > plain(RED)[2] + 0.03);
        // Xám đứng yên dù mọi màu đều bị đổi.
        let all = Params { mixer: [[100.0, 100.0, 100.0]; 8], ..Params::default() };
        for grey in [0.1, 0.5, 0.9] {
            assert!(far(shown([grey; 3], &all), plain([grey; 3])) < 0.01);
        }
        // Đen trắng: trời tối đi như đặt kính lọc đỏ trước ống kính.
        let acros = |params: Params| shown(SKY, &Params { film: "acros".into(), ..params });
        assert!(acros(one(SKY_BLUE, [0.0, 0.0, -80.0]))[0] < acros(Params::default())[0] - 0.05);
    }

    #[test]
    fn acros_has_no_colour() {
        let shown = develop(&chart(1.0), &with("acros", 100.0));
        assert!(shown.pixels().all(|p| p.0[0] == p.0[1] && p.0[1] == p.0[2]));
        let levels: std::collections::HashSet<u8> = shown.pixels().map(|p| p.0[0]).collect();
        assert!(levels.len() > 100, "vẫn đủ sắc độ: {}", levels.len());
        assert_eq!(depth(film("acros").colour(RED)), 0.0);
    }

    #[test]
    fn velvia_spares_deep_colours_and_skin() {
        // Màu lấy từ ảnh thật của EOS M3: trời xanh thẫm và da dưới đèn.
        let from = |rgb: [f32; 3]| rgb.map(|v| v / 255.0);
        for sky in [[20.0, 73.0, 143.0], [30.0, 87.0, 166.0]].map(from) {
            let shown = film("velvia").colour(sky);
            assert!(shown[0] > sky[0] * 0.4, "trời bị bệt: {shown:?}");
        }
        for skin in [[182.0, 116.0, 117.0], [195.0, 137.0, 132.0]].map(from) {
            let shown = film("velvia").colour(skin);
            assert!(depth(shown) < depth(skin) * 1.45, "da quá đậm: {shown:?}");
        }
    }

    #[test]
    fn films_keep_their_character() {
        let ids: Vec<&str> = by_maker(Maker::Fujifilm).map(|f| f.id).collect();
        assert_eq!(
            ids,
            [
                "provia",
                "velvia",
                "astia",
                "classic-chrome",
                "classic-neg",
                "pro-neg-std",
                "eterna",
                "nostalgic-neg",
                "acros"
            ]
        );
        let depth_of = |id: &str, p| depth(film(id).colour(p));
        for patch in [GREEN, RED, SKY] {
            assert!(depth_of("velvia", patch) > depth_of("provia", patch) * 1.1, "Velvia rực nhất: {patch:?}");
            assert!(
                depth_of("classic-chrome", patch) < depth_of("provia", patch) * 0.95,
                "Classic Chrome trầm: {patch:?}"
            );
            assert!(depth_of("eterna", patch) < depth_of("provia", patch) * 0.85, "Eterna nhạt: {patch:?}");
        }
        assert!(depth_of("classic-chrome", GREEN) / depth(GREEN) < depth_of("classic-chrome", RED) / depth(RED));
        assert!(
            by_maker(Maker::Fujifilm).all(|f| f.id == "eterna" || contrast(f) > contrast(film("eterna"))),
            "Eterna êm nhất trong Fujifilm"
        );
        assert!(contrast(film("velvia")) > contrast(film("astia")), "Astia mềm hơn Velvia");
        let [r, _, b] = film("nostalgic-neg").colour([0.75; 3]);
        assert!(r > b + 0.03, "Nostalgic Negative: vùng sáng ngả hổ phách");
        let [r, g, b] = film("classic-neg").colour([0.2; 3]);
        assert!(g > r && b > r, "Classic Negative: vùng tối ngả lục lam");
        for f in &FILMS {
            assert!(!f.name.is_empty() && !f.description.vi.is_empty());
            let [skin, white, black] = [SKIN, [1.0; 3], [0.0; 3]].map(|p| f.colour(p));
            assert!(
                matches!(f.tone, Tone::Mono(_)) || skin[0] > skin[1] && skin[1] > skin[2],
                "{}: da vẫn là màu da {skin:?}",
                f.id
            );
            assert!(depth(white) < 0.02 && luma(white) > 0.8, "{}: trắng vẫn trắng {white:?}", f.id);
            assert!(luma(black) < 0.08, "{}: đen vẫn đen {black:?}", f.id);
            let ramp: Vec<f32> = (0..=20).map(|i| luma(f.colour([i as f32 / 20.0; 3]))).collect();
            assert!(ramp.windows(2).all(|w| w[1] > w[0]), "{}: sáng hơn thì không được tối đi", f.id);
        }
    }

    #[test]
    fn catalog_lists_six_makers_and_thirty_four_films() {
        let makers: Vec<(&str, &str, usize)> =
            Maker::ALL.into_iter().map(|m| (m.id(), m.name(), by_maker(m).count())).collect();
        assert_eq!(
            makers,
            [
                ("fujifilm", "Fujifilm", 9),
                ("ricoh", "Ricoh GR", 5),
                ("leica", "Leica", 5),
                ("nikon", "Nikon", 5),
                ("sony", "Sony", 5),
                ("canon", "Canon", 5),
            ]
        );
        for (_, name, count) in &makers {
            assert!((1..=9).contains(count), "{name} phải có 1..=9 màu: {count}");
        }
        let ids: Vec<&str> = FILMS.iter().map(|f| f.id).collect();
        assert_eq!(
            ids,
            [
                "provia",
                "velvia",
                "astia",
                "classic-chrome",
                "classic-neg",
                "pro-neg-std",
                "eterna",
                "nostalgic-neg",
                "acros",
                "ricoh-positive",
                "ricoh-negative",
                "ricoh-bleach",
                "ricoh-cross",
                "ricoh-bw",
                "leica-classic",
                "leica-contemporary",
                "leica-eternal",
                "leica-blue",
                "leica-monochrome",
                "nikon-rich-portrait",
                "nikon-dream",
                "nikon-melancholic",
                "nikon-sunday",
                "nikon-charcoal",
                "sony-fl",
                "sony-in",
                "sony-sh",
                "sony-vv2",
                "sony-bw",
                "canon-portrait",
                "canon-landscape",
                "canon-faithful",
                "canon-autumn",
                "canon-monochrome",
            ]
        );
        let unique: std::collections::HashSet<&str> = ids.iter().copied().collect();
        assert_eq!(unique.len(), 34);
        assert!(!unique.contains("none"));
        for f in &FILMS {
            assert!(!f.name.is_empty() && !f.description.vi.is_empty() && !f.description.en.is_empty(), "{}", f.id);
            assert_eq!(f.title(), format!("{} · {}", f.maker.name(), f.name));
        }
        assert!(by_id("none").is_none() && by_id("khong-co-hang-nay").is_none());
        let photo = chart(1.0);
        assert!(develop(&photo, &with("khong-co-hang-nay", 100.0)) == develop(&photo, &Params::default()));
    }

    #[test]
    fn all_maker_films_keep_their_optical_character() {
        let monos = ["acros", "ricoh-bw", "leica-monochrome", "nikon-charcoal", "sony-bw", "canon-monochrome"];
        let sample_chart = chart(1.0);
        for id in monos {
            let shown = develop(&sample_chart, &with(id, 100.0));
            assert!(shown.pixels().all(|p| p.0[0] == p.0[1] && p.0[1] == p.0[2]), "{id} còn ám màu");
            let levels: std::collections::HashSet<u8> = shown.pixels().map(|p| p.0[0]).collect();
            assert!(levels.len() > 100, "{id} thiếu sắc độ xám: {}", levels.len());
            assert_eq!(depth(film(id).colour(RED)), 0.0, "{id}");
        }
        assert!(contrast(film("ricoh-bw")) > contrast(film("acros")), "Ricoh B&W tương phản gắt hơn Acros");
        assert!(contrast(film("acros")) > contrast(film("nikon-charcoal")), "Charcoal dịu tương phản hơn Acros");
        assert!(film("nikon-charcoal").colour([0.0; 3])[0] > 0.015, "Charcoal có nền đen than chì");
        assert!(
            film("leica-monochrome").colour(RED)[0] > film("sony-bw").colour(RED)[0] + 0.02,
            "Leica Monochrome nhạy đỏ-cam hơn BW cân bằng"
        );
        assert!(
            film("canon-monochrome").colour(SKIN)[0] > film("ricoh-bw").colour(SKIN)[0],
            "Canon Monochrome giữ da sáng nhẹ kiểu kính lọc vàng"
        );

        let depth_of = |id: &str, p| depth(film(id).colour(p));
        let probes = [GREEN, RED, SKY, SKIN, [0.22; 3], [0.5; 3], [0.78; 3]];

        // Mọi màu phim đều biến đổi ảnh khác với ảnh gốc.
        for a in &FILMS {
            let sig_a: Vec<[f32; 3]> = probes.into_iter().map(|p| a.colour(p)).collect();
            let plain_diff: f32 =
                probes.into_iter().zip(&sig_a).map(|(p, s)| (0..3).map(|c| (p[c] - s[c]).abs()).sum::<f32>()).sum();
            assert!(plain_diff > 0.04, "{} gần như không đổi màu so với gốc: {plain_diff}", a.id);
        }

        // Độ an toàn sắc độ cho toàn bộ 28 màu có sắc (không màu mới nào gắt da hơn Nostalgic Negative).
        let warmest_skin = depth(film("nostalgic-neg").colour(SKIN));
        for f in FILMS.iter().filter(|f| !monos.contains(&f.id)) {
            let [skin, white, black] = [SKIN, [1.0; 3], [0.0; 3]].map(|p| f.colour(p));
            assert!(skin[0] > skin[1] && skin[1] > skin[2], "{}: da mất sắc tự nhiên {skin:?}", f.id);
            assert!(depth(skin) <= warmest_skin + 0.01, "{}: da quá gắt {skin:?}", f.id);
            assert!(depth(white) < 0.025 && luma(white) > 0.8, "{}: trắng bị ám {white:?}", f.id);
            assert!(luma(black) < 0.09, "{}: đen bị bợt quá mức {black:?}", f.id);
            let ramp: Vec<f32> = (0..=20).map(|i| luma(f.colour([i as f32 / 20.0; 3]))).collect();
            assert!(ramp.windows(2).all(|w| w[1] > w[0]), "{}: đảo chiều sáng tối", f.id);
        }

        // Đặc trưng từng hãng mới (US2/AC3).
        // Ricoh GR
        assert!(contrast(film("ricoh-positive")) > contrast(film("ricoh-negative")) + 0.05);
        assert!(depth_of("ricoh-positive", RED) > depth_of("ricoh-negative", RED) * 1.12);
        for patch in [GREEN, RED, SKY] {
            assert!(depth_of("ricoh-bleach", patch) < depth(patch) * 0.68, "Bleach Bypass bạc màu: {patch:?}");
        }
        assert!(contrast(film("ricoh-bleach")) > contrast(film("provia")));
        let [rb_r, _, rb_b] = film("ricoh-bleach").colour([0.2; 3]);
        assert!(rb_b > rb_r, "Bleach Bypass bóng tối lạnh");
        let [rc_sr, rc_sg, _] = film("ricoh-cross").colour([0.2; 3]);
        let [rc_hr, rc_hg, rc_hb] = film("ricoh-cross").colour([0.8; 3]);
        assert!(
            rc_sg > rc_sr && rc_hr > rc_hb + 0.025 && rc_hg > rc_hb + 0.025,
            "Cross Process pha tối lục lam, sáng vàng"
        );

        // Leica
        assert!(contrast(film("leica-eternal")) > contrast(film("leica-classic")));
        assert!(depth_of("leica-eternal", RED) > depth_of("leica-classic", RED) * 1.12);
        let [lb_r, _, lb_b] = film("leica-blue").colour([0.35; 3]);
        assert!(lb_b > lb_r + 0.025, "Leica Blue ngả lam mát");
        let [lc_r, _, lc_b] = film("leica-contemporary").colour([0.2; 3]);
        assert!(lc_b > lc_r, "Leica Contemporary bóng tối hơi mát");

        // Nikon
        assert!(
            luma(film("nikon-rich-portrait").colour([0.85; 3])) < 0.87,
            "Rich Tone Portrait giữ chi tiết vùng sáng"
        );
        assert!(contrast(film("nikon-dream")) < contrast(film("provia")));
        let [nd_r, _, nd_b] = film("nikon-dream").colour([0.8; 3]);
        assert!(nd_r > nd_b + 0.015, "Nikon Dream vùng sáng ấm hồng");
        assert!(depth_of("nikon-melancholic", GREEN) < depth(GREEN) * 0.78);
        let [nm_r, _, nm_b] = film("nikon-melancholic").colour([0.35; 3]);
        assert!(nm_b > nm_r, "Nikon Melancholic ngả lạnh");
        assert!(luma(film("nikon-sunday").colour([0.5; 3])) > 0.515, "Nikon Sunday sáng thoáng");

        // Sony
        assert!(contrast(film("sony-fl")) > contrast(film("sony-in")) + 0.06);
        assert!(depth_of("sony-fl", GREEN) < depth_of("sony-vv2", GREEN) * 0.82);
        assert!(film("sony-in").colour([0.0; 3])[0] > 0.02, "Sony IN nâng vùng tối kiểu ảnh lấy liền");
        assert!(luma(film("sony-sh").colour([0.5; 3])) > 0.55 && contrast(film("sony-sh")) < contrast(film("sony-fl")));
        assert!(depth_of("sony-vv2", SKY) > depth(SKY) * 1.12);

        // Canon
        assert!(depth_of("canon-landscape", SKY) > depth_of("canon-faithful", SKY) * 1.15);
        assert!(depth_of("canon-landscape", GREEN) > depth_of("canon-faithful", GREEN) * 1.15);
        assert!(depth_of("canon-autumn", RED) > depth_of("canon-faithful", RED) * 1.12);
        assert!(depth_of("canon-autumn", GREEN) < depth_of("canon-landscape", GREEN) * 0.82);
        assert!(contrast(film("canon-portrait")) < contrast(film("canon-landscape")));
    }

    /// Người dùng phải thấy được hai màu khác nhau: không cặp nào có màu mới được giống nhau hơn
    /// cặp gần nhau nhất trong 9 màu Fujifilm.
    #[test]
    fn no_two_films_look_alike() {
        // Màu rực trải đều, và chính chúng khi nhạt đi như trong đa số ảnh chụp.
        let level = |i: usize| (i % 8 + 1) as f32 / 9.0;
        let full = (0..512).map(|i| [level(i), level(i / 8), level(i / 64)]);
        let colours: Vec<[f32; 3]> = full
            .flat_map(|c| {
                let grey = c.iter().sum::<f32>() / 3.0;
                [c, c.map(|v| grey + (v - grey) * 0.35)]
            })
            .collect();
        let seen: Vec<Vec<[f32; 3]>> =
            FILMS.iter().map(|f| colours.iter().map(|c| to_oklab(f.colour(*c).map(decode))).collect()).collect();
        let apart = |i: usize, j: usize| {
            let far = |(a, b): (&[f32; 3], &[f32; 3])| (0..3).map(|c| (a[c] - b[c]).powi(2)).sum::<f32>().sqrt();
            seen[i].iter().zip(&seen[j]).map(far).sum::<f32>() / colours.len() as f32 * 100.0
        };
        let pairs = || (0..FILMS.len()).flat_map(|i| (i + 1..FILMS.len()).map(move |j| (i, j)));
        let old = |&(_, j): &(usize, usize)| FILMS[j].maker == Maker::Fujifilm;
        let least = pairs().filter(old).map(|(i, j)| apart(i, j)).fold(f32::MAX, f32::min);
        assert!(least > 1.5, "mốc so sánh quá thấp: {least}");
        let twins: Vec<String> = pairs()
            .filter(|pair| !old(pair) && apart(pair.0, pair.1) < least)
            .map(|(i, j)| format!("{} ~ {}: {:.2}", FILMS[i].id, FILMS[j].id, apart(i, j)))
            .collect();
        assert!(twins.is_empty(), "quá giống nhau (mốc {least:.2}): {twins:#?}");
    }

    /// Mô tả của Charcoal nói vùng tối dày, nên nó phải tối hơn các màu đen trắng cân bằng.
    #[test]
    fn charcoal_has_dense_shadows() {
        let shadow = |id: &str| film(id).colour([0.3; 3])[0];
        assert!(shadow("nikon-charcoal") < 0.27, "vùng tối bị nâng: {}", shadow("nikon-charcoal"));
        assert!(shadow("nikon-charcoal") < shadow("sony-bw") - 0.02, "phải dày hơn BW cân bằng");
    }
}
