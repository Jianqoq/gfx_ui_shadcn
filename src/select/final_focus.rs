//! Authored focus return for the Select popup, independent of its selection result.
use gfx_ui::{ids::ElementId, interaction::PointerDevice};
use std::rc::Rc;

/// An interaction reported by the floating popup's close event.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SelectFocusInteraction {
    Pointer(PointerDevice),
    Keyboard,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SelectFocusTarget {
    /// Use the trigger or the previous focus owner.
    Auto,
    /// Leave focus where normal traversal or popup retirement put it.
    Preserve,
    /// Focus a native control in the popup's window.
    Target(ElementId),
}

#[derive(Clone, Default)]
pub enum SelectFinalFocus {
    /// Follow default return behavior and preserve focus that has already moved outside.
    #[default]
    Auto,
    Preserve,
    Target(ElementId),
    /// Evaluate after the popup exits. Direct item selection and application-owned
    /// closes do not publish a new floating interaction.
    Resolve(Rc<dyn Fn(Option<SelectFocusInteraction>) -> SelectFocusTarget>),
}

impl SelectFinalFocus {
    pub(super) fn resolve(&self, interaction: Option<SelectFocusInteraction>) -> SelectFocusTarget {
        match self {
            Self::Auto => SelectFocusTarget::Auto,
            Self::Preserve => SelectFocusTarget::Preserve,
            Self::Target(id) => SelectFocusTarget::Target(*id),
            Self::Resolve(resolve) => resolve(interaction),
        }
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct CloseFocus {
    pub interaction: Option<SelectFocusInteraction>,
    pub forward_tab: bool,
}

impl CloseFocus {
    pub fn new(interaction: Option<SelectFocusInteraction>) -> Self {
        Self {
            interaction,
            forward_tab: false,
        }
    }
}
