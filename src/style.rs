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
            Size::Xs => (24.0, 12.0, 16.0, 12.0, true),
            Size::Sm => (
                if nova { 28.0 } else { 32.0 },
                if nova { 12.8 } else { 14.0 },
                20.0,
                if nova { 14.0 } else { 16.0 },
                true,
            ),
            Size::Default => (if nova { 32.0 } else { 36.0 }, 14.0, 20.0, 16.0, false),
            Size::Lg => (if nova { 36.0 } else { 40.0 }, 14.0, 20.0, 16.0, false),
            Size::IconXs => (24.0, 14.0, 20.0, 12.0, true),
            Size::IconSm => (if nova { 28.0 } else { 32.0 }, 14.0, 20.0, 16.0, true),
            Size::Icon => (if nova { 32.0 } else { 36.0 }, 14.0, 20.0, 16.0, false),
            Size::IconLg => (if nova { 36.0 } else { 40.0 }, 14.0, 20.0, 16.0, false),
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
            gap: if square {
                0.0
            } else if small {
                4.0
            } else {
                6.0
            },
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
pub struct ControlColors {
    pub background: Color,
    pub foreground: Color,
    pub border: Color,
    pub ring: Color,
}

pub(crate) fn input_frame_colors(
    t: Tokens,
    style: Style,
    focused: bool,
    disabled: bool,
    invalid: bool,
    sidebar: bool,
) -> ControlColors {
    let dark = t.mode == Mode::Dark;
    ControlColors {
        background: if disabled && style == Style::Nova {
            alpha(t.input, if dark { 0.8 } else { 0.5 })
        } else if dark {
            alpha(t.input, 0.3)
        } else if sidebar {
            t.background
        } else {
            Color::TRANSPARENT
        },
        foreground: t.foreground,
        border: if invalid {
            alpha(t.destructive, if dark { 0.5 } else { 1.0 })
        } else if focused && !disabled {
            t.ring
        } else {
            t.input
        },
        ring: if invalid {
            alpha(t.destructive, if dark { 0.4 } else { 0.2 })
        } else if focused && !disabled {
            alpha(t.ring, 0.5)
        } else {
            Color::TRANSPARENT
        },
    }
}

pub(crate) fn button_colors(
    t: Tokens,
    variant: Variant,
    state: Interaction,
    expanded: bool,
    invalid: bool,
) -> ControlColors {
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
            if expanded {
                t.secondary
            } else if active {
                crate::theme::mix_oklch(t.secondary, t.foreground, 0.05)
            } else {
                t.secondary
            },
            t.secondary_foreground,
            Color::TRANSPARENT,
        ),
        Variant::Outline => (
            if dark {
                // Tailwind's dark rule wins over aria-expanded, including its hover variant.
                alpha(t.input, if active { 0.5 } else { 0.3 })
            } else if expanded || active {
                t.muted
            } else {
                t.background
            },
            t.foreground,
            if dark { t.input } else { t.border },
        ),
        Variant::Ghost => (
            if dark && active {
                // The dark:hover rule has priority over the expanded state.
                alpha(t.muted, 0.5)
            } else if expanded {
                t.muted
            } else if active {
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
    let destructive = alpha(t.destructive, if dark { 0.5 } else { 1.0 });
    let border = if variant == Variant::Destructive && focused {
        alpha(t.destructive, 0.4)
    } else if invalid {
        destructive
    // In dark Outline, dark:border-input follows focus-visible:border-ring.
    } else if focused && !(dark && variant == Variant::Outline) {
        t.ring
    } else {
        border
    };
    let ring = if invalid || (variant == Variant::Destructive && focused) {
        alpha(t.destructive, if dark { 0.4 } else { 0.2 })
    } else if focused {
        alpha(t.ring, 0.5)
    } else {
        Color::TRANSPARENT
    };
    ControlColors {
        background,
        foreground,
        border,
        ring: if state.disabled {
            alpha(ring, 0.5)
        } else {
            ring
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn button_expanded_invalid_and_destructive_focus_follow_the_official_css() {
        for mode in [Mode::Light, Mode::Dark] {
            let t = Tokens::neutral(mode);
            let state = Interaction::default();
            let outline = button_colors(t, Variant::Outline, state, true, false);
            let ghost = button_colors(t, Variant::Ghost, state, true, false);
            assert_eq!(
                outline.background,
                if mode == Mode::Dark {
                    alpha(t.input, 0.3)
                } else {
                    t.muted
                }
            );
            assert_eq!(ghost.background, t.muted);
            let focused = Interaction {
                focused: true,
                ..state
            };
            let outline_focus = button_colors(t, Variant::Outline, focused, false, false);
            let outline_invalid = button_colors(t, Variant::Outline, focused, false, true);
            assert_eq!(
                outline_focus.border,
                if mode == Mode::Dark { t.input } else { t.ring }
            );
            assert_eq!(outline_focus.ring, alpha(t.ring, 0.5));
            assert_eq!(
                outline_invalid.border,
                alpha(t.destructive, if mode == Mode::Dark { 0.5 } else { 1.0 })
            );
            let hovered = Interaction {
                hovered: true,
                ..state
            };
            assert_eq!(
                button_colors(t, Variant::Ghost, hovered, true, false).background,
                alpha(t.muted, if mode == Mode::Dark { 0.5 } else { 1.0 })
            );
            let invalid = button_colors(t, Variant::Default, state, false, true);
            assert_eq!(
                invalid.border,
                alpha(t.destructive, if mode == Mode::Dark { 0.5 } else { 1.0 })
            );
            assert_eq!(
                invalid.ring,
                alpha(t.destructive, if mode == Mode::Dark { 0.4 } else { 0.2 })
            );
            let focus = button_colors(
                t,
                Variant::Destructive,
                Interaction {
                    focused: true,
                    ..state
                },
                false,
                false,
            );
            assert_eq!(focus.border, alpha(t.destructive, 0.4));
            assert_eq!(
                focus.ring,
                alpha(t.destructive, if mode == Mode::Dark { 0.4 } else { 0.2 })
            );
        }
    }
}
