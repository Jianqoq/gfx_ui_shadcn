//! Public native equivalent of the exported toggleVariants recipe.
use crate::{
    style::{ControlColors, Style},
    theme::{Mode, Tokens, alpha},
};
use gfx_ui::Color;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToggleVariant {
    #[default]
    Default,
    Outline,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToggleSize {
    Sm,
    #[default]
    Default,
    Lg,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToggleMetrics {
    pub height: f32,
    pub font: f32,
    pub icon: f32,
    pub radius: f32,
}
pub fn metrics(style: Style, size: ToggleSize, radius: f32) -> ToggleMetrics {
    let nova = style == Style::Nova;
    let small = size == ToggleSize::Sm;
    ToggleMetrics {
        height: match size {
            ToggleSize::Sm => {
                if nova {
                    28.0
                } else {
                    32.0
                }
            }
            ToggleSize::Default => {
                if nova {
                    32.0
                } else {
                    36.0
                }
            }
            ToggleSize::Lg => {
                if nova {
                    36.0
                } else {
                    40.0
                }
            }
        },
        font: if nova && small { 12.8 } else { 14.0 },
        icon: if nova && small { 14.0 } else { 16.0 },
        radius: if !nova {
            radius * 0.8
        } else if small {
            (radius * 0.8).min(12.0)
        } else {
            radius
        },
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ToggleVisualState {
    pub hovered: bool,
    pub focus_visible: bool,
    pub pressed: bool,
    pub disabled: bool,
    pub invalid: bool,
}
pub fn colors(tokens: Tokens, variant: ToggleVariant, state: ToggleVisualState) -> ControlColors {
    let focus = state.focus_visible && !state.disabled;
    ControlColors {
        background: if state.pressed || (state.hovered && !state.disabled) {
            tokens.muted
        } else {
            Color::TRANSPARENT
        },
        foreground: tokens.foreground,
        border: if state.invalid {
            tokens.destructive
        } else if focus {
            tokens.ring
        } else if variant == ToggleVariant::Outline {
            tokens.input
        } else {
            Color::TRANSPARENT
        },
        ring: if !focus {
            Color::TRANSPARENT
        } else if state.invalid {
            alpha(
                tokens.destructive,
                if tokens.mode == Mode::Dark { 0.4 } else { 0.2 },
            )
        } else {
            alpha(tokens.ring, 0.5)
        },
    }
}
