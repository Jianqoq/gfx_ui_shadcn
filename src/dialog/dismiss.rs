//! Anchored popovers dismiss without taking ownership of the outside control's real click.
use super::{DialogStatus, PopupKind, model::Model};
use gfx_ui::{
    build::BuildContext,
    scene::event_ctx::{DismissPointerEvent, DismissScopeOptions},
};
impl<P: Clone + 'static> Model<P> {
    pub(super) fn request_dismiss(&self, reason: super::DialogChangeReason) -> anyhow::Result<()> {
        if !self.state().open.get_val() {
            return Ok(());
        }
        let generation = self.0.generation.get();
        let command = self.0.command.get();
        let accepted = self.request(false, reason, None, None, None)?;
        // Base Tooltip's sloppy mouse dismissal handles pointerdown, then compatibility
        // mousedown. The latter remains observable if controlled/canceled state stays open.
        // A native press has one delivery: preserve both source phases before target activation,
        // while an accepted uncontrolled close or a reentrant replacement stops this sequence.
        if self.0.kind.get().passive()
            && reason == super::DialogChangeReason::OutsidePress
            && self.effective_open()
            && self.0.alive.get()
            && generation == self.0.generation.get()
            && self.0.command.get() == command.wrapping_add(u64::from(accepted))
        {
            self.request(false, reason, None, None, None)?;
        }
        Ok(())
    }
    pub(super) fn sync_dismiss_scope(&self, ctx: &mut BuildContext) {
        let l = &self.0.lifecycle;
        let Some(popup) = l.popup.get() else { return };
        let active = self.0.kind.get() != PopupKind::Dialog
            && self.effective_open()
            && matches!(l.phase.get(), DialogStatus::Entering | DialogStatus::Open);
        if !active {
            if l.dismiss_options.take().is_some() {
                ctx.deactivate_dismiss_scope(popup);
            }
            return;
        }
        let options = DismissScopeOptions {
            dismiss_on_outside_pointer: !self.pointer_dismissal_disabled(),
            consume_outside_pointer: self.0.kind.get() == PopupKind::Menu
                && self.effective_modal() == super::DialogModal::Modal,
            restore_focus: false,
            outside_pointer_event: if self.0.kind.get().passive()
                || self.0.kind.get().menu()
                || self.effective_modal() == super::DialogModal::TrapFocus
            {
                DismissPointerEvent::Press
            } else {
                DismissPointerEvent::Click
            },
            ..Default::default()
        };
        if (l.dismiss_options.get() != Some(options) || self.0.dismiss_dirty.get())
            && ctx.activate_dismiss_scope(popup, options)
        {
            // Replace peers only on policy/ownership changes, not on motion or resize samples.
            let modal = self.effective_modal() == super::DialogModal::Modal;
            let active = self.state().trigger.get_val();
            ctx.set_dismiss_scope_pointer_targets(
                popup,
                self.0
                    .triggers
                    .borrow()
                    .iter()
                    .filter(|(id, trigger)| {
                        !trigger.disabled.get_val()
                            && (!(modal || self.0.kind.get() == PopupKind::Tooltip)
                                || Some(**id) == active)
                    })
                    .map(|(id, _)| *id),
            );
            l.dismiss_options.set(Some(options));
            self.0.dismiss_dirty.set(false);
        }
    }
}

impl<P: Clone + 'static> Model<P> {
    pub(super) fn register_close(
        &self,
        ctx: &BuildContext,
        id: gfx_ui::ids::ElementId,
        bindings: &crate::bindings::Bindings,
    ) {
        let Some(popup) = self.0.lifecycle.popup.get() else {
            return;
        };
        if !ctx
            .tree
            .node(id)
            .is_ok_and(|node| id == popup || node.ancestors().any(|n| n.id() == popup))
        {
            return;
        }
        let lease = self.0.next_lease.get().wrapping_add(1);
        self.0.next_lease.set(lease);
        self.0.close_parts.borrow_mut().insert(id, lease);
        self.invalidate();
        let context = self.context();
        bindings.on_retire(move || {
            if let Ok(model) = context.model()
                && model.0.close_parts.borrow().get(&id) == Some(&lease)
            {
                model.0.close_parts.borrow_mut().remove(&id);
                model.invalidate();
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dialog::{DialogChangeReason, DialogEvents, DialogState};
    use gfx_ui::var::StateCell;
    use std::{cell::Cell, rc::Rc};
    #[test]
    fn tooltip_outside_mouse_phases_preserve_controlled_and_canceled_proposals() {
        for (controlled, canceled, count) in [(false, false, 1), (true, false, 2), (false, true, 2)]
        {
            let model = Model::<()>::default();
            model.0.kind.set(PopupKind::Tooltip);
            model.0.state.replace(if controlled {
                DialogState::controlled(StateCell::new(true))
            } else {
                DialogState::new(true)
            });
            let calls = Rc::new(Cell::new(0));
            let output = calls.clone();
            model.0.events.replace(DialogEvents::new(move |open, e| {
                assert!(!open);
                assert_eq!(e.reason, DialogChangeReason::OutsidePress);
                output.set(output.get() + 1);
                if canceled {
                    e.cancel();
                }
                Ok(())
            }));
            model
                .request_dismiss(DialogChangeReason::OutsidePress)
                .unwrap();
            assert_eq!(calls.get(), count);
            assert_eq!(model.state().open.get_val(), controlled || canceled);
        }
    }
    #[test]
    fn a_reconfigured_root_cannot_receive_the_previous_outside_press_phase() {
        let model = Model::<()>::default();
        model.0.kind.set(PopupKind::Tooltip);
        model
            .0
            .state
            .replace(DialogState::controlled(StateCell::new(true)));
        let calls = Rc::new(Cell::new(0));
        let output = calls.clone();
        let root = model.clone();
        model.0.events.replace(DialogEvents::new(move |_, _| {
            output.set(output.get() + 1);
            root.0.generation.set(root.0.generation.get() + 1);
            Ok(())
        }));
        model
            .request_dismiss(DialogChangeReason::OutsidePress)
            .unwrap();
        assert_eq!(calls.get(), 1);
        model.0.events.replace(DialogEvents::default());
    }
}
