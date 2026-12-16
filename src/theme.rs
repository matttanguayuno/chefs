//! Ladle's palette: deep pine green, mustard accent, beet for favourites, a cool pale
//! background, and a dark theme of its own.

use ferroui_base::media::Color;
use ferroui_view::rgb;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub dark: bool,
    pub background: Color,
    pub surface: Color,
    pub raised: Color,
    pub sunken: Color,
    pub border: Color,
    pub text: Color,
    pub muted: Color,
    pub primary: Color,
    pub on_primary: Color,
    pub primary_soft: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub beet: Color,
    pub beet_soft: Color,
    pub scrim: Color,
}

pub const LIGHT: Palette = Palette {
    dark: false,
    background: rgb(0xEEF3F1),
    surface: rgb(0xFFFFFF),
    raised: rgb(0xFFFFFF),
    sunken: rgb(0xE2EAE6),
    border: rgb(0xD3DDD8),
    text: rgb(0x13221D),
    muted: rgb(0x55665F),
    primary: rgb(0x1F5C4A),
    on_primary: rgb(0xFFFFFF),
    primary_soft: rgb(0xD5E7DF),
    accent: rgb(0xE0A526),
    on_accent: rgb(0x2B1E00),
    beet: rgb(0x9B2F55),
    beet_soft: rgb(0xF5DDE5),
    scrim: Color::from_argb(0x66, 0x0B, 0x16, 0x12),
};

pub const DARK: Palette = Palette {
    dark: true,
    background: rgb(0x0E1613),
    surface: rgb(0x17221E),
    raised: rgb(0x1E2B26),
    sunken: rgb(0x23322C),
    border: rgb(0x2F3F38),
    text: rgb(0xE7F0EC),
    muted: rgb(0x9AABA4),
    primary: rgb(0x74C4A3),
    on_primary: rgb(0x05201A),
    primary_soft: rgb(0x1F3B31),
    accent: rgb(0xF0BE4A),
    on_accent: rgb(0x2B1E00),
    beet: rgb(0xE77FA4),
    beet_soft: rgb(0x3D1F2B),
    scrim: Color::from_argb(0x99, 0x00, 0x00, 0x00),
};

/// The theme the user picked in Settings.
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

/// A colour from `#rrggbb` text in the catalogue.
pub fn hex(text: &str) -> Color {
    Color::parse(text).unwrap_or(rgb(0x888888))
}

/// `color` mixed toward `other` by `t` (0 to 1).
pub fn mix(color: Color, other: Color, t: f64) -> Color {
    let m = |a: u8, b: u8| (a as f64 + (b as f64 - a as f64) * t).round() as u8;
    Color::from_rgb(m(color.r, other.r), m(color.g, other.g), m(color.b, other.b))
}

/// `color` with alpha `a` (0 to 255).
pub fn alpha(color: Color, a: u8) -> Color {
    Color::from_argb(a, color.r, color.g, color.b)
}
