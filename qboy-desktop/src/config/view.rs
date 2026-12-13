use egui::Color32;
use std::fmt;

#[derive(Default, PartialEq, Eq, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub enum ViewScale {
    #[default]
    FitInteger,
    FitFractional,
    Integer(usize),
}

impl fmt::Display for ViewScale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FitInteger => write!(f, "Fit Integer"),
            Self::FitFractional => write!(f, "Fit Fractional"),
            Self::Integer(n) => write!(f, "{}x", n),
        }
    }
}

impl ViewScale {
    pub const OPTIONS: &'static [Self] = &[
        Self::FitInteger,
        Self::FitFractional,
        Self::Integer(1),
        Self::Integer(2),
        Self::Integer(4),
        Self::Integer(8),
        Self::Integer(16),
    ];
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ViewConfig {
    pub pixel_grid: bool,
    pub scale: ViewScale,
    pub selected_theme: usize,
    pub shade_themes: Vec<(String, [Color32; 4])>,
}

impl Default for ViewConfig {
    fn default() -> Self {
        Self {
            pixel_grid: false,
            scale: ViewScale::default(),
            selected_theme: 0,
            shade_themes: vec![
                (
                    "DMG Green".to_string(),
                    [
                        Color32::from_rgb(224, 248, 208),
                        Color32::from_rgb(136, 192, 112),
                        Color32::from_rgb(52, 104, 86),
                        Color32::from_rgb(8, 24, 32),
                    ],
                ),
                (
                    "DMG Authentic".to_string(),
                    [
                        Color32::from_rgb(155, 188, 15),
                        Color32::from_rgb(139, 172, 15),
                        Color32::from_rgb(48, 98, 48),
                        Color32::from_rgb(15, 56, 15),
                    ],
                ),
                (
                    "Game Boy Pocket".to_string(),
                    [
                        Color32::from_rgb(196, 207, 161),
                        Color32::from_rgb(139, 149, 109),
                        Color32::from_rgb(77, 83, 60),
                        Color32::from_rgb(31, 31, 31),
                    ],
                ),
                (
                    "Game Boy Light".to_string(),
                    [
                        Color32::from_rgb(0, 224, 184),
                        Color32::from_rgb(0, 168, 136),
                        Color32::from_rgb(0, 104, 88),
                        Color32::from_rgb(0, 48, 48),
                    ],
                ),
                (
                    "Black & White".to_string(),
                    [
                        Color32::from_rgb(255, 255, 255),
                        Color32::from_rgb(170, 170, 170),
                        Color32::from_rgb(85, 85, 85),
                        Color32::from_rgb(0, 0, 0),
                    ],
                ),
                (
                    "Virtual Boy Red".to_string(),
                    [
                        Color32::from_rgb(255, 48, 48),
                        Color32::from_rgb(184, 24, 24),
                        Color32::from_rgb(104, 8, 8),
                        Color32::from_rgb(24, 0, 0),
                    ],
                ),
                (
                    "Cobalt Blue".to_string(),
                    [
                        Color32::from_rgb(130, 210, 255),
                        Color32::from_rgb(48, 130, 230),
                        Color32::from_rgb(18, 56, 148),
                        Color32::from_rgb(6, 14, 46),
                    ],
                ),
                (
                    "Kirokaze Gameboy".to_string(),
                    [
                        Color32::from_rgb(226, 243, 228),
                        Color32::from_rgb(148, 227, 68),
                        Color32::from_rgb(70, 135, 143),
                        Color32::from_rgb(51, 44, 80),
                    ],
                ),
                (
                    "Sakura Blossom".to_string(),
                    [
                        Color32::from_rgb(255, 232, 240),
                        Color32::from_rgb(245, 168, 196),
                        Color32::from_rgb(168, 76, 120),
                        Color32::from_rgb(56, 18, 44),
                    ],
                ),
                (
                    "Strawberry Milk".to_string(),
                    [
                        Color32::from_rgb(242, 213, 194),
                        Color32::from_rgb(217, 130, 87),
                        Color32::from_rgb(173, 52, 80),
                        Color32::from_rgb(84, 18, 48),
                    ],
                ),
                (
                    "Lavender Dream".to_string(),
                    [
                        Color32::from_rgb(240, 234, 255),
                        Color32::from_rgb(184, 166, 235),
                        Color32::from_rgb(104, 86, 176),
                        Color32::from_rgb(34, 24, 72),
                    ],
                ),
                (
                    "Mint Chocolate".to_string(),
                    [
                        Color32::from_rgb(224, 248, 236),
                        Color32::from_rgb(138, 212, 182),
                        Color32::from_rgb(112, 76, 68),
                        Color32::from_rgb(44, 26, 26),
                    ],
                ),
                (
                    "Warm Sepia".to_string(),
                    [
                        Color32::from_rgb(244, 232, 208),
                        Color32::from_rgb(196, 164, 124),
                        Color32::from_rgb(122, 86, 56),
                        Color32::from_rgb(46, 28, 18),
                    ],
                ),
            ],
        }
    }
}
