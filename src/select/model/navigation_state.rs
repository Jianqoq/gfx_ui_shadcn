//! Numeric registration and navigation slots are independent of the actual native focus owner.
use super::*;
use gfx_ui::layout::LayoutTree;
impl<T: Clone + PartialEq + 'static> Model<T> {
    pub(super) fn sync_value_index(&self, nodes: &[Node<T>], state: &SelectState<T>) {
        let snapshot = (
            self.generation(),
            state.value.revision(),
            state.open.get_val(),
            state.value.get_ref().multiple(),
        );
        let previous = self.0.index_snapshot.replace(Some(snapshot));
        if previous.is_some_and(|old| old.3 != snapshot.3) {
            self.invalidate_registration();
        }
        if previous != Some(snapshot) && !snapshot.2 {
            let index = self.selected_index(nodes, state);
            if self.0.alive.get()
                && self.generation() == snapshot.0
                && state.value.revision() == snapshot.1
            {
                self.0.selected_index.set(index);
            }
        }
    }
    pub(super) fn invalidate_registration(&self) {
        // Item's effect depends on equality/multiple as well as its value/index. Callback-only
        // Root configuration preserves registrations; changing those dependencies reruns them.
        self.0.registrations.borrow_mut().clear();
        self.0.structure.set(None);
        self.invalidate();
    }
    pub(super) fn sync_navigation(
        &self,
        nodes: &[Node<T>],
        state: &SelectState<T>,
        registered: bool,
    ) {
        self.sync_value_index(nodes, state);
        if registered {
            let previous = self
                .0
                .registrations
                .replace(nodes.iter().map(|node| Rc::downgrade(&node.0)).collect());
            let value = state.last_selected_value(&state.value.get_ref()).cloned();
            if let Some(value) = value {
                for (index, node) in nodes.iter().enumerate() {
                    let same_registration = previous
                        .get(index)
                        .is_some_and(|old| old.ptr_eq(&Rc::downgrade(&node.0)));
                    if !same_registration && node.matches(&value, state) {
                        self.publish_selected_index(index, nodes, state);
                    }
                }
            }
        }
        // Base retains activeIndex across registration changes. Its occupant may change without
        // refocusing: real :focus paint remains attached to the independently focused native node.
        let active = self
            .0
            .active_slot
            .get()
            .and_then(|index| nodes.get(index))
            .map(Node::id);
        self.0.active.set_if_changed(active);
    }
    fn publish_selected_index(&self, index: usize, nodes: &[Node<T>], state: &SelectState<T>) {
        let previous = self.0.selected_index.replace(Some(index));
        if previous != Some(index)
            && self.0.previous_open.get()
            && state.open.get_val()
            && state.available()
        {
            let changed = self.0.active_slot.replace(Some(index)) != Some(index);
            if changed && let Some(node) = nodes.get(index) {
                self.0.reveal.set(Some(node.id()));
                self.0.focus_request.set(Some(node.id()));
            }
        }
    }
    pub(in crate::select) fn finish_initial_layout(
        &self,
        tree: &LayoutTree,
        aligned: bool,
    ) -> bool {
        // Lazy items and inherited visibility must both be committed before one-shot entry.
        // An empty or entirely hidden list still completes entry at this same boundary.
        let initial = self.0.needs_initial.replace(false);
        if initial && let Some(id) = self.initial_target(tree, self.0.opening_last.get(), aligned) {
            self.activate(id, false);
        }
        initial
    }
    pub(super) fn selected_index(
        &self,
        nodes: &[Node<T>],
        state: &SelectState<T>,
    ) -> Option<usize> {
        let value = state.last_selected_value(&state.value.get_ref()).cloned();
        value
            .as_ref()
            .and_then(|value| nodes.iter().position(|node| node.matches(value, state)))
    }
}
