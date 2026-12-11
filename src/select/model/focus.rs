//! Focus transitions preserve source session/Portal policies without guessing from visibility.
use super::*;
use crate::select::SelectFocusInteraction;
use gfx_ui::{
    interaction::{
        PointerDevice,
        component_event::{FocusOrigin, Focused, HoveredOut},
    },
    scene::event_ctx::EventCtx,
};
fn contains(ctx: &BuildContext, root: Option<ElementId>, next: Option<ElementId>) -> bool {
    root.zip(next).is_some_and(|(root, id)| {
        ctx.tree
            .node(id)
            .is_ok_and(|n| n.ancestors().any(|n| n.id() == root))
    })
}
impl<T: Clone + PartialEq + 'static> Model<T> {
    pub fn use_keyboard_navigation(&self) {
        if self.0.pointer_navigation.replace(false) {
            self.observe_pointer_navigation(
                self.0.view.open.get_val() && self.state().is_ok_and(|state| state.available()),
            );
        }
    }
    pub fn leave_item(&self, event: &mut EventCtx<'_, HoveredOut>) -> anyhow::Result<()> {
        let pointer = event.pointer();
        if !self.0.view.open.get_val()
            || !self.0.pointer_navigation.get()
            || pointer.device() == PointerDevice::Touch
        {
            return Ok(());
        }
        let state = self.state()?;
        if !state.available()
            || !state.highlight_item_on_hover.get_val()
            || pointer.target.is_some_and(|id| {
                self.0
                    .nodes
                    .borrow()
                    .get(&id)
                    .and_then(Weak::upgrade)
                    .is_some()
            })
        {
            return Ok(());
        }
        // Base's relatedTarget exception applies to the option root itself. Moving to
        // another option's content through a scroll can leave the old option without
        // any mouse movement that would highlight a new one.
        self.clear_highlight();
        if let Some(popup) = self.0.popup.get()
            && event
                .focused_element()
                .is_some_and(|id| event.is_layout_descendant(id, popup))
        {
            event.request_focus_with_visibility(popup, false);
        }
        Ok(())
    }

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
                self.request_open_with_focus(
                    false,
                    SelectChangeReason::FocusOut,
                    None,
                    Some(CloseFocus::new(Some(SelectFocusInteraction::Keyboard))),
                )?;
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
    pub fn take_focus(&self) -> Option<ElementId> {
        self.0.focus_request.take().filter(|id| {
            self.0.alive.get() && self.view().open.get_val() && self.active().get_val() == Some(*id)
        })
    }
    pub fn focus_visibility(&self) -> bool {
        self.0.focus_visible.get()
    }
    pub fn popup_focused(&self, visible: bool) {
        self.0.focus_visible.set(visible);
        self.0.view.popup_focus_visible.set_if_changed(visible);
    }
    pub fn focus_received(&self, node: &super::Node<T>, reveal: bool) {
        self.0.focus_visible.set(reveal);
        if self.0.alive.get()
            && node.alive()
            && self.view().open.get_val()
            && self.state().is_ok_and(|state| state.available())
        {
            self.activate(node.id(), reveal);
        }
    }
    pub fn take_reveal(&self) -> Option<gfx_ui::ids::ElementId> {
        self.0.reveal.take().filter(|id| {
            self.0.alive.get() && self.view().open.get_val() && self.active().get_val() == Some(*id)
        })
    }
}
