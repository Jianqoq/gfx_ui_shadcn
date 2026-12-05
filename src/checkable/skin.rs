//! Shared native palette for the pinned Checkbox and Radio styles.
use crate::{
    style::{ControlColors, Interaction},
    theme::{Mode, Tokens, alpha},
};
use gfx_ui::Color;
pub(crate) fn colors(
    t: Tokens,
    interaction: Interaction,
    selected: bool,
    invalid_primary_border: bool,
    invalid: bool,
    field_label_focus: bool,
) -> ControlColors {
    let dark = t.mode == Mode::Dark;
    let mut colors = ControlColors {
        background: if selected {
            t.primary
        } else if dark {
            alpha(t.input, 0.3)
        } else {
            Color::TRANSPARENT
        },
        foreground: if selected {
            t.primary_foreground
        } else {
            t.foreground
        },
        border: if invalid {
            if invalid_primary_border {
                t.primary
            } else {
                alpha(t.destructive, if dark { 0.5 } else { 1.0 })
            }
        } else if interaction.focused && !interaction.disabled {
            t.ring
        } else if selected {
            t.primary
        } else {
            t.input
        },
        ring: if invalid {
            alpha(
                t.destructive,
                (if dark { 0.4 } else { 0.2 }) * if interaction.disabled { 0.5 } else { 1.0 },
            )
        } else if interaction.focused && !interaction.disabled {
            alpha(t.ring, 0.5)
        } else {
            Color::TRANSPARENT
        },
    };
    if field_label_focus {
        colors.border = if selected { t.primary } else { t.input };
        colors.ring = Color::TRANSPARENT;
    }
    colors
}
