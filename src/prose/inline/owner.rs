//! One paragraph owns selection and focus reveal independently of the painted affordance.
use gfx_ui::{
    elements::TextSelectionHandle, ids::ElementId, interaction::component_event::FocusOrigin,
};
use std::{cell::Cell, rc::Rc};
#[derive(Clone)]
pub(super) struct InlineOwner {
    pub selection: TextSelectionHandle,
    pub element: ElementId,
    reveal: Rc<Cell<Option<usize>>>,
}
impl InlineOwner {
    pub fn new(selection: TextSelectionHandle, element: ElementId) -> Self {
        Self {
            selection,
            element,
            reveal: Rc::new(Cell::new(None)),
        }
    }
    pub fn reveal_target(&self) -> Option<usize> {
        self.reveal.get()
    }
    pub fn focused(&self, metadata: usize, origin: FocusOrigin) -> bool {
        // Hidden programmatic focus still reveals. Pointer focus keeps the current scroll.
        // Visible-affordance state belongs to Control and must never decide focus ownership.
        let next = (!matches!(origin, FocusOrigin::Pointer)).then_some(metadata);
        self.reveal.replace(next) != next
    }
    pub fn blurred(&self, metadata: usize) -> bool {
        if self.reveal.get() != Some(metadata) {
            return false;
        }
        self.reveal.set(None);
        true
    }
}
