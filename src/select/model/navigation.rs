//! Pinned list navigation, entry and active item policy.
use super::*;
use gfx_ui::input::NamedKey;
impl<T: Clone + PartialEq + 'static> Model<T> {
    pub fn navigate_trigger(&self, key: NamedKey) -> anyhow::Result<Option<ElementId>> {
        let state = self.state()?;
        if !state.available() {
            return Ok(None);
        }
        if state.open.get_val() {
            return Ok(self.navigate(self.active().get_val(), key));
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
    pub fn initial_target(&self, last: bool) -> Option<ElementId> {
        let nodes = self.members();
        let state = self.state().ok()?;
        if !state.available() {
            return None;
        }
        if let Some(index) = self.0.selected_index.get() {
            return nodes.get(index).map(Node::id);
        }
        if last {
            nodes.iter().rev().find(|node| !node.disabled())
        } else {
            nodes.iter().find(|node| !node.disabled())
        }
        .map(Node::id)
    }
    pub fn target(&self, current: Option<ElementId>, key: NamedKey) -> Option<ElementId> {
        let nodes = self.members();
        if nodes.is_empty() {
            return None;
        }
        let at = current.and_then(|id| nodes.iter().position(|n| n.id() == id));
        let i = match key {
            NamedKey::Home => 0,
            NamedKey::End => nodes.len() - 1,
            NamedKey::ArrowDown => at.map_or(0, |n| (n + 1).min(nodes.len() - 1)),
            NamedKey::ArrowUp => at.map_or(nodes.len() - 1, |n| n.saturating_sub(1)),
            _ => return None,
        };
        Some(nodes[i].id())
    }
    pub fn navigate(&self, current: Option<ElementId>, key: NamedKey) -> Option<ElementId> {
        if !self.state().ok()?.available() || !self.view().open.get_val() {
            return None;
        }
        let target = self.target(current, key)?;
        self.activate(target, true);
        Some(target)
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
