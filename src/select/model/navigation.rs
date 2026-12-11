//! Pinned list navigation, entry and active item policy.
use super::*;
use gfx_ui::{
    input::{Key, ModifiersState, NamedKey},
    interaction::keyboard::input::KeyInput,
    layout::{LayoutNode, LayoutTree},
    scene::event_ctx::EventCtx,
};
impl<T: Clone + PartialEq + 'static> Model<T> {
    pub fn navigate_trigger(
        &self,
        tree: &LayoutTree,
        key: NamedKey,
    ) -> anyhow::Result<Option<ElementId>> {
        let state = self.state()?;
        if !state.available() {
            return Ok(None);
        }
        if state.open.get_val() {
            return Ok(self.navigate(tree, None, key));
        }
        // The reference hook only opens on main-axis arrows. Home/End belong to the open list.
        if !matches!(key, NamedKey::ArrowUp | NamedKey::ArrowDown) {
            return Ok(None);
        }
        let generation = self.0.generation.get();
        if self.request_open(
            true,
            SelectChangeReason::ListNavigation,
            Some(ActivationSource::Keyboard),
        )? && self.0.generation.get() == generation
        {
            self.0.opening_last.set(key == NamedKey::ArrowUp);
        }
        Ok(None)
    }
    pub(super) fn initial_target(
        &self,
        tree: &LayoutTree,
        last: bool,
        aligned: bool,
    ) -> Option<ElementId> {
        let nodes = self.members();
        let state = self.state().ok()?;
        if !state.available() {
            return None;
        }
        if let Some(index) = self.0.selected_index.get() {
            return nodes.get(index).map(Node::id);
        }
        if self.0.opening_pointer.get().is_some() {
            // The source's list navigation leaves an unselected pointer opening on the Popup.
            // Selected-text placement explicitly highlights the first row after measuring it.
            return nodes
                .first()
                .filter(|node| {
                    aligned && state.highlight_item_on_hover.get_val() && node.visible(tree)
                })
                .map(Node::id);
        }
        let mut eligible = nodes
            .iter()
            .filter(|node| !node.disabled() && node.visible(tree));
        if last {
            eligible.next_back()
        } else {
            eligible.next()
        }
        .map(Node::id)
    }
    pub fn target(
        &self,
        tree: &LayoutTree,
        current: Option<ElementId>,
        key: NamedKey,
    ) -> Option<ElementId> {
        let nodes = self.members();
        let at = current.and_then(|id| nodes.iter().position(|n| n.id() == id));
        let visible = |node: &&Node<T>| node.visible(tree);
        let target = match key {
            NamedKey::Home | NamedKey::ArrowDown => {
                let start = if key == NamedKey::Home {
                    0
                } else {
                    at.map_or(0, |index| index + 1)
                };
                nodes[start..]
                    .iter()
                    .find(visible)
                    .or_else(|| nodes[..start].iter().rev().find(visible))
            }
            NamedKey::End | NamedKey::ArrowUp => {
                let end = if key == NamedKey::End {
                    nodes.len()
                } else {
                    at.unwrap_or(nodes.len())
                };
                nodes[..end]
                    .iter()
                    .rev()
                    .find(visible)
                    .or_else(|| nodes[end..].iter().find(visible))
            }
            _ => None,
        };
        target.map(Node::id)
    }
    pub fn navigate(
        &self,
        tree: &LayoutTree,
        focused_item: Option<ElementId>,
        key: NamedKey,
    ) -> Option<ElementId> {
        if !self.state().ok()?.available() || !self.view().open.get_val() {
            return None;
        }
        // The active slot can differ from the focused item after typeahead or a live reorder.
        // With focus on the Popup/Trigger itself the source starts from the corresponding edge.
        let old = self.0.active.get_val();
        let current = focused_item.map(|id| old.unwrap_or(id));
        let Some(target) = self.target(tree, current, key) else {
            self.clear_highlight();
            return None;
        };
        self.activate(target, true);
        (old != Some(target)).then_some(target)
    }
    pub fn handle_list_key(
        &self,
        event: &mut EventCtx<'_, KeyInput>,
        modifiers: ModifiersState,
        focused_item: Option<ElementId>,
    ) -> anyhow::Result<bool> {
        self.use_keyboard_navigation();
        if let Some(c) = self.character(&event.event.logical_key, modifiers) {
            if let Some(id) = self.typeahead(c)?
                && self.is_item_visible(event.build_context()?.tree, id)
            {
                event.request_focus(id);
            }
            return Ok(true);
        }
        let Key::Named(
            key @ (NamedKey::ArrowUp | NamedKey::ArrowDown | NamedKey::Home | NamedKey::End),
        ) = event.event.logical_key
        else {
            return Ok(false);
        };
        if let Some(id) = self.navigate(event.build_context()?.tree, focused_item, key) {
            event.request_focus(id);
        }
        Ok(true)
    }
    pub fn is_item_visible(&self, tree: &LayoutTree, id: ElementId) -> bool {
        self.0
            .nodes
            .borrow()
            .get(&id)
            .and_then(Weak::upgrade)
            .map_or_else(|| has_layout(tree, id), |node| Node(node).visible(tree))
    }
    pub fn sync_active_tab_stop(&self, tree: &LayoutTree) {
        let Some(id) = self.0.active.get_val() else {
            return;
        };
        if let Some(entry) = self.0.nodes.borrow().get(&id).and_then(Weak::upgrade) {
            let node = Node(entry);
            node.set_tab_stop(node.visible(tree));
        }
    }
    pub(super) fn activate(&self, id: ElementId, reveal: bool) {
        self.0.active_slot.set(
            self.0
                .order
                .borrow()
                .iter()
                .position(|candidate| *candidate == id),
        );
        let changed =
            self.0.active.get_val() != Some(id) || (reveal && self.0.reveal.get() != Some(id));
        self.0.active.set_if_changed(Some(id));
        if reveal {
            self.0.reveal.set(Some(id));
        }
        if changed {
            self.invalidate();
        }
    }
    pub fn active(&self) -> StateCell<Option<ElementId>> {
        self.0.active.clone()
    }
    pub fn highlight(&self, node: &Node<T>) {
        if node.alive()
            && self.0.view.open.get_val()
            && self.state().is_ok_and(|state| state.available())
        {
            self.activate(node.id(), false)
        }
    }
    pub fn entry_target(&self) -> Option<ElementId> {
        self.state()
            .ok()?
            .available()
            .then(|| self.active().get_val())
            .flatten()
    }
    pub fn clear_highlight(&self) {
        if self.0.active_slot.take().is_some() || self.0.active.get_val().is_some() {
            self.0.active.set(None);
            self.invalidate();
        }
    }
}

pub(in crate::select) fn has_layout(tree: &LayoutTree, id: ElementId) -> bool {
    tree.node(id)
        .is_ok_and(|node| node.ancestors().all(LayoutNode::is_visible))
}
