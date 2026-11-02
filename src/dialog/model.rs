//! Weak same-window contexts and persistent state; widgets own the actual mount lifetime.
use super::{
    DialogChangeEvent, DialogChangeReason, DialogEvents, DialogFocusContext, DialogProps,
    DialogState, focus,
    lifecycle::{Factory, Lifecycle},
    state,
};
use crate::{bindings::Bindings, button::ButtonEvents, theme::Theme};
use gfx_ui::{
    build::BuildContext,
    ids::ElementId,
    interaction::component_event::ActivationSource,
    layout::LayoutTreeScope,
    semantics::SemanticsHandle,
    var::{StateCell, batch},
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
};

pub(super) struct Trigger<P: Clone + 'static> {
    pub lease: u64,
    pub payload: Option<P>,
    pub disabled: StateCell<bool>,
    pub expanded: StateCell<bool>,
}
pub(super) struct Inner<P: Clone + 'static> {
    pub alive: Cell<bool>,
    pub generation: Cell<u64>,
    pub command: Cell<u64>,
    pub scope: RefCell<Option<LayoutTreeScope>>,
    pub state: RefCell<DialogState<P>>,
    pub props: RefCell<DialogProps>,
    pub events: RefCell<DialogEvents<P>>,
    pub theme: Theme,
    pub lifecycle: Lifecycle,
    pub presentation: StateCell<super::Presentation>,
    pub factory: RefCell<Option<Factory<P>>>,
    pub triggers: RefCell<HashMap<ElementId, Trigger<P>>>,
    pub next_lease: Cell<u64>,
    pub popup_semantics: RefCell<Option<SemanticsHandle>>,
    pub title: Cell<Option<ElementId>>,
    pub description: Cell<Option<ElementId>>,
    pub redraw: RefCell<Option<Rc<Cell<bool>>>>,
}
pub(super) struct Model<P: Clone + 'static>(pub Rc<Inner<P>>);
impl<P: Clone + 'static> Clone for Model<P> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<P: Clone + 'static> Default for Model<P> {
    fn default() -> Self {
        Self(Rc::new(Inner {
            alive: Cell::new(true),
            generation: Cell::new(0),
            command: Cell::new(0),
            scope: RefCell::default(),
            state: RefCell::new(DialogState::default()),
            props: RefCell::new(DialogProps::default()),
            events: RefCell::new(DialogEvents::default()),
            theme: Theme::default(),
            lifecycle: Lifecycle::default(),
            presentation: StateCell::default(),
            factory: RefCell::default(),
            triggers: RefCell::default(),
            next_lease: Cell::new(0),
            popup_semantics: RefCell::default(),
            title: Cell::new(None),
            description: Cell::new(None),
            redraw: RefCell::default(),
        }))
    }
}
#[derive(Clone)]
pub struct DialogContext<P: Clone + 'static = ()>(pub(super) Weak<Inner<P>>);
impl<P: Clone + 'static> DialogContext<P> {
    pub(super) fn model(&self) -> anyhow::Result<Model<P>> {
        self.0
            .upgrade()
            .filter(|m| m.alive.get())
            .map(Model)
            .ok_or_else(|| anyhow::anyhow!("Dialog context has retired"))
    }
    pub fn is_open(&self) -> bool {
        self.model().is_ok_and(|m| m.state().open.get_val())
    }
    pub fn state(&self) -> anyhow::Result<DialogState<P>> {
        Ok(self.model()?.state())
    }
    pub fn theme(&self) -> anyhow::Result<Theme> {
        Ok(self.model()?.0.theme.clone())
    }
    pub fn popup_semantics(&self) -> Option<SemanticsHandle> {
        self.model().ok()?.0.popup_semantics.borrow().clone()
    }
    pub fn popup_id(&self) -> Option<ElementId> {
        self.model().ok()?.0.lifecycle.popup.get()
    }
    pub fn open(&self, trigger: Option<ElementId>) -> anyhow::Result<bool> {
        let m = self.model()?;
        let trigger = trigger.filter(|id| m.0.triggers.borrow().contains_key(id));
        m.request(
            true,
            DialogChangeReason::ImperativeAction,
            trigger,
            None,
            None,
        )
    }
    pub fn open_with_payload(&self, payload: P) -> anyhow::Result<bool> {
        let m = self.model()?;
        // Base Handle publishes explicit payload before notifying the open proposal, even if vetoed.
        m.state().payload.set(Some(payload));
        m.request(true, DialogChangeReason::ImperativeAction, None, None, None)
    }
    pub fn close(&self) -> anyhow::Result<bool> {
        self.model()?.request(
            false,
            DialogChangeReason::ImperativeAction,
            None,
            None,
            None,
        )
    }
    pub fn unmount(&self) -> anyhow::Result<()> {
        self.model()?.force_unmount()
    }
    pub(crate) fn validate_window(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        self.validate(ctx).map(|_| ())
    }
    pub(crate) fn register_text(
        &self,
        ctx: &BuildContext,
        id: ElementId,
        title: bool,
        bindings: &Bindings,
    ) -> anyhow::Result<()> {
        self.validate(ctx)?.register_label(id, title, bindings);
        Ok(())
    }
    pub fn close_events(&self) -> ButtonEvents {
        let context = self.clone();
        ButtonEvents::new(move |e| {
            let m = context.model()?;
            if m.state().open.get_val() {
                m.request(
                    false,
                    DialogChangeReason::ClosePress,
                    None,
                    None,
                    Some(e.event.source),
                )?;
            }
            Ok(())
        })
    }
    pub(super) fn validate(&self, ctx: &BuildContext) -> anyhow::Result<Model<P>> {
        let model = self.model()?;
        anyhow::ensure!(
            model.0.scope.borrow().as_ref() == Some(ctx.tree.scope()),
            "Dialog context belongs to another window"
        );
        Ok(model)
    }
}
impl<P: Clone + 'static> Model<P> {
    pub fn context(&self) -> DialogContext<P> {
        DialogContext(Rc::downgrade(&self.0))
    }
    pub fn state(&self) -> DialogState<P> {
        self.0.state.borrow().clone()
    }
    pub fn invalidate(&self) {
        if let Some(signal) = self.0.redraw.borrow().as_ref() {
            signal.set(true);
        }
    }
    pub fn refresh(&self) {
        let state = self.state();
        let open = state.open.get_val();
        let active = state.trigger.get_val();
        let values: Vec<_> = self
            .0
            .triggers
            .borrow()
            .iter()
            .map(|(id, t)| (*id, t.expanded.clone()))
            .collect();
        batch(|| {
            for (id, value) in values {
                value.set_if_changed(open && active == Some(id));
            }
        });
        self.invalidate();
    }
    pub fn request(
        &self,
        next: bool,
        reason: DialogChangeReason,
        trigger: Option<ElementId>,
        payload: Option<P>,
        source: Option<ActivationSource>,
    ) -> anyhow::Result<bool> {
        let state = self.state();
        let events = self.0.events.borrow().clone();
        let generation = self.0.generation.get();
        let command = self.0.command.get();
        let active = if next {
            trigger
        } else {
            trigger.or(state.trigger.get_val())
        };
        // A registered trigger with no payload explicitly clears the old payload; None here is
        // not an instruction to reuse the previous trigger's data.
        let payload =
            if next && trigger.is_some_and(|id| self.0.triggers.borrow().contains_key(&id)) {
                self.0
                    .triggers
                    .borrow()
                    .get(&trigger.unwrap())
                    .and_then(|entry| entry.payload.clone())
            } else {
                payload.or_else(|| state.payload.get_ref().clone())
            };
        let mut details = DialogChangeEvent::new(
            reason,
            active,
            payload,
            source,
            self.0.lifecycle.keep_mounted.clone(),
        );
        let accepted = state::propose(
            &state,
            next,
            &mut details,
            || {
                self.0.alive.get()
                    && self.0.generation.get() == generation
                    && self.0.command.get() == command
            },
            |next, event| match &events.on_open_change {
                Some(f) => f(next, event),
                None => Ok(()),
            },
        )?;
        if accepted {
            self.0.command.set(command.wrapping_add(1));
            self.0.lifecycle.reason.set(reason);
            self.0.lifecycle.source.set(source);
            if next {
                self.0.lifecycle.keep_mounted.set(false);
            }
            self.refresh();
        }
        Ok(accepted)
    }
    pub fn focus_context(
        &self,
        popup: ElementId,
        focused: Option<ElementId>,
    ) -> DialogFocusContext {
        DialogFocusContext {
            popup,
            focused,
            trigger: self.state().trigger.get_val(),
            reason: self.0.lifecycle.reason.get(),
            source: self.0.lifecycle.source.get(),
        }
    }
    pub fn entry_scope_options(
        &self,
        popup: ElementId,
        focused: Option<ElementId>,
    ) -> gfx_ui::scene::focus_scope::FocusScopeOptions {
        // Drop configuration borrows before invoking application focus resolvers. They may
        // publish state or replace configuration reentrantly, just like open-change callbacks.
        let policy = self.0.props.borrow().initial_focus.clone();
        let initial = policy.initial(&self.focus_context(popup, focused));
        self.0.lifecycle.initial_focus.set(initial);
        self.live_scope_options()
    }
    pub fn effective_modal(&self) -> super::DialogModal {
        if self.0.presentation.get_val().is_alert() {
            super::DialogModal::Modal
        } else {
            self.state().modal.get_val()
        }
    }
    pub fn pointer_dismissal_disabled(&self) -> bool {
        self.0.presentation.get_val().is_alert() || self.state().disable_pointer_dismissal.get_val()
    }
    pub fn live_scope_options(&self) -> gfx_ui::scene::focus_scope::FocusScopeOptions {
        focus::options(
            &self.state(),
            self.0.lifecycle.initial_focus.get(),
            self.effective_modal(),
            self.pointer_dismissal_disabled(),
        )
    }
    pub fn final_focus_target(
        &self,
        popup: ElementId,
        focused: Option<ElementId>,
        inside: bool,
    ) -> gfx_ui::scene::focus_scope::FocusScopeReturnFocus {
        let policy = self.0.props.borrow().final_focus.clone();
        policy.final_target(&self.focus_context(popup, focused), inside)
    }
    pub fn associate(&self) {
        let handle = self.0.popup_semantics.borrow().clone();
        if let Some(handle) = handle {
            match self.0.title.get() {
                Some(id) => handle.set_labelled_by([id]),
                None => handle.set_labelled_by([]),
            }
            match self.0.description.get() {
                Some(id) => handle.set_described_by([id]),
                None => handle.set_described_by([]),
            }
        }
    }
    pub fn register_label(&self, id: ElementId, title: bool, bindings: &Bindings) {
        if title {
            self.0.title.set(Some(id));
        } else {
            self.0.description.set(Some(id));
        }
        self.associate();
        let context = self.context();
        bindings.on_retire(move || {
            if let Ok(m) = context.model() {
                let slot = if title { &m.0.title } else { &m.0.description };
                if slot.get() == Some(id) {
                    slot.set(None);
                    m.associate();
                }
            }
        });
    }
    pub fn register_trigger(
        &self,
        ctx: &BuildContext,
        id: ElementId,
        payload: Option<P>,
        disabled: StateCell<bool>,
        bindings: &Bindings,
        expanded: StateCell<bool>,
    ) {
        debug_assert_eq!(self.0.scope.borrow().as_ref(), Some(ctx.tree.scope()));
        let lease = self.0.next_lease.get().wrapping_add(1);
        self.0.next_lease.set(lease);
        self.0.triggers.borrow_mut().insert(
            id,
            Trigger {
                lease,
                payload: payload.clone(),
                disabled,
                expanded: expanded.clone(),
            },
        );
        let state = self.state();
        if state.open.get_val()
            && (state.trigger.get_val() == Some(id)
                || (state.trigger.get_val().is_none() && self.0.triggers.borrow().len() == 1))
        {
            batch(|| {
                if !state.controlled_trigger {
                    state.trigger.set(Some(id));
                }
                state.payload.set(payload);
            });
        }
        self.refresh();
        let context = self.context();
        bindings.on_retire(move || {
            if let Ok(m) = context.model() {
                let matches =
                    m.0.triggers
                        .borrow()
                        .get(&id)
                        .is_some_and(|t| t.lease == lease);
                if matches {
                    m.0.triggers.borrow_mut().remove(&id);
                    m.refresh();
                }
            }
        });
    }
    pub fn trigger(&self, id: ElementId, source: ActivationSource) -> anyhow::Result<bool> {
        let entry = self
            .0
            .triggers
            .borrow()
            .get(&id)
            .map(|t| (t.disabled.clone(), t.payload.clone()));
        let Some((disabled, payload)) = entry else {
            return Ok(false);
        };
        if disabled.get_val() {
            return Ok(false);
        }
        let state = self.state();
        let next = !state.open.get_val() || state.trigger.get_val() != Some(id);
        self.request(
            next,
            DialogChangeReason::TriggerPress,
            Some(id),
            payload,
            Some(source),
        )
    }
    pub fn retire(&self) {
        self.0.alive.set(false);
        self.0
            .generation
            .set(self.0.generation.get().wrapping_add(1));
        if let Some(track) = self.0.lifecycle.animation.borrow().as_ref() {
            track.cancel();
        }
        self.0.triggers.borrow_mut().clear();
        self.0.factory.borrow_mut().take();
        self.0.events.replace(DialogEvents::default());
        if !self.0.lifecycle.scope_pending.get() {
            self.0.props.replace(DialogProps::default());
        }
        self.0.popup_semantics.borrow_mut().take();
        self.0.lifecycle.slot.borrow_mut().take();
        self.0.redraw.borrow_mut().take();
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn alert_policy_forces_modal_and_no_pointer_dismissal_without_mutating_application_state() {
        let model = super::Model::<()>::default();
        let state = model.state();
        state.open.set(true);
        state.modal.set(super::super::DialogModal::NonModal);
        state.disable_pointer_dismissal.set(false);
        model
            .0
            .presentation
            .set(super::super::Presentation::Alert { small: false });
        let options = model.live_scope_options();
        assert!(options.trap_focus);
        assert!(options.isolate_semantics);
        assert!(!options.dismiss_on_focus_out);
        assert!(options.dismiss_on_escape);
        assert!(model.requires_document_scroll_lock());
        assert!(model.pointer_dismissal_disabled());
        assert_eq!(state.modal.get_val(), super::super::DialogModal::NonModal);
        assert!(!state.disable_pointer_dismissal.get_val());
        model.0.presentation.set(super::super::Presentation::Dialog);
        assert!(!model.live_scope_options().trap_focus);
        assert!(!model.requires_document_scroll_lock());
        assert!(!model.pointer_dismissal_disabled());
    }

    use super::*;
    use gfx_ui::{build::Widget, elements::Rect, testing::with_build_context};
    #[test]
    fn an_unpayloaded_trigger_clears_the_previous_trigger_payload() {
        with_build_context(|ctx| {
            let id = Rect::build(ctx).unwrap().id();
            let model = Model::<String>::default();
            model.state().payload.set(Some("previous".to_owned()));
            model.0.triggers.borrow_mut().insert(
                id,
                Trigger {
                    lease: 1,
                    payload: None,
                    disabled: StateCell::new(false),
                    expanded: StateCell::new(false),
                },
            );
            assert!(model.trigger(id, ActivationSource::Programmatic).unwrap());
            assert!(model.state().payload.get_ref().is_none());
        });
    }
    #[test]
    fn focus_resolvers_can_replace_configuration_without_a_live_props_borrow() {
        with_build_context(|ctx| {
            let popup = Rect::build(ctx).unwrap().id();
            let model = Model::<()>::default();
            let owner = model.clone();
            model.0.props.replace(DialogProps {
                initial_focus: super::super::DialogFocus::Resolve(Rc::new(move |_| {
                    owner.0.props.replace(DialogProps::default());
                    super::super::DialogFocusTarget::Auto
                })),
                ..Default::default()
            });
            model.entry_scope_options(popup, None);
            let owner = model.clone();
            model.0.props.replace(DialogProps {
                final_focus: super::super::DialogFocus::Resolve(Rc::new(move |_| {
                    owner.0.props.replace(DialogProps::default());
                    super::super::DialogFocusTarget::None
                })),
                ..Default::default()
            });
            assert_eq!(
                model.final_focus_target(popup, None, false),
                gfx_ui::scene::focus_scope::FocusScopeReturnFocus::None
            );
        });
    }
    #[test]
    fn retired_contexts_cannot_reopen_and_callback_reconfiguration_owns_the_result() {
        let model = Model::<()>::default();
        let context = model.context();
        let owner = model.clone();
        model.0.events.replace(DialogEvents::new(move |_, _| {
            owner.retire();
            Ok(())
        }));
        assert!(!context.open(None).unwrap());
        assert!(!model.state().open.get_val());
        assert!(context.open(None).is_err());
    }
}
