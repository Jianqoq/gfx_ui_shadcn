//! Instance-local SelectTrigger paint customization; native behavior and metrics stay source-owned.
use super::SelectSize;
pub use crate::style::ControlColors;
use crate::theme::{Mode, Tokens, alpha};
use gfx_ui::{Color, var::Dependency};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct SelectTriggerVisualState {
    pub size: SelectSize,
    pub mode: Mode,
    pub hovered: bool,
    pub pressed: bool,
    /// Keyboard focus affordance, independent of actual pointer focus ownership.
    pub focus_visible: bool,
    pub disabled: bool,
    pub expanded: bool,
    pub invalid: bool,
    pub read_only: bool,
    pub placeholder: bool,
}
/// Override the resolved palette for one trigger. Hooks must be side-effect-free.
/// Theme tokens and visual state are automatic inputs; declare other state read by colors.
pub trait SelectTriggerStyle: 'static {
    fn color_dependencies(&self) -> Vec<Dependency> {
        Vec::new()
    }
    fn colors(
        &self,
        _tokens: Tokens,
        _state: SelectTriggerVisualState,
        base: ControlColors,
    ) -> ControlColors {
        base
    }
}
pub(super) fn resolve(
    tokens: Tokens,
    state: SelectTriggerVisualState,
    custom: Option<&dyn SelectTriggerStyle>,
) -> ControlColors {
    let dark = tokens.mode == Mode::Dark;
    // Preserve the pinned source palette exactly. Customization is applied afterward;
    // it does not install separate hover handlers or bypass the normal motion binding.
    let base = ControlColors {
        background: if dark {
            alpha(tokens.input, if state.hovered { 0.5 } else { 0.3 })
        } else {
            Color::TRANSPARENT
        },
        foreground: if state.placeholder {
            tokens.muted_foreground
        } else {
            tokens.foreground
        },
        border: if state.invalid {
            alpha(tokens.destructive, if dark { 0.5 } else { 1. })
        } else if state.focus_visible {
            tokens.ring
        } else {
            tokens.input
        },
        ring: if state.invalid {
            alpha(tokens.destructive, if dark { 0.4 } else { 0.2 })
        } else if state.focus_visible {
            alpha(tokens.ring, 0.5)
        } else {
            Color::TRANSPARENT
        },
    };
    custom.map_or(base, |style| style.colors(tokens, state, base))
}
