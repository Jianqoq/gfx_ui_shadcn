//! Focus transitions preserve source session/Portal policies without guessing from visibility.
use super::*;
use gfx_ui::interaction::component_event::{FocusOrigin, Focused};
fn contains(ctx: &BuildContext, root: Option<ElementId>, next: Option<ElementId>) -> bool {
    root.zip(next).is_some_and(|(root, id)| {
        ctx.tree
            .node(id)
            .is_ok_and(|n| n.ancestors().any(|n| n.id() == root))
    })
}
impl<T: Clone + PartialEq + 'static> Model<T> {
    pub fn blur_to(&self, ctx: &BuildContext, next: Option<ElementId>) {
        if !contains(ctx, self.trigger_id(), next) && !contains(ctx, self.0.popup.get(), next) {
            self.reset_typing();
        }
    }
    pub fn trigger_focused(&self, ctx: &BuildContext, event: Focused) -> anyhow::Result<()> {
        if event.related_target != Some(event.id) && self.view().open.get_val() {
            let aligned = self.popup_aligned();
            let reverse = matches!(
                event.origin,
                FocusOrigin::KeyboardNavigation { reverse: true }
            ) && contains(ctx, self.0.popup.get(), event.related_target);
            if reverse {
                self.reset_typing();
                let generation = self.generation();
                // Base's reverse Portal guard first requests FocusOut, then its aligned
                // trigger focus handler requests None using the pre-transition open state.
                self.request_open(false, SelectChangeReason::FocusOut, None)?;
                if aligned && self.0.alive.get() && self.generation() == generation {
                    self.request_open(false, SelectChangeReason::None, None)?;
                }
            } else if aligned {
                self.request_open(false, SelectChangeReason::None, None)?;
            }
        }
        if self.0.alive.get() {
            self.force_mount();
        }
        Ok(())
    }
    pub(super) fn sync_selected_registration(&self, nodes: &[Node<T>], state: &SelectState<T>) {
        let index = self.selected_index(nodes, state);
        let previous = self.0.selected_index.replace(index);
        // Base's selected Item republishes its numeric registration index when reordered.
        // List navigation then retargets focus and forces nearest-edge reveal, even if the
        // selected value and currently focused native identity have not changed.
        if previous != index
            && self.0.previous_open.get()
            && state.open.get_val()
            && state.available()
            && let Some(node) = index.and_then(|index| nodes.get(index))
        {
            self.activate(node.id(), true);
            self.0.focus_request.set(Some(node.id()));
        }
    }
    pub fn take_focus(&self) -> Option<ElementId> {
        self.0.focus_request.take().filter(|id| {
            self.0.alive.get() && self.view().open.get_val() && self.active().get_val() == Some(*id)
        })
    }
    pub fn focus_received(&self, node: &super::Node<T>, reveal: bool) {
        if self.0.alive.get() && node.alive() && self.view().open.get_val() {
            self.activate(node.id(), reveal);
        }
    }
    pub fn take_reveal(&self) -> Option<gfx_ui::ids::ElementId> {
        self.0.reveal.take().filter(|id| {
            self.0.alive.get() && self.view().open.get_val() && self.active().get_val() == Some(*id)
        })
    }
}
