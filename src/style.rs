//! Official style recipes are separate from native behavior and semantic state.
use crate::theme::{Mode, Tokens, alpha};
use gfx_ui::Color;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    #[default]
    Nova,
    Vega,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Variant {
    #[default]
    Default,
    Outline,
    Secondary,
    Ghost,
    Destructive,
    Link,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Size {
    Xs,
    Sm,
    #[default]
    Default,
    Lg,
    IconXs,
    IconSm,
    Icon,
    IconLg,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ButtonMetrics {
    pub height: f32,
    pub padding: f32,
    pub gap: f32,
    pub font: f32,
    pub line: f32,
    pub icon: f32,
    pub radius: f32,
    pub square: bool,
}

impl Style {
    pub fn button(self, size: Size, radius: f32) -> ButtonMetrics {
        let nova = self == Self::Nova;
        let (height, font, line, icon, small) = match size {
            Size::Xs | Size::IconXs => (24.0, 12.0, 16.0, 12.0, true),
            Size::Sm | Size::IconSm => (
                if nova { 28.0 } else { 32.0 },
                if nova { 12.8 } else { 14.0 },
                20.0,
                if nova { 14.0 } else { 16.0 },
                true,
            ),
            Size::Default | Size::Icon => (if nova { 32.0 } else { 36.0 }, 14.0, 20.0, 16.0, false),
            Size::Lg | Size::IconLg => (if nova { 36.0 } else { 40.0 }, 14.0, 20.0, 16.0, false),
        };
        let square = matches!(
            size,
            Size::IconXs | Size::IconSm | Size::Icon | Size::IconLg
        );
        ButtonMetrics {
            height,
            font,
            line,
            icon,
            square,
            padding: if square {
                0.0
            } else if matches!(size, Size::Xs) {
                8.0
            } else {
                10.0
            },
            gap: if small { 4.0 } else { 6.0 },
            radius: match size {
                Size::Xs | Size::IconXs => (radius * 0.8).min(if nova { 10.0 } else { 8.0 }),
                Size::Sm | Size::IconSm => (radius * 0.8).min(if nova { 12.0 } else { 10.0 }),
                _ => {
                    if nova {
                        radius
                    } else {
                        radius * 0.8
                    }
                }
            },
        }
    }
    pub fn card_spacing(self, small: bool) -> f32 {
        match (self, small) {
            (Self::Nova, false) => 16.0,
            (Self::Nova, true) => 12.0,
            (Self::Vega, false) => 24.0,
            (Self::Vega, true) => 16.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Interaction {
    pub hovered: bool,
    pub pressed: bool,
    pub focused: bool,
    pub disabled: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ControlColors {
    pub background: Color,
    pub foreground: Color,
    pub border: Color,
    pub ring: Color,
}

pub(crate) fn button_colors(t: Tokens, variant: Variant, state: Interaction) -> ControlColors {
    let active = state.hovered && !state.disabled;
    let dark = t.mode == Mode::Dark;
    let (background, foreground, border) = match variant {
        Variant::Default => (
            if active {
                alpha(t.primary, 0.8)
            } else {
                t.primary
            },
            t.primary_foreground,
            Color::TRANSPARENT,
        ),
        Variant::Secondary => (
            if active {
                crate::theme::mix_oklch(t.secondary, t.foreground, 0.05)
            } else {
                t.secondary
            },
            t.secondary_foreground,
            Color::TRANSPARENT,
        ),
        Variant::Outline => (
            if dark {
                alpha(t.input, if active { 0.5 } else { 0.3 })
            } else if active {
                t.muted
            } else {
                t.background
            },
            t.foreground,
            if dark { t.input } else { t.border },
        ),
        Variant::Ghost => (
            if active {
                alpha(t.muted, if dark { 0.5 } else { 1.0 })
            } else {
                Color::TRANSPARENT
            },
            t.foreground,
            Color::TRANSPARENT,
        ),
        Variant::Destructive => (
            alpha(
                t.destructive,
                match (dark, active) {
                    (false, false) => 0.1,
                    (false, true) | (true, false) => 0.2,
                    (true, true) => 0.3,
                },
            ),
            t.destructive,
            Color::TRANSPARENT,
        ),
        Variant::Link => (Color::TRANSPARENT, t.primary, Color::TRANSPARENT),
    };
    let focused = state.focused && !state.disabled;
    ControlColors {
        background,
        foreground,
        border: if focused { t.ring } else { border },
        ring: if focused {
            alpha(t.ring, 0.5)
        } else {
            Color::TRANSPARENT
        },
    }
}
