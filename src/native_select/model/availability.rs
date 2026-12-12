//! Input reads current cheap availability flags before collection/layout catches up.
use super::*;
impl Model {
    pub(super) fn availability_changed(&self) {
        self.0.availability_dirty.set(true);
        self.invalidate();
    }
    pub(super) fn refresh_availability(&self) {
        if !self.0.availability_dirty.replace(false) {
            return;
        }
        let nodes = self.0.nodes.borrow();
        let groups = self.0.groups.borrow();
        for option in &mut self.0.selection.borrow_mut().options {
            if let Some(node) = nodes
                .get(&option.key)
                .and_then(Weak::upgrade)
                .filter(|n| n.alive.get())
            {
                option.disabled = node.disabled.get_val();
                option.hidden = node.hidden.get_val();
                option.group_disabled = node.group_id.get_val().is_some_and(|id| {
                    groups
                        .get(&id)
                        .and_then(Weak::upgrade)
                        .is_none_or(|g| !g.alive.get() || g.disabled.get_val())
                });
            } else {
                // A copied input/form read can precede collection removal; a retired lease
                // never authorizes user selection or a successful submitted entry.
                option.disabled = true;
                option.hidden = true;
            }
        }
    }
}
