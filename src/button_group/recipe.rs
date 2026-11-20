//! Native equivalent of the source's exported ButtonGroup orientation recipe.
use super::{ButtonGroupGeometry, Orientation};
use crate::{style::Style, theme::Tokens};
use gfx_ui::lib::taffy::FlexDirection;

/// The connected layout recipe, usable by authored surfaces as well as ButtonGroup.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ButtonGroupRecipe {
    pub orientation: Orientation,
    pub end_radius: f32,
}

pub fn button_group_variants(
    orientation: Orientation,
    style: Style,
    tokens: Tokens,
) -> ButtonGroupRecipe {
    ButtonGroupRecipe {
        orientation,
        end_radius: group_end_radius(style, tokens),
    }
}

pub(super) fn group_end_radius(style: Style, tokens: Tokens) -> f32 {
    tokens.radius * if style == Style::Nova { 1.0 } else { 0.8 }
}

impl Default for ButtonGroupRecipe {
    fn default() -> Self {
        button_group_variants(Orientation::default(), Style::default(), Tokens::default())
    }
}

impl ButtonGroupRecipe {
    pub fn flex_direction(self) -> FlexDirection {
        match self.orientation {
            Orientation::Horizontal => FlexDirection::Row,
            Orientation::Vertical => FlexDirection::Column,
        }
    }

    pub fn member_gap(self, has_nested_group: bool) -> f32 {
        if has_nested_group { 8.0 } else { 0.0 }
    }

    /// The physical join for the member's committed position among authored slotted children.
    pub fn member_geometry(self, slot: Option<(usize, usize)>) -> ButtonGroupGeometry {
        let slot = slot.filter(|(index, count)| index < count);
        ButtonGroupGeometry {
            joined: slot.is_some(),
            orientation: self.orientation,
            first: slot.is_some_and(|(index, _)| index == 0),
            last: slot.is_some_and(|(index, count)| index == count - 1),
            end_radius: self.end_radius,
        }
    }
}
