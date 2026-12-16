//! Uno Chefs' palette (Styles/ColorPaletteOverride.xaml and ChartBrushes.xaml), light and dark.

use ferroui_base::media::Color;
use ferroui_view::rgb;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub dark: bool,
    pub primary: Color,
    pub on_primary: Color,
    pub background: Color,
    pub on_background: Color,
    pub surface: Color,
    pub on_surface: Color,
    pub on_surface_variant: Color,
    pub surface_variant: Color,
    pub surface_inverse: Color,
    pub on_surface_inverse: Color,
    pub surface_tint: Color,
    pub secondary_container: Color,
    pub on_secondary_container: Color,
    pub outline: Color,
    pub outline_variant: Color,
    pub brand_black: Color,
    pub protein: Color,
    pub carbs: Color,
    pub fat: Color,
    pub track: Color,
}

pub const LIGHT: Palette = Palette {
    dark: false,
    primary: rgb(0xED3F64),
    on_primary: rgb(0xFFFFFF),
    background: rgb(0xF5F8FD),
    on_background: rgb(0x1C1B1F),
    surface: rgb(0xFFFFFF),
    on_surface: rgb(0x1C1B1F),
    on_surface_variant: rgb(0x5A3E3E),
    surface_variant: rgb(0xFADDE3),
    surface_inverse: rgb(0x313033),
    on_surface_inverse: rgb(0xF4EFF4),
    surface_tint: rgb(0xEDF0F6),
    secondary_container: rgb(0xEEECDE),
    on_secondary_container: rgb(0x1F182B),
    outline: rgb(0x79747E),
    outline_variant: rgb(0xC9C5D0),
    brand_black: rgb(0x242424),
    protein: rgb(0x159BFF),
    carbs: rgb(0x7A67F8),
    fat: rgb(0xF85977),
    track: Color::from_argb(0x14, 0x1C, 0x1B, 0x1F),
};

pub const DARK: Palette = Palette {
    dark: true,
    primary: rgb(0xFFA3B6),
    on_primary: rgb(0x620015),
    background: rgb(0x232528),
    on_background: rgb(0xF5F8FD),
    surface: rgb(0x0F1012),
    on_surface: rgb(0xEBECF0),
    on_surface_variant: rgb(0xC4C8CF),
    surface_variant: rgb(0x494B4F),
    surface_inverse: rgb(0xE3E4E7),
    on_surface_inverse: rgb(0x191A1C),
    surface_tint: rgb(0x444A55),
    secondary_container: rgb(0x494636),
    on_secondary_container: rgb(0xFFFCEE),
    outline: rgb(0x92969C),
    outline_variant: rgb(0x53565A),
    brand_black: rgb(0x242424),
    protein: rgb(0x159BFF),
    carbs: rgb(0x7A67F8),
    fat: rgb(0xF85977),
    track: rgb(0x242629),
};

impl Palette {
    /// Uno Material's "medium" emphasis: the colour at 64 %.
    pub fn on_surface_medium(&self) -> Color {
        alpha(self.on_surface, 163)
    }
    pub fn on_background_medium(&self) -> Color {
        alpha(self.on_background, 163)
    }
    /// The drawer's scrim.
    pub fn scrim(&self) -> Color {
        Color::from_argb(0x66, 0, 0, 0)
    }
    pub fn transparent(&self) -> Color {
        Color::from_argb(0, 0, 0, 0)
    }
}

/// Settings' theme choice, as Uno's `AppTheme`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize)]
pub enum ThemeChoice {
    #[default]
    System,
    Light,
    Dark,
}

impl ThemeChoice {
    pub const ALL: [ThemeChoice; 3] = [ThemeChoice::System, ThemeChoice::Light, ThemeChoice::Dark];
    pub fn label(self) -> &'static str {
        match self {
            ThemeChoice::System => "System",
            ThemeChoice::Light => "Light",
            ThemeChoice::Dark => "Dark",
        }
    }
}

/// `color` with alpha `a` (0 to 255).
pub fn alpha(color: Color, a: u8) -> Color {
    Color::from_argb(a, color.r, color.g, color.b)
}
