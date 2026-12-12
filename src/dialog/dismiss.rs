//! Native input dismissal and pointer boundaries for anchored surfaces.
use super::{DialogChangeReason, DialogContext, DialogStatus, PopupKind, model::Model};
use gfx_ui::{
    build::BuildContext,
    interaction::component_event::{DismissRequested, DismissSource},
    scene::{
        event_ctx::{DismissPointerEvent, DismissScopeOptions, EventCtx},
        focus_scope::FocusScopeReturnFocus,
    },
    var::batch,
};

impl<P: Clone + 'static> DialogContext<P> {
    pub(crate) fn dismiss_from_event(
        &self,
        event: &mut EventCtx<DismissRequested>,
    ) -> anyhow::Result<()> {
        let model = self.model()?;
        let kind = model.0.kind.get();
        if let PopupKind::MenuBar(bar) = kind
            && matches!(event.event.source, DismissSource::FocusOut { .. })
            && let Some(focused) = event.focused_element()
            && (focused == bar
                || event
                    .build_context()?
                    .tree
                    .node(focused)
                    .is_ok_and(|node| node.ancestors().any(|ancestor| ancestor.id() == bar)))
        {
            // Peer triggers are part of the same composite even while a popup owns focus.
            return Ok(());
        }
        let Some(reason) = model.dismiss_reason(event.event.source, event.focused_element()) else {
            return Ok(());
        };
        if matches!(kind, PopupKind::MenuBar(_)) {
            return batch(|| model.request_dismiss(reason));
        }
        if kind != PopupKind::ContextMenu || reason != DialogChangeReason::OutsidePress {
            return model.request_dismiss(reason);
        }

        // Descendant close observers need the committed reason. Complete the parent's
        // dismissal transaction before delivering notifications about its open state.
        batch(|| model.request_dismiss(reason))?;
        let lifecycle = &model.0.lifecycle;
        if !model.effective_open()
            && let Some(popup) = lifecycle.popup.get()
        {
            // When an outside press closes the root, its matching release can open a
            // new menu before another frame. Release the scope while preserving return focus.
            event.suspend_focus_scope(popup, FocusScopeReturnFocus::None);
            event.deactivate_dismiss_scope(popup);
            lifecycle.scope_options.take();
            lifecycle.dismiss_options.take();
        }
        Ok(())
    }

    pub(crate) fn close_reason(&self) -> DialogChangeReason {
        self.model()
            .ok()
            .filter(|model| !model.effective_open())
            .map_or(DialogChangeReason::None, |model| {
                model.0.lifecycle.reason.get_val()
            })
    }
}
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
    pub(super) fn dismiss_scope_options(&self) -> Option<DismissScopeOptions> {
        let l = &self.0.lifecycle;
        let kind = self.0.kind.get();
        let separate_scope = match kind {
            PopupKind::Dialog => false,
            PopupKind::Drawer => self.effective_modal() != super::DialogModal::Modal,
            _ => true,
        };
        // A visible menu owns outside presses even while its children are committing.
        // Waiting for initial focus allowed the first press to reach the page underneath.
        let active = match l.phase.get() {
            DialogStatus::Mounting => kind.menu() && l.mount_observed.get(),
            DialogStatus::Entering | DialogStatus::Open => true,
            _ => false,
        };
        if !separate_scope || !active || !self.effective_open() {
            return None;
        }
        Some(DismissScopeOptions {
            dismiss_on_outside_pointer: !self.pointer_dismissal_disabled(),
            consume_outside_pointer: matches!(
                kind,
                PopupKind::Menu | PopupKind::MenuBar(_) | PopupKind::ContextMenu
            ) && self.effective_modal() == super::DialogModal::Modal,
            restore_focus: false,
            outside_pointer_event: if kind.passive()
                || kind.menu()
                || self.effective_modal() == super::DialogModal::TrapFocus
            {
                DismissPointerEvent::Press
            } else {
                DismissPointerEvent::Click
            },
            ..Default::default()
        })
    }

    pub(super) fn sync_dismiss_scope(&self, ctx: &mut BuildContext) {
        let l = &self.0.lifecycle;
        let Some(popup) = l.popup.get() else { return };
        let Some(options) = self.dismiss_scope_options() else {
            if l.dismiss_options.take().is_some() {
                ctx.deactivate_dismiss_scope(popup);
            }
            return;
        };
        if (l.dismiss_options.get() != Some(options) || self.0.dismiss_dirty.get())
            && ctx.activate_dismiss_scope(popup, options)
        {
            // Replace peers only on policy/ownership changes, not on motion or resize samples.
            let modal = self.effective_modal() == super::DialogModal::Modal;
            let active = self.state().trigger.get_val();
            let bar = match self.0.kind.get() {
                PopupKind::MenuBar(bar) => Some(bar),
                _ => None,
            };
            ctx.set_dismiss_scope_pointer_targets(
                popup,
                bar.into_iter().chain(
                    self.0
                        .triggers
                        .borrow()
                        .iter()
                        .filter(|(id, trigger)| {
                            self.0.kind.get() != PopupKind::ContextMenu
                                && !trigger.disabled.get_val()
                                && (!(modal || self.0.kind.get() == PopupKind::Tooltip)
                                    || Some(**id) == active)
                        })
                        .map(|(id, _)| *id),
                ),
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
