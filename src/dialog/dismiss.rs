//! Anchored popovers dismiss without taking ownership of the outside control's real click.
use super::{DialogStatus, PopupKind, model::Model};
use gfx_ui::{
    build::BuildContext,
    scene::event_ctx::{DismissPointerEvent, DismissScopeOptions},
};
impl<P: Clone + 'static> Model<P> {
    pub(super) fn sync_dismiss_scope(&self, ctx: &mut BuildContext) {
        let l = &self.0.lifecycle;
        let Some(popup) = l.popup.get() else { return };
        let active = self.0.kind.get() == PopupKind::Popover
            && self.state().open.get_val()
            && l.scope_pending.get()
            && matches!(l.phase.get(), DialogStatus::Entering | DialogStatus::Open);
        if !active {
            if l.dismiss_options.take().is_some() {
                ctx.deactivate_dismiss_scope(popup);
            }
            return;
        }
        let options = DismissScopeOptions {
            dismiss_on_outside_pointer: !self.pointer_dismissal_disabled(),
            consume_outside_pointer: false,
            restore_focus: false,
            outside_pointer_event: if self.effective_modal() == super::DialogModal::TrapFocus {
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
                        !trigger.disabled.get_val() && (!modal || Some(**id) == active)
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
