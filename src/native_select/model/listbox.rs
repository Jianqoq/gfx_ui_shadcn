//! Inline multiple selection has a moving end, a fixed range origin and a separate Space mode.
use super::*;
use std::collections::HashSet;

impl Model {
    pub fn outlined_option(&self) -> Option<ElementId> {
        let view = &self.0.view;
        if view.multiple.get_val() && view.focused.get_val() && self.0.listbox.toggle_on_space.get()
        {
            self.0.listbox.cursor.get()
        } else {
            None
        }
    }
}

#[derive(Default)]
pub(super) struct Listbox {
    pub cursor: Cell<Option<ElementId>>,
    pub toggle_on_space: Cell<bool>,
    anchor: Cell<Option<ElementId>>,
    preserved: RefCell<HashSet<ElementId>>,
}

impl Listbox {
    pub fn reset(&self) {
        self.cursor.set(None);
        self.toggle_on_space.set(false);
        self.start_range(None);
    }

    pub fn withdraw(&self, id: ElementId) {
        if self.cursor.get() == Some(id) {
            self.cursor.set(None);
        }
        if self.anchor.get() == Some(id) {
            self.start_range(None);
        } else {
            self.preserved.borrow_mut().remove(&id);
        }
    }

    pub fn start_range(&self, anchor: Option<ElementId>) {
        self.anchor.set(anchor);
        self.preserved.borrow_mut().clear();
    }

    // Before the first key movement the first selected option is the implicit anchor.
    // An empty listbox instead starts the range at the first cursor destination.
    pub fn ensure_anchor(&self, selection: &Selection<ElementId>, target: ElementId) {
        if self.anchor.get().is_none() {
            let initial = selection.index().map(|i| selection.options[i].key);
            self.start_range(initial.or(Some(target)));
        }
    }

    // An additive gesture preserves its original options when Shift contracts the range.
    // Keep identities, since duplicate values and live insertion can change value/index mappings.
    pub fn additive_range(&self, selection: &Selection<ElementId>, anchor: ElementId) {
        self.start_range(Some(anchor));
        self.preserved.borrow_mut().extend(
            selection
                .options
                .iter()
                .filter(|o| o.selected)
                .map(|o| o.key),
        );
    }

    pub fn extend(&self, selection: &mut Selection<ElementId>, end: usize) {
        self.ensure_anchor(selection, selection.options[end].key);
        let start = selection
            .options
            .iter()
            .position(|o| Some(o.key) == self.anchor.get())
            .unwrap_or(end);
        let range = start.min(end)..=start.max(end);
        let preserved = self.preserved.borrow();
        for (i, o) in selection.options.iter_mut().enumerate() {
            if !o.disabled() && !o.hidden {
                o.selected = range.contains(&i) || preserved.contains(&o.key);
                o.dirty = true;
            }
        }
    }

    pub fn select_all(&self, selection: &mut Selection<ElementId>) -> Option<ElementId> {
        let first = selection
            .options
            .iter()
            .find(|o| !o.disabled() && !o.hidden)?
            .key;
        self.additive_range(selection, first);
        let mut last = first;
        for o in &mut selection.options {
            if !o.disabled() && !o.hidden {
                o.selected = true;
                o.dirty = true;
                last = o.key;
            }
        }
        self.cursor.set(Some(last));
        Some(last)
    }
}
