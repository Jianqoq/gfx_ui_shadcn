//! Focus policy for the anchored popup, independent of selection and editor focus.

use gfx_ui::ids::ElementId;
use std::rc::Rc;

/// Interaction reported to the popup's focus resolver. Programmatic changes
/// and list-navigation opens can have no originating interaction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ComboboxFocusInteraction {
    Mouse,
    Keyboard,
}

/// Resolved focus behavior for the current popup transition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComboboxFocusTarget {
    Auto,
    Preserve,
    Target(ElementId),
}

/// Focus behavior at popup entry or release.
#[derive(Clone, Default)]
pub enum ComboboxPopupFocus {
    /// Follow the component's usual behavior for this editor location.
    #[default]
    Default,
    /// Focus the popup's default target on entry or return to the trigger on release.
    Auto,
    /// Leave the current focus owner alone.
    Preserve,
    Target(ElementId),
    /// Resolve the target for this specific opening or closing interaction.
    Resolve(Rc<dyn Fn(Option<ComboboxFocusInteraction>) -> ComboboxFocusTarget>),
}

impl ComboboxPopupFocus {
    pub(super) fn is_default(&self) -> bool {
        matches!(self, Self::Default)
    }

    pub(super) fn resolve(
        &self,
        interaction: Option<ComboboxFocusInteraction>,
    ) -> ComboboxFocusTarget {
        match self {
            Self::Default | Self::Auto => ComboboxFocusTarget::Auto,
            Self::Preserve => ComboboxFocusTarget::Preserve,
            Self::Target(id) => ComboboxFocusTarget::Target(*id),
            Self::Resolve(resolve) => resolve(interaction),
        }
    }

    // The source protects an unrelated focus owner for the boolean policy.
    // A supplied resolver is explicit even when it returns the default target.
    pub(super) fn overrides_external_focus(&self) -> bool {
        matches!(self, Self::Target(_) | Self::Resolve(_))
    }
}
