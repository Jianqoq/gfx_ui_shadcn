//! Semantic color tokens from the pinned official Neutral theme.
#[cfg(windows)]
mod font_fallback;
mod typography;
use crate::style::Style;
use gfx_ui::{
    Color,
    text::{Family, OpticalFont, OpticalFontFamily},
    var::StateCell,
};
pub(crate) use typography::ui_monospace_family;

pub const FONT_INTER: &[u8] = include_bytes!("../assets/Inter.ttf");
static INTER_OPTICAL: OpticalFontFamily = {
    let family = OpticalFontFamily::new(
        "Inter",
        32.,
        &[
            OpticalFont::new(16., "Shadcn Optical 16"),
            OpticalFont::new(18., "Shadcn Optical 18"),
            OpticalFont::new(20., "Shadcn Optical 20"),
            OpticalFont::new(24., "Shadcn Optical 24"),
            OpticalFont::new(28., "Shadcn Optical 28"),
            OpticalFont::new(32., "Shadcn Optical 32"),
        ],
        &[include_bytes!("../assets/Shadcn-Optical.ttc")],
    );
    #[cfg(windows)]
    let family = family.with_preferred_fallbacks(&font_fallback::WindowsFallback);
    family
};
/// Default family for a shadcn window, including the bundled optical instances.
pub const FONT_FAMILY: Family = Family::Optical(&INTER_OPTICAL);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tokens {
    pub mode: Mode,
    pub radius: f32,
    pub background: Color,
    pub foreground: Color,
    pub card: Color,
    pub card_foreground: Color,
    pub popover: Color,
    pub popover_foreground: Color,
    pub primary: Color,
    pub primary_foreground: Color,
    pub secondary: Color,
    pub secondary_foreground: Color,
    pub muted: Color,
    pub muted_foreground: Color,
    pub accent: Color,
    pub accent_foreground: Color,
    pub destructive: Color,
    pub border: Color,
    pub input: Color,
    pub ring: Color,
    pub chart_1: Color,
    pub chart_2: Color,
    pub chart_3: Color,
    pub chart_4: Color,
    pub chart_5: Color,
    pub sidebar: Color,
    pub sidebar_foreground: Color,
    pub sidebar_primary: Color,
    pub sidebar_primary_foreground: Color,
    pub sidebar_accent: Color,
    pub sidebar_accent_foreground: Color,
    pub sidebar_border: Color,
    pub sidebar_ring: Color,
}

impl Tokens {
    pub fn neutral(mode: Mode) -> Self {
        match mode {
            Mode::Light => Self {
                mode,
                radius: 10.0,
                background: Color::rgba(255, 255, 255, 1.000),
                foreground: Color::rgba(10, 10, 10, 1.000),
                card: Color::rgba(255, 255, 255, 1.000),
                card_foreground: Color::rgba(10, 10, 10, 1.000),
                popover: Color::rgba(255, 255, 255, 1.000),
                popover_foreground: Color::rgba(10, 10, 10, 1.000),
                primary: Color::rgba(23, 23, 23, 1.000),
                primary_foreground: Color::rgba(250, 250, 250, 1.000),
                secondary: Color::rgba(245, 245, 245, 1.000),
                secondary_foreground: Color::rgba(23, 23, 23, 1.000),
                muted: Color::rgba(245, 245, 245, 1.000),
                muted_foreground: Color::rgba(115, 115, 115, 1.000),
                accent: Color::rgba(245, 245, 245, 1.000),
                accent_foreground: Color::rgba(23, 23, 23, 1.000),
                destructive: Color::rgba(231, 0, 11, 1.000),
                border: Color::rgba(229, 229, 229, 1.000),
                input: Color::rgba(229, 229, 229, 1.000),
                ring: Color::rgba(161, 161, 161, 1.000),
                chart_1: Color::rgba(212, 212, 212, 1.000),
                chart_2: Color::rgba(115, 115, 115, 1.000),
                chart_3: Color::rgba(82, 82, 82, 1.000),
                chart_4: Color::rgba(64, 64, 64, 1.000),
                chart_5: Color::rgba(38, 38, 38, 1.000),
                sidebar: Color::rgba(250, 250, 250, 1.000),
                sidebar_foreground: Color::rgba(10, 10, 10, 1.000),
                sidebar_primary: Color::rgba(23, 23, 23, 1.000),
                sidebar_primary_foreground: Color::rgba(250, 250, 250, 1.000),
                sidebar_accent: Color::rgba(245, 245, 245, 1.000),
                sidebar_accent_foreground: Color::rgba(23, 23, 23, 1.000),
                sidebar_border: Color::rgba(229, 229, 229, 1.000),
                sidebar_ring: Color::rgba(161, 161, 161, 1.000),
            },
            Mode::Dark => Self {
                mode,
                radius: 10.0,
                background: Color::rgba(10, 10, 10, 1.000),
                foreground: Color::rgba(250, 250, 250, 1.000),
                card: Color::rgba(23, 23, 23, 1.000),
                card_foreground: Color::rgba(250, 250, 250, 1.000),
                popover: Color::rgba(23, 23, 23, 1.000),
                popover_foreground: Color::rgba(250, 250, 250, 1.000),
                primary: Color::rgba(229, 229, 229, 1.000),
                primary_foreground: Color::rgba(23, 23, 23, 1.000),
                secondary: Color::rgba(38, 38, 38, 1.000),
                secondary_foreground: Color::rgba(250, 250, 250, 1.000),
                muted: Color::rgba(38, 38, 38, 1.000),
                muted_foreground: Color::rgba(161, 161, 161, 1.000),
                accent: Color::rgba(38, 38, 38, 1.000),
                accent_foreground: Color::rgba(250, 250, 250, 1.000),
                destructive: Color::rgba(255, 100, 103, 1.000),
                border: Color::rgba(255, 255, 255, 0.100),
                input: Color::rgba(255, 255, 255, 0.150),
                ring: Color::rgba(115, 115, 115, 1.000),
                chart_1: Color::rgba(212, 212, 212, 1.000),
                chart_2: Color::rgba(115, 115, 115, 1.000),
                chart_3: Color::rgba(82, 82, 82, 1.000),
                chart_4: Color::rgba(64, 64, 64, 1.000),
                chart_5: Color::rgba(38, 38, 38, 1.000),
                sidebar: Color::rgba(23, 23, 23, 1.000),
                sidebar_foreground: Color::rgba(250, 250, 250, 1.000),
                sidebar_primary: Color::rgba(20, 71, 230, 1.000),
                sidebar_primary_foreground: Color::rgba(250, 250, 250, 1.000),
                sidebar_accent: Color::rgba(38, 38, 38, 1.000),
                sidebar_accent_foreground: Color::rgba(250, 250, 250, 1.000),
                sidebar_border: Color::rgba(255, 255, 255, 0.100),
                sidebar_ring: Color::rgba(115, 115, 115, 1.000),
            },
        }
    }
}

impl Default for Tokens {
    fn default() -> Self {
        Self::neutral(Mode::Light)
    }
}

/// A cloneable live visual system. Component state remains independent of theme changes.
#[derive(Clone)]
pub struct Theme {
    pub tokens: StateCell<Tokens>,
    pub style: StateCell<Style>,
    pub motion: StateCell<gfx_ui::motion::MotionPolicy>,
}
impl Default for Theme {
    fn default() -> Self {
        Self::new(Mode::Light, Style::Nova)
    }
}
impl Theme {
    pub fn new(mode: Mode, style: Style) -> Self {
        Self {
            tokens: StateCell::new(Tokens::neutral(mode)),
            style: StateCell::new(style),
            motion: StateCell::new(gfx_ui::motion::MotionPolicy::Animated(
                std::time::Duration::from_millis(150),
            )),
        }
    }
    pub fn set_mode(&self, mode: Mode) {
        self.tokens.set_if_changed(Tokens::neutral(mode));
    }
}

/// Multiply alpha, preserving a translucent input instead of replacing its alpha.
pub(crate) fn alpha(mut color: Color, opacity: f32) -> Color {
    color.a = (f32::from(color.a) * opacity).round() as u8;
    color
}

fn linear(v: u8) -> f64 {
    let x = f64::from(v) / 255.0;
    if x <= 0.04045 {
        x / 12.92
    } else {
        ((x + 0.055) / 1.055).powf(2.4)
    }
}
pub(crate) fn oklab(color: Color) -> [f64; 3] {
    let (r, g, b) = (linear(color.r), linear(color.g), linear(color.b));
    let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
    let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
    let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
    let a = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s;
    let b = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s;
    [0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s, a, b]
}
fn oklch(color: Color) -> [f64; 3] {
    let [light, a, b] = oklab(color);
    [light, a.hypot(b), b.atan2(a)]
}
fn from_oklch([light, chroma, hue]: [f64; 3], alpha: f64) -> Color {
    from_oklab([light, chroma * hue.cos(), chroma * hue.sin()], alpha)
}
pub(crate) fn from_oklab([light, a, b]: [f64; 3], alpha: f64) -> Color {
    let l = (light + 0.3963377774 * a + 0.2158037573 * b).powi(3);
    let m = (light - 0.1055613458 * a - 0.0638541728 * b).powi(3);
    let s = (light - 0.0894841775 * a - 1.291485548 * b).powi(3);
    let encode = |v: f64| {
        let x = if v <= 0.0031308 {
            12.92 * v
        } else {
            1.055 * v.powf(1.0 / 2.4) - 0.055
        };
        (x.clamp(0.0, 1.0) * 255.0).round() as u8
    };
    Color::rgba(
        encode(4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s),
        encode(-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s),
        encode(-0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s),
        alpha as f32,
    )
}
pub(crate) fn mix_oklch(a: Color, b: Color, amount: f32) -> Color {
    if amount <= 0.0 {
        return a;
    }
    if amount >= 1.0 {
        return b;
    }
    let mut left = oklch(a);
    let mut right = oklch(b);
    let t = f64::from(amount);
    if left[1] < 0.00001 {
        left[2] = right[2];
    }
    if right[1] < 0.00001 {
        right[2] = left[2];
    }
    let delta = (right[2] - left[2] + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU)
        - std::f64::consts::PI;
    let (aa, ab) = (f64::from(a.a) / 255.0, f64::from(b.a) / 255.0);
    let alpha = aa * (1.0 - t) + ab * t;
    if alpha == 0.0 {
        return Color::TRANSPARENT;
    }
    let weight = ab * t / alpha;
    from_oklch(
        [
            left[0] * (1.0 - weight) + right[0] * weight,
            left[1] * (1.0 - weight) + right[1] * weight,
            left[2] + delta * t,
        ],
        alpha,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn color_mixing_preserves_endpoints_hue_and_alpha() {
        let red = Color::rgb(240, 40, 40);
        let blue = Color::rgb(40, 40, 240);
        assert_eq!(mix_oklch(red, blue, 0.0), red);
        assert_eq!(mix_oklch(red, blue, 1.0), blue);
        let mixed = mix_oklch(red, blue, 0.5);
        assert!(mixed.r > mixed.g && mixed.b > mixed.g);
        assert_eq!(
            mix_oklch(Color::TRANSPARENT, Color::TRANSPARENT, 0.5),
            Color::TRANSPARENT
        );
        assert_eq!(mix_oklch(Color::WHITE, Color::BLACK, 0.5).r, 99);
    }
}
