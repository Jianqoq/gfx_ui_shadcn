//! Pinned Nova and Vega use the same Badge declarations.
use super::BadgeVariant;
use crate::{
    style::ControlColors,
    theme::{Mode, Tokens, alpha},
};
use gfx_ui::Color;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BadgeVisualState {
    pub anchor: bool,
    pub hovered: bool,
    pub focus_visible: bool,
    pub invalid: bool,
}

/// The typed counterpart of badgeVariants, shared by the convenience and render-root APIs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BadgeRecipe {
    pub variant: BadgeVariant,
}

pub fn badge_variants(variant: BadgeVariant) -> BadgeRecipe {
    BadgeRecipe { variant }
}

impl BadgeRecipe {
    /// The installed rounded-4xl rule scales the theme radius.
    pub fn radius(self, tokens: Tokens) -> f32 {
        (tokens.radius * 2.6).max(0.0)
    }

    pub fn colors(
        self,
        tokens: Tokens,
        inherited: Color,
        state: BadgeVisualState,
    ) -> ControlColors {
        use BadgeVariant::*;
        let dark = tokens.mode == Mode::Dark;
        let anchor_hover = state.anchor && state.hovered;
        let (background, foreground) = match self.variant {
            Default => (
                alpha(tokens.primary, if anchor_hover { 0.8 } else { 1.0 }),
                tokens.primary_foreground,
            ),
            Secondary => (
                alpha(tokens.secondary, if anchor_hover { 0.8 } else { 1.0 }),
                tokens.secondary_foreground,
            ),
            Destructive => (
                alpha(
                    tokens.destructive,
                    if dark || anchor_hover { 0.2 } else { 0.1 },
                ),
                tokens.destructive,
            ),
            Outline if anchor_hover => (tokens.muted, tokens.muted_foreground),
            Outline => (Color::TRANSPARENT, tokens.foreground),
            Ghost if state.hovered => (
                alpha(tokens.muted, if dark { 0.5 } else { 1.0 }),
                tokens.muted_foreground,
            ),
            Ghost => (Color::TRANSPARENT, inherited),
            Link => (Color::TRANSPARENT, tokens.primary),
        };
        let border = if state.invalid {
            tokens.destructive
        } else if state.focus_visible {
            tokens.ring
        } else if self.variant == Outline {
            tokens.border
        } else {
            Color::TRANSPARENT
        };
        let ring = if !state.focus_visible {
            Color::TRANSPARENT
        } else if state.invalid || self.variant == Destructive {
            alpha(tokens.destructive, if dark { 0.4 } else { 0.2 })
        } else {
            alpha(tokens.ring, 0.5)
        };
        ControlColors {
            background,
            foreground,
            border,
            ring,
        }
    }

    pub fn underline(self, hovered: bool) -> bool {
        self.variant == BadgeVariant::Link && hovered
    }

    pub fn data_variant(self) -> &'static str {
        match self.variant {
            BadgeVariant::Default => "default",
            BadgeVariant::Secondary => "secondary",
            BadgeVariant::Destructive => "destructive",
            BadgeVariant::Outline => "outline",
            BadgeVariant::Ghost => "ghost",
            BadgeVariant::Link => "link",
        }
    }
}
