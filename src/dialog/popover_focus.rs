//! Base's pre-trigger guard and focus manager operate on the same committed focus move.
use super::{DialogChangeReason, HoverLink, PopupKind, model::Model};
use gfx_ui::{
    build::BuildContext,
    ids::ElementId,
    interaction::component_event::{Blurred, FocusOrigin},
    scene::event_ctx::EventCtx,
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
};

struct Transfer {
    from: ElementId,
    deliver: Box<dyn FnOnce(FocusOrigin) -> anyhow::Result<()>>,
}

type Receiver = Cell<Option<Transfer>>;

#[derive(Default)]
struct Receivers(RefCell<HashMap<ElementId, Weak<Receiver>>>);

// Blurred knows the destination, but only the following Focused carries the navigation
// origin. Observe the committed target without changing tab order or guessing from Shift,
// focus-ring visibility or the last pointer sample. Reuse the observer until it retires.
fn receiver(ctx: &mut BuildContext, target: ElementId) -> anyhow::Result<Rc<Receiver>> {
    let registry = ctx.window_shared(Receivers::default);
    let index = registry.upgrade().unwrap();
    if let Some(receiver) = index.0.borrow().get(&target).and_then(Weak::upgrade) {
        return Ok(receiver);
    }
    let receiver = Rc::new(Receiver::default());
    let pending = receiver.clone();
    ctx.observe_focused(target, move |event| {
        if let Some(transfer) = pending.take()
            && event.event.related_target == Some(transfer.from)
        {
            (transfer.deliver)(event.event.origin)?;
        }
        Ok(())
    })?;
    if index
        .0
        .borrow_mut()
        .insert(target, Rc::downgrade(&receiver))
        .is_none()
    {
        ctx.on_unmount(target, move |_| {
            if let Some(index) = registry.upgrade() {
                index.0.borrow_mut().remove(&target);
            }
            Ok(())
        })?;
    }
    Ok(receiver)
}

impl<P: Clone + 'static> HoverLink<P> {
    pub(crate) fn trigger_blurred(&self, event: &mut EventCtx<Blurred>) -> anyhow::Result<()> {
        let Some(model) = self.active_trigger_model() else {
            return Ok(());
        };
        let Some(target) = event.focused_element() else {
            return Ok(());
        };
        let lifecycle = &model.0.lifecycle;
        if model.0.kind.get() != PopupKind::Popover
            || !model.effective_open()
            || !lifecycle
                .scope_options
                .get()
                .is_some_and(|options| options.dismiss_on_focus_out)
            || lifecycle
                .popup
                .get()
                .is_some_and(|popup| event.is_layout_descendant(target, popup))
        {
            return Ok(());
        }
        let link = self.clone();
        let generation = model.0.generation.get();
        let command = model.0.command.get();
        let open = model.0.state.borrow().open.revision();
        let receiver = receiver(&mut event.build_context()?, target)?;
        receiver.set(Some(Transfer {
            from: event.event.id,
            deliver: Box::new(move |origin| {
                if let Some(model) = link.active_trigger_model()
                    && model.0.generation.get() == generation
                    && model.0.command.get() == command
                    && model.0.state.borrow().open.revision() == open
                {
                    model.leave_popover_trigger(target, origin)?;
                }
                Ok(())
            }),
        }));
        Ok(())
    }
}

impl<P: Clone + 'static> Model<P> {
    fn leave_popover_trigger(&self, target: ElementId, origin: FocusOrigin) -> anyhow::Result<()> {
        if !self.effective_open() || self.pointer_dismissal_disabled() {
            return Ok(());
        }
        if !matches!(origin, FocusOrigin::KeyboardNavigation { .. })
            && self.0.triggers.borrow().contains_key(&target)
        {
            // Another trigger's press is a retained switch, not a close followed by a reopen.
            return Ok(());
        }
        let generation = self.0.generation.get();
        let command = self.0.command.get();
        let state = self.state();
        let open = state.open.revision();
        let trigger = state.trigger.revision();
        let close = || self.request(false, DialogChangeReason::FocusOut, None, None, None);
        let accepted = close()?;
        let wrote_open = accepted && !state.controlled;
        // Reverse Tab first enters Base's leading guard, then FloatingFocusManager reports
        // blur of the trigger to that guard. Both proposals reach the caller, even on veto.
        // Only our own uncontrolled close may advance the open revision between phases.
        if matches!(origin, FocusOrigin::KeyboardNavigation { reverse: true })
            && self.0.alive.get()
            && self.0.generation.get() == generation
            && self.0.command.get() == command.wrapping_add(u64::from(accepted))
            && state.trigger.revision() == trigger
            && state.open.revision() == open.wrapping_add(u64::from(wrote_open))
            && (!wrote_open || !state.open.get_val())
        {
            close()?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dialog::{DialogEvents, DialogState};
    use gfx_ui::{
        build::Widget, elements::Rect, interaction::component_event::DismissSource,
        testing::with_build_context, var::StateCell,
    };

    #[test]
    fn returning_to_the_active_trigger_is_internal_only_for_popover() {
        with_build_context(|ctx| {
            let trigger = Rect::build(ctx).unwrap();
            let peer = Rect::build(ctx).unwrap();
            let model = Model::<()>::default();
            model.0.kind.set(PopupKind::Popover);
            model.state().trigger.set(Some(trigger.id()));
            let back = DismissSource::FocusOut {
                origin: FocusOrigin::KeyboardNavigation { reverse: true },
            };
            let close = Some(DialogChangeReason::FocusOut);
            assert_eq!(model.dismiss_reason(back, Some(trigger.id())), None);
            assert_eq!(model.dismiss_reason(back, Some(peer.id())), close);
            model.0.kind.set(PopupKind::Menu);
            assert_eq!(model.dismiss_reason(back, Some(trigger.id())), close);
        });
    }

    #[test]
    fn reverse_exit_preserves_controlled_proposals_but_never_closes_a_replacement() {
        with_build_context(|ctx| {
            let target = Rect::build(ctx).unwrap();
            for replace in [false, true] {
                let model = Model::<()>::default();
                model.0.kind.set(PopupKind::Popover);
                let open = StateCell::new(true);
                model.0.state.replace(DialogState::controlled(open.clone()));
                let calls = Rc::new(Cell::new(0));
                let output = calls.clone();
                model
                    .0
                    .events
                    .replace(DialogEvents::new(move |next, change| {
                        assert!(!next);
                        assert_eq!(change.reason, DialogChangeReason::FocusOut);
                        output.set(output.get() + 1);
                        if replace {
                            open.set(false);
                            open.set(true);
                        }
                        Ok(())
                    }));
                model
                    .leave_popover_trigger(
                        target.id(),
                        FocusOrigin::KeyboardNavigation { reverse: true },
                    )
                    .unwrap();
                assert!(model.effective_open());
                assert_eq!(calls.get(), if replace { 1 } else { 2 });
            }
        });
    }
}
