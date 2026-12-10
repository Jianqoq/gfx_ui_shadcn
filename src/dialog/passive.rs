//! Tooltip-only input policy on the shared native popup transaction and mount controller.
use super::{DialogChangeReason, DialogContext, PopupKind, model::Model};
use crate::bindings::Bindings;
use gfx_ui::{
    build::{BuildContext, FrameCallbackTrigger},
    ids::ElementId,
    interaction::component_event::ActivationSource,
    var::StateCell,
};
use std::{
    cell::{Cell, RefCell},
    time::Duration,
};
#[derive(Clone, Copy)]
struct FocusTask {
    id: ElementId,
    lease: u64,
    opening: bool,
}
#[derive(Clone)]
pub(crate) struct PassiveTriggerOptions {
    pub close_on_click: StateCell<bool>,
    pub focus_delay: StateCell<Duration>,
}
pub(super) struct Passive {
    pub disabled: Cell<bool>,
    pub instant: Cell<bool>,
    pub hoverable: Cell<bool>,
    pub seen: Cell<Option<(bool, bool)>>,
    pub blocked: Cell<Option<ElementId>>,
    pub reference: Cell<Option<ElementId>>,
    lost_reference: Cell<Option<ElementId>>,
    pending: Cell<Option<FocusTask>>,
    ready: Cell<bool>,
    timer: RefCell<Option<FrameCallbackTrigger>>,
}
impl Default for Passive {
    fn default() -> Self {
        Self {
            disabled: Cell::new(false),
            instant: Cell::new(false),
            hoverable: Cell::new(true),
            seen: Cell::new(None),
            blocked: Cell::new(None),
            reference: Cell::new(None),
            lost_reference: Cell::new(None),
            pending: Cell::new(None),
            ready: Cell::new(false),
            timer: RefCell::default(),
        }
    }
}
impl<P: Clone + 'static> Model<P> {
    pub(super) fn effective_open(&self) -> bool {
        self.state().open.get_val()
            && !(self.0.kind.get() == PopupKind::Tooltip && self.0.passive.disabled.get())
    }
    pub(super) fn is_passive(&self) -> bool {
        self.0.kind.get().passive() || self.is_hover_open()
    }
    pub(super) fn sync_availability(&self) -> anyhow::Result<()> {
        if !self.0.alive.get() || !self.0.kind.get().passive() {
            return Ok(());
        }
        let state = self.state();
        let pair = (state.open.get_val(), self.0.passive.disabled.get());
        let previous = self.0.passive.seen.replace(Some(pair));
        if previous == Some(pair) {
            return Ok(());
        }
        let generation = self.0.generation.get();
        if pair.0
            && previous.is_none_or(|previous| !previous.0)
            && state.trigger.get_val().is_none()
            && !state.controlled_trigger
        {
            let implicit = {
                let triggers = self.0.triggers.borrow();
                (triggers.len() == 1)
                    .then(|| {
                        triggers
                            .iter()
                            .next()
                            .map(|(id, t)| (*id, t.payload.clone()))
                    })
                    .flatten()
            };
            if let Some((id, payload)) = implicit {
                // useImplicitActiveTrigger also runs when an external open value changes, not
                // only when a trigger registers. Forward data before publishing that ownership.
                gfx_ui::var::batch(|| {
                    state.payload.set(payload);
                    state.trigger.set(Some(id));
                });
            }
        }
        if pair.0
            && let Some(id) = self.state().trigger.get_val()
        {
            self.queue_missing_reference(id);
        }
        if self.0.alive.get()
            && generation == self.0.generation.get()
            && self.state().open.get_val()
            && self.0.passive.disabled.get()
        {
            self.request(false, DialogChangeReason::Disabled, None, None, None)?;
        }
        Ok(())
    }
    pub(super) fn init_passive_focus(
        &self,
        ctx: &mut BuildContext,
        owner: ElementId,
    ) -> anyhow::Result<()> {
        if self.0.passive.timer.borrow().is_some() {
            return Ok(());
        }
        let weak = self.context();
        let timer = ctx.frame_callback(owner, move || {
            if let Ok(model) = weak.model() {
                model.0.passive.ready.set(true);
                model.invalidate();
            }
            Ok(())
        })?;
        self.0.passive.timer.replace(Some(timer));
        Ok(())
    }
    pub(super) fn queue_missing_reference(&self, id: ElementId) {
        if self.0.kind.get().passive()
            && self.state().open.get_val()
            && self.state().trigger.get_val() == Some(id)
            && !self.0.triggers.borrow().contains_key(&id)
        {
            self.0.passive.lost_reference.set(Some(id));
            self.invalidate();
        }
    }
    fn close_missing_reference(&self) -> anyhow::Result<()> {
        let Some(id) = self.0.passive.lost_reference.take() else {
            return Ok(());
        };
        let state = self.state();
        if !state.open.get_val()
            || state.trigger.get_val() != Some(id)
            || self.0.triggers.borrow().contains_key(&id)
        {
            return Ok(());
        }
        // Source defers active-trigger removal so same-input re-registration wins. Check
        // once at native preparation; a canceled proposal retains the old ownership.
        let generation = self.0.generation.get();
        let revision = state.trigger.revision();
        if self.request(false, DialogChangeReason::None, None, None, None)?
            && self.0.alive.get()
            && generation == self.0.generation.get()
            && state.trigger.revision() == revision
            && !state.controlled_trigger
        {
            state.trigger.set_if_changed(None);
        }
        Ok(())
    }
    pub(super) fn prepare_passive_focus(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        if !self.0.kind.get().passive() {
            return Ok(());
        }
        self.close_missing_reference()?;
        // Root interactions become active with accepted logical open, before the queued native
        // portal can mount. A complete input transaction may close it before that first frame.
        if !self.effective_open()
            && self.0.lifecycle.popup.get().is_none()
            && self.0.lifecycle.phase.get() == super::DialogStatus::Closed
            && self.0.passive.reference.replace(None).is_some()
        {
            // Retire only an accepted logical open cycle. A cold closed preset has not
            // unmounted a popup and must keep its caller-supplied trigger until first open.
            let state = self.state();
            if !state.controlled_trigger {
                state.trigger.set_if_changed(None);
            }
        }
        if !self.0.passive.ready.replace(false) {
            return Ok(());
        }
        let Some(FocusTask { id, lease, opening }) = self.0.passive.pending.take() else {
            return Ok(());
        };
        if self
            .0
            .triggers
            .borrow()
            .get(&id)
            .is_none_or(|entry| entry.lease != lease || entry.disabled.get_val())
        {
            return Ok(());
        }
        let focused = ctx.focused_element();
        if opening {
            let still_focused = focused.is_some_and(|focused| {
                ctx.tree
                    .node(focused)
                    .is_ok_and(|n| n.ancestors().any(|n| n.id() == id))
            });
            if still_focused && self.0.passive.blocked.get() != Some(id) {
                self.request(true, DialogChangeReason::TriggerFocus, Some(id), None, None)?;
            }
            return Ok(());
        }
        let inside = focused.is_some_and(|focused| {
            ctx.tree.node(focused).is_ok_and(|node| {
                node.ancestors().any(|n| {
                    self.0.lifecycle.popup.get() == Some(n.id())
                        || self
                            .0
                            .triggers
                            .borrow()
                            .get(&n.id())
                            .is_some_and(|entry| !entry.disabled.get_val())
                })
            })
        });
        if !inside {
            self.request(false, DialogChangeReason::TriggerFocus, None, None, None)?;
        }
        Ok(())
    }
    fn queue_passive_focus(
        &self,
        id: ElementId,
        lease: u64,
        opening: bool,
        delay: Duration,
    ) -> anyhow::Result<()> {
        self.0.passive.pending.set(None);
        self.0.passive.ready.set(false);
        anyhow::ensure!(
            self.0
                .passive
                .timer
                .borrow()
                .as_ref()
                .is_some_and(|timer| timer.request_after(delay)),
            "Passive focus deadline has retired"
        );
        self.0
            .passive
            .pending
            .set(Some(FocusTask { id, lease, opening }));
        Ok(())
    }
    pub(super) fn retire_passive(&self) {
        self.0.passive.pending.set(None);
        self.0.passive.lost_reference.set(None);
        self.0.passive.ready.set(false);
        if let Some(timer) = self.0.passive.timer.borrow().as_ref() {
            timer.cancel();
        }
    }
}
#[derive(Clone)]
pub(crate) struct PassiveLink<P: Clone + 'static> {
    context: DialogContext<P>,
    id: ElementId,
    lease: u64,
    close_on_click: StateCell<bool>,
    focus_delay: StateCell<Duration>,
}
impl<P: Clone + 'static> PassiveLink<P> {
    fn model(&self) -> Option<Model<P>> {
        let model = self.context.model().ok()?;
        let valid = model
            .0
            .triggers
            .borrow()
            .get(&self.id)
            .is_some_and(|t| t.lease == self.lease && !t.disabled.get_val());
        valid.then_some(model)
    }
    pub fn is_enabled_trigger_target(
        &self,
        related: Option<ElementId>,
        contains: impl Fn(ElementId, ElementId) -> bool,
    ) -> bool {
        let Some(related) = related else { return false };
        self.model().is_some_and(|model| {
            model
                .0
                .triggers
                .borrow()
                .iter()
                .any(|(id, entry)| !entry.disabled.get_val() && contains(related, *id))
        })
    }
    pub fn focus(&self, visible: bool, from_trigger: bool) -> anyhow::Result<()> {
        let Some(model) = self.model() else {
            return Ok(());
        };
        if model.0.inline_point.take().is_some() {
            model.publish_anchor();
        }
        if !visible {
            return Ok(());
        }
        if model.0.passive.blocked.get() == Some(self.id) {
            return Ok(());
        }
        model.0.passive.blocked.set(None);
        let delay = self.focus_delay.get_val();
        if !delay.is_zero() && !(model.state().open.get_val() && from_trigger) {
            return model.queue_passive_focus(self.id, self.lease, true, delay);
        }
        model.request(
            true,
            DialogChangeReason::TriggerFocus,
            Some(self.id),
            None,
            None,
        )?;
        Ok(())
    }
    pub fn blur(&self) -> anyhow::Result<()> {
        let Some(model) = self.model() else {
            return Ok(());
        };
        model.0.passive.blocked.set(None);
        model.queue_passive_focus(self.id, self.lease, false, Duration::ZERO)?;
        Ok(())
    }
    pub fn leave(&self) {
        if let Some(model) = self.model() {
            model.0.passive.blocked.set(None);
        }
    }
    pub fn press(&self, source: Option<ActivationSource>) -> anyhow::Result<()> {
        let Some(model) = self.model() else {
            return Ok(());
        };
        if !self.close_on_click.get_val() {
            return Ok(());
        }
        if (model.effective_open()
            || model.0.lifecycle.popup.get().is_some()
            || model.0.passive.reference.get() == Some(self.id))
            && model.state().trigger.get_val() == Some(self.id)
        {
            model.request(false, DialogChangeReason::TriggerPress, None, None, source)?;
        } else if !model.state().open.get_val() {
            model.cancel_hover_open();
        }
        Ok(())
    }
}
impl<P: Clone + 'static> DialogContext<P> {
    pub(crate) fn request_open(
        &self,
        next: bool,
        reason: DialogChangeReason,
        trigger: Option<ElementId>,
    ) -> anyhow::Result<bool> {
        self.model()?.request(next, reason, trigger, None, None)
    }
    pub(crate) fn register_passive_trigger(
        &self,
        ctx: &BuildContext,
        id: ElementId,
        payload: Option<P>,
        disabled: StateCell<bool>,
        options: PassiveTriggerOptions,
        bindings: &Bindings,
    ) -> anyhow::Result<PassiveLink<P>> {
        let model = self.validate(ctx)?;
        anyhow::ensure!(
            model.0.kind.get().passive(),
            "Passive trigger requires a Tooltip or HoverCard root"
        );
        model.register_trigger(ctx, id, payload, disabled, bindings, StateCell::new(false));
        let lease = model.0.triggers.borrow().get(&id).unwrap().lease;
        Ok(PassiveLink {
            context: self.clone(),
            id,
            lease,
            close_on_click: options.close_on_click,
            focus_delay: options.focus_delay,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tooltip_opening_is_always_passive_and_disabled_visibility_is_independent_of_raw_state() {
        let model = Model::<()>::default();
        model.0.kind.set(PopupKind::Tooltip);
        model.state().open.set(true);
        model.state().modal.set(super::super::DialogModal::Modal);
        for reason in [
            DialogChangeReason::TriggerHover,
            DialogChangeReason::TriggerFocus,
            DialogChangeReason::ImperativeAction,
        ] {
            model.0.lifecycle.reason.set(reason);
            assert!(model.is_passive());
            assert!(model.can_hover_close());
            assert!(!model.requires_document_scroll_lock());
            assert!(model.effective_open());
        }
        model.0.passive.disabled.set(true);
        assert!(!model.effective_open());
        assert!(model.state().open.get_val());
    }
    #[test]
    fn a_hover_open_accepts_both_reference_press_notifications_before_its_queued_mount() {
        use crate::dialog::{DialogEvents, model::Trigger};
        use std::rc::Rc;
        let model = Model::<()>::default();
        model.0.kind.set(PopupKind::Tooltip);
        let id = ElementId::new(1);
        model.0.triggers.borrow_mut().insert(
            id,
            Trigger {
                lease: 1,
                payload: None,
                disabled: StateCell::new(false),
                expanded: StateCell::new(false),
                geometry: None,
                inline_lines: None,
                anchor_clipped: None,
                hover: None,
            },
        );
        let events = Rc::new(RefCell::new(Vec::new()));
        let out = events.clone();
        model.0.events.replace(DialogEvents::new(move |open, e| {
            out.borrow_mut().push((open, e.reason));
            Ok(())
        }));
        let link = PassiveLink {
            context: model.context(),
            id,
            lease: 1,
            close_on_click: StateCell::new(true),
            focus_delay: StateCell::new(Duration::ZERO),
        };
        model
            .request(true, DialogChangeReason::TriggerHover, Some(id), None, None)
            .unwrap();
        assert!(model.0.lifecycle.popup.get().is_none());
        link.press(None).unwrap();
        assert!(
            !model.state().open.get_val(),
            "a logical hover open must handle pointer down before a render frame"
        );
        link.press(Some(ActivationSource::Programmatic)).unwrap();
        assert_eq!(
            &*events.borrow(),
            &[
                (true, DialogChangeReason::TriggerHover),
                (false, DialogChangeReason::TriggerPress),
                (false, DialogChangeReason::TriggerPress)
            ]
        );
        let model = Model::<()>::default();
        model.0.kind.set(PopupKind::Tooltip);
        model
            .0
            .state
            .replace(super::super::DialogState::controlled(StateCell::new(false)));
        model.0.triggers.borrow_mut().insert(
            id,
            Trigger {
                lease: 1,
                payload: None,
                disabled: StateCell::new(false),
                expanded: StateCell::new(false),
                geometry: None,
                inline_lines: None,
                anchor_clipped: None,
                hover: None,
            },
        );
        events.borrow_mut().clear();
        let out = events.clone();
        model.0.events.replace(DialogEvents::new(move |open, e| {
            out.borrow_mut().push((open, e.reason));
            Ok(())
        }));
        let link = PassiveLink {
            context: model.context(),
            id,
            lease: 1,
            close_on_click: StateCell::new(true),
            focus_delay: StateCell::new(Duration::ZERO),
        };
        model
            .request(true, DialogChangeReason::TriggerHover, Some(id), None, None)
            .unwrap();
        link.press(None).unwrap();
        link.press(Some(ActivationSource::Programmatic)).unwrap();
        assert_eq!(
            &*events.borrow(),
            &[(true, DialogChangeReason::TriggerHover)],
            "an unaccepted controlled opening must not install reference dismissal"
        );
    }
}
