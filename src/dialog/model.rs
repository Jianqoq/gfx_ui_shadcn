//! Weak same-window contexts and persistent state; widgets own the actual mount lifetime.
use super::{
    DialogChangeEvent, DialogChangeReason, DialogEvents, DialogFocusContext, DialogProps,
    DialogState, focus,
    lifecycle::{Factory, Lifecycle},
    state,
};
use crate::{
    anchored::{AnchorClipping, InlineAnchor, InlineLines, InlinePoint},
    bindings::Bindings,
    button::ButtonEvents,
    theme::Theme,
};
use gfx_ui::{
    build::BuildContext,
    ids::ElementId,
    interaction::{PointerDevice, component_event::ActivationSource},
    layout::LayoutTreeScope,
    semantics::SemanticsHandle,
    var::{State, StateCell, batch},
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
    pub geometry: Option<StateCell<Option<crate::anchored::AnchorRect>>>,
    pub inline_lines: Option<State<Option<InlineLines>>>,
    pub anchor_clipped: Option<StateCell<AnchorClipping>>,
    pub hover: Option<StateCell<super::hover::PopoverHoverOptions>>,
}
pub(super) struct Inner<P: Clone + 'static> {
    pub alive: Cell<bool>,
    pub kind: Cell<super::PopupKind>,
    pub dismiss_dirty: Cell<bool>,
    pub hover: RefCell<super::hover::Hover>,
    pub passive: super::passive::Passive,
    pub anchor: StateCell<Option<crate::anchored::AnchorRect>>,
    pub inline_anchor: State<Option<InlineAnchor>>,
    pub inline_point: Cell<Option<(ElementId, InlinePoint)>>,
    pub anchor_clipped: StateCell<AnchorClipping>,
    pub close_parts: RefCell<HashMap<ElementId, u64>>,
    pub generation: Cell<u64>,
    pub command: Cell<u64>,
    pub scope: RefCell<Option<LayoutTreeScope>>,
    pub state: RefCell<DialogState<P>>,
    pub props: RefCell<DialogProps>,
    pub events: RefCell<DialogEvents<P>>,
    pub theme: Theme,
    pub lifecycle: Lifecycle,
    pub action_family: Cell<super::ActionFamily>,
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
            kind: Cell::new(super::PopupKind::Dialog),
            dismiss_dirty: Cell::new(true),
            hover: RefCell::default(),
            passive: super::passive::Passive::default(),
            anchor: StateCell::new(None),
            inline_anchor: State::new(None),
            inline_point: Cell::new(None),
            anchor_clipped: StateCell::default(),
            close_parts: RefCell::default(),
            generation: Cell::new(0),
            command: Cell::new(0),
            scope: RefCell::default(),
            state: RefCell::new(DialogState::default()),
            props: RefCell::new(DialogProps::default()),
            events: RefCell::new(DialogEvents::default()),
            theme: Theme::default(),
            lifecycle: Lifecycle::default(),
            action_family: Cell::default(),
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
        self.model().is_ok_and(|m| m.effective_open())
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
    pub(crate) fn request_change(
        &self,
        open: bool,
        reason: DialogChangeReason,
        trigger: Option<ElementId>,
        source: Option<ActivationSource>,
    ) -> anyhow::Result<bool> {
        self.model()?.request(open, reason, trigger, None, source)
    }
    pub(crate) fn press_trigger(
        &self,
        id: ElementId,
        source: ActivationSource,
        device: PointerDevice,
    ) -> anyhow::Result<bool> {
        self.model()?.trigger(id, source, Some(device))
    }
    pub(crate) fn active_trigger_bounds(
        &self,
        id: ElementId,
    ) -> Option<crate::anchored::AnchorRect> {
        let model = self.model().ok()?;
        if !model.effective_open() || model.state().trigger.get_val() != Some(id) {
            return None;
        }
        let entries = model.0.triggers.borrow();
        let trigger = entries.get(&id).filter(|entry| !entry.disabled.get_val())?;
        trigger.geometry.as_ref()?.get_val()
    }
    pub(crate) fn set_instant_source(&self, source: Option<StateCell<bool>>) -> anyhow::Result<()> {
        self.model()?.0.lifecycle.instant_source.replace(source);
        Ok(())
    }
    pub(crate) fn pointer_within_trigger(
        &self,
        pointer: gfx_ui::interaction::WindowPointer<'_>,
    ) -> bool {
        self.model().is_ok_and(|model| {
            model.0.triggers.borrow().iter().any(|(id, entry)| {
                !entry.disabled.get_val()
                    && entry
                        .geometry
                        .as_ref()
                        .is_some_and(|geometry| geometry.get_val().is_some())
                    && pointer.is_within(*id)
            })
        })
    }
    pub(crate) fn change_reason(&self) -> DialogChangeReason {
        self.model().map_or(DialogChangeReason::None, |model| {
            model.0.lifecycle.reason.get_val()
        })
    }
    pub(crate) fn is_context_menu_root(&self) -> bool {
        self.0.upgrade().is_some_and(|model| {
            model.alive.get() && model.kind.get() == super::PopupKind::ContextMenu
        })
    }
    pub(crate) fn set_context_menu_anchor(
        &self,
        anchor: crate::anchored::AnchorRect,
    ) -> anyhow::Result<()> {
        let model = self.model()?;
        anyhow::ensure!(
            model.0.kind.get() == super::PopupKind::ContextMenu,
            "Virtual point requires a context menu"
        );
        model.0.anchor.set_if_changed(Some(anchor));
        Ok(())
    }
    pub(crate) fn register_action_trigger(
        &self,
        ctx: &BuildContext,
        id: ElementId,
        disabled: StateCell<bool>,
        expanded: StateCell<bool>,
        bindings: &Bindings,
    ) -> anyhow::Result<()> {
        self.validate(ctx)?
            .register_trigger(ctx, id, None, disabled, bindings, expanded);
        Ok(())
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
    pub(crate) fn register_anchor(
        &self,
        ctx: &BuildContext,
        id: ElementId,
        source: &StateCell<Option<crate::anchored::AnchorRect>>,
        clipped: Option<&StateCell<AnchorClipping>>,
        bindings: &Bindings,
    ) -> anyhow::Result<()> {
        let model = self.validate(ctx)?;
        let lease = {
            let mut entries = model.0.triggers.borrow_mut();
            let entry = entries
                .get_mut(&id)
                .ok_or_else(|| anyhow::anyhow!("Popover anchor is not a registered trigger"))?;
            entry.geometry = Some(source.clone());
            entry.anchor_clipped = clipped.cloned();
            entry.lease
        };
        let update = self.anchor_update(id, lease);
        let geometry_changed = update.clone();
        bindings.watch(source, move |_| geometry_changed());
        if let Some(clipped) = clipped {
            bindings.watch(clipped, move |_| update());
        }
        model.publish_anchor();
        Ok(())
    }
    pub(crate) fn register_inline_lines(
        &self,
        ctx: &BuildContext,
        id: ElementId,
        source: &State<Option<InlineLines>>,
        bindings: &Bindings,
    ) -> anyhow::Result<()> {
        let model = self.validate(ctx)?;
        let lease = {
            let mut entries = model.0.triggers.borrow_mut();
            let entry = entries.get_mut(&id).ok_or_else(|| {
                anyhow::anyhow!("Hover Card inline anchor is not a registered trigger")
            })?;
            entry.inline_lines = Some(source.clone());
            entry.lease
        };
        let update = self.anchor_update(id, lease);
        let watch = source.watch(update);
        bindings.on_retire(move || drop(watch));
        model.publish_anchor();
        Ok(())
    }
    pub(crate) fn inline_anchor(&self) -> Option<State<Option<InlineAnchor>>> {
        let model = self.model().ok()?;
        (model.0.kind.get() == super::PopupKind::HoverCard).then(|| model.0.inline_anchor.clone())
    }
    fn anchor_update(&self, id: ElementId, lease: u64) -> impl Fn() + Clone + 'static {
        let context = self.clone();
        move || {
            if let Ok(model) = context.model()
                && model
                    .0
                    .triggers
                    .borrow()
                    .get(&id)
                    .is_some_and(|t| t.lease == lease)
                && model.state().trigger.get_val() == Some(id)
            {
                model.publish_anchor();
            }
        }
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
        self.sync_hover_open();
        self.0.dismiss_dirty.set(true);
        let state = self.state();
        let open = self.effective_open();
        if !open {
            self.cancel_movement();
        }
        let active = state.trigger.get_val();
        if self.0.kind.get().passive() && open {
            self.0.passive.reference.set(active);
        }
        let values: Vec<_> = self
            .0
            .triggers
            .borrow()
            .iter()
            .map(|(id, t)| (*id, t.expanded.clone()))
            .collect();
        self.publish_anchor();
        if self.0.kind.get().menu() {
            self.associate();
        }
        batch(|| {
            for (id, value) in values {
                value.set_if_changed(open && active == Some(id));
            }
        });
        self.invalidate();
    }
    pub fn publish_anchor(&self) {
        if self.0.kind.get() == super::PopupKind::ContextMenu {
            // Base stores its virtual reference on the root. Changing or retiring a trigger
            // neither moves the open menu nor invalidates its point.
            if self.0.anchor.get_val().is_none() {
                self.0
                    .anchor
                    .set(Some(crate::anchored::AnchorRect::default()));
            }
            self.0
                .anchor_clipped
                .set_if_changed(AnchorClipping::default());
            return;
        }
        let id = self.state().trigger.get_val();
        let (bounds, clipped, inline) = {
            let triggers = self.0.triggers.borrow();
            id.and_then(|id| triggers.get(&id))
                .map(|trigger| {
                    (
                        trigger.geometry.as_ref().and_then(StateCell::get_val),
                        trigger
                            .anchor_clipped
                            .as_ref()
                            .map_or_else(AnchorClipping::default, StateCell::get_val),
                        trigger.inline_lines.as_ref().and_then(|lines| {
                            let lines = lines.get_ref().clone()?;
                            let point =
                                self.0.inline_point.get().and_then(|(owner, point)| {
                                    (Some(owner) == id).then_some(point)
                                });
                            Some(InlineAnchor { lines, point })
                        }),
                    )
                })
                .unwrap_or_default()
        };
        batch(|| {
            self.0.anchor.set_if_changed(bounds);
            self.0.anchor_clipped.set_if_changed(clipped);
            self.0.inline_anchor.set_if_changed(inline);
        });
    }
    pub fn dismiss_reason(
        &self,
        source: gfx_ui::interaction::component_event::DismissSource,
        focused: Option<ElementId>,
    ) -> Option<DialogChangeReason> {
        use gfx_ui::interaction::component_event::{DismissSource, FocusOrigin};
        match source {
            DismissSource::Escape => Some(DialogChangeReason::EscapeKey),
            DismissSource::Backdrop | DismissSource::OutsidePointer
                if !self.pointer_dismissal_disabled() =>
            {
                Some(DialogChangeReason::OutsidePress)
            }
            // The portal is projected after its trigger. Shift+Tab back to that trigger
            // stays inside Base's Popover, even though it left the physical popup subtree.
            DismissSource::FocusOut {
                origin: FocusOrigin::KeyboardNavigation { reverse: true },
            } if self.0.kind.get() == super::PopupKind::Popover
                && focused.is_some()
                && focused == self.0.state.borrow().trigger.get_val() =>
            {
                None
            }
            DismissSource::FocusOut { origin }
                if !self.pointer_dismissal_disabled()
                    && (matches!(
                        self.0.kind.get(),
                        super::PopupKind::Popover
                            | super::PopupKind::Menu
                            | super::PopupKind::MenuBar(_)
                            | super::PopupKind::Submenu
                    ) || (self.0.kind.get() == super::PopupKind::Drawer
                        && self.effective_modal() == super::DialogModal::NonModal)) =>
            {
                if !matches!(origin, FocusOrigin::KeyboardNavigation { .. })
                    && focused.is_some_and(|id| self.0.triggers.borrow().contains_key(&id))
                {
                    None
                } else {
                    Some(DialogChangeReason::FocusOut)
                }
            }
            DismissSource::FocusOut {
                origin: FocusOrigin::KeyboardNavigation { reverse: false },
            } if self.effective_modal() == super::DialogModal::NonModal
                && !self.pointer_dismissal_disabled() =>
            {
                Some(DialogChangeReason::FocusOut)
            }
            _ => None,
        }
    }
    pub fn request(
        &self,
        next: bool,
        reason: DialogChangeReason,
        trigger: Option<ElementId>,
        payload: Option<P>,
        source: Option<ActivationSource>,
    ) -> anyhow::Result<bool> {
        self.request_from_device(next, reason, trigger, payload, source, None)
    }

    fn request_from_device(
        &self,
        next: bool,
        reason: DialogChangeReason,
        trigger: Option<ElementId>,
        payload: Option<P>,
        source: Option<ActivationSource>,
        device: Option<PointerDevice>,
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
            if self.0.kind.get().passive()
                && matches!(
                    reason,
                    DialogChangeReason::EscapeKey | DialogChangeReason::TriggerPress
                )
            {
                self.0.passive.blocked.set(active);
            }
            self.0.lifecycle.reason.set(reason);
            self.0.lifecycle.source.set(source);
            self.0
                .lifecycle
                .opening_device
                .set(if next { device } else { None });
            if next {
                self.0.lifecycle.keep_mounted.set(false);
            }
            self.hover_accepted(next, reason);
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
            reason: self.0.lifecycle.reason.get_val(),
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
        let touch_default = self.0.kind.get() == super::PopupKind::Dialog
            && self.0.lifecycle.opening_device.get() == Some(PointerDevice::Touch);
        let initial = policy.initial(&self.focus_context(popup, focused), touch_default);
        self.0.lifecycle.initial_focus.set(initial);
        self.live_scope_options()
    }
    pub fn effective_modal(&self) -> super::DialogModal {
        if self.0.presentation.get_val().is_alert()
            || self.0.kind.get() == super::PopupKind::ContextMenu
        {
            super::DialogModal::Modal
        } else if self.0.kind.get() == super::PopupKind::Submenu {
            super::DialogModal::NonModal
        } else {
            self.state().modal.get_val()
        }
    }
    pub fn pointer_dismissal_disabled(&self) -> bool {
        self.0.presentation.get_val().is_alert() || self.state().disable_pointer_dismissal.get_val()
    }
    pub fn live_scope_options(&self) -> gfx_ui::scene::focus_scope::FocusScopeOptions {
        let state = self.state();
        let mode = self.effective_modal();
        let mut options = focus::options(
            &state,
            self.0.lifecycle.initial_focus.get(),
            mode,
            self.pointer_dismissal_disabled(),
        );
        if self.0.kind.get() == super::PopupKind::Popover {
            options.trap_focus =
                mode != super::DialogModal::NonModal && !self.0.close_parts.borrow().is_empty();
            options.isolate_semantics = options.trap_focus;
            options.block_background_pointer =
                mode == super::DialogModal::Modal && !self.is_hover_open();
            options.pointer_passthrough = if options.block_background_pointer {
                state.trigger.get_val()
            } else {
                None
            };
            options.tab_anchor = if options.trap_focus {
                None
            } else {
                state.trigger.get_val()
            };
            options.dismiss_on_focus_out =
                !options.trap_focus && !self.pointer_dismissal_disabled();
        }
        let kind = self.0.kind.get();
        if matches!(kind, super::PopupKind::Menu | super::PopupKind::MenuBar(_)) {
            // Base's menu backdrop controls pointer input. Its sequential focus stays in
            // document order, so Tab and Shift+Tab dismiss even when the pointer is modal.
            options.trap_focus = mode == super::DialogModal::TrapFocus;
            options.isolate_semantics = options.trap_focus;
            // The Menubar keeps one pointer boundary while focus moves between popups.
            if kind == super::PopupKind::Menu {
                options.block_background_pointer = mode == super::DialogModal::Modal;
                options.pointer_passthrough = state.trigger.get_val();
            }
            options.tab_anchor = if options.trap_focus {
                None
            } else {
                state.trigger.get_val()
            };
            options.dismiss_on_focus_out =
                !options.trap_focus && !self.pointer_dismissal_disabled();
        }
        if self.0.kind.get() == super::PopupKind::ContextMenu {
            options.block_background_pointer = true;
        }
        options
    }
    pub fn final_focus_target(
        &self,
        popup: ElementId,
        focused: Option<ElementId>,
        inside: bool,
    ) -> gfx_ui::scene::focus_scope::FocusScopeReturnFocus {
        let policy = self.0.props.borrow().final_focus.clone();
        let mut context = self.focus_context(popup, focused);
        if self.0.kind.get() == super::PopupKind::ContextMenu {
            // The virtual reference is not a DOM-style trigger. Return to the previously
            // focused widget, which can be distinct from the authored pointer area.
            context.trigger = None;
        }
        policy.final_target(&context, inside)
    }
    pub fn associate(&self) {
        let handle = self.0.popup_semantics.borrow().clone();
        if let Some(handle) = handle {
            let title = if matches!(
                self.0.kind.get(),
                super::PopupKind::Menu | super::PopupKind::MenuBar(_) | super::PopupKind::Submenu
            ) {
                self.state().trigger.get_val()
            } else {
                self.0.title.get()
            };
            match title {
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
    pub(super) fn trigger_popup_target(&self, trigger: ElementId) -> Option<ElementId> {
        if !self.effective_open() {
            return None;
        }
        let popup = self.0.lifecycle.popup.get()?;
        let active = self.0.state.borrow().trigger.get_val();
        let registered = self.0.triggers.borrow();
        // The source gives the sole trigger a controls target for an unowned open.
        // Several registered triggers require an explicit active owner.
        (registered.contains_key(&trigger)
            && (active == Some(trigger) || (active.is_none() && registered.len() == 1)))
            .then_some(popup)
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
                geometry: None,
                inline_lines: None,
                anchor_clipped: None,
                hover: None,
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
                    m.queue_missing_reference(id);
                    // Trigger teardown can precede hover-binding teardown. Notify here so the
                    // later stale-lease guard cannot leave a deadline or pointer observer alive.
                    m.hover_entry_changed(id);
                    m.refresh();
                }
            }
        });
    }
    pub fn trigger(
        &self,
        id: ElementId,
        source: ActivationSource,
        device: Option<PointerDevice>,
    ) -> anyhow::Result<bool> {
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
        let next = !state.open.get_val()
            || state.trigger.get_val() != Some(id)
            || self.patient_hover_click();
        self.request_from_device(
            next,
            DialogChangeReason::TriggerPress,
            Some(id),
            payload,
            Some(source),
            device,
        )
    }
    pub fn retire(&self) {
        self.retire_hover();
        self.retire_passive();
        self.0.alive.set(false);
        self.clear_movement();
        self.0
            .generation
            .set(self.0.generation.get().wrapping_add(1));
        self.cancel_timeline();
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
                    geometry: None,
                    inline_lines: None,
                    anchor_clipped: None,
                    hover: None,
                },
            );
            assert!(
                model
                    .trigger(id, ActivationSource::Programmatic, None)
                    .unwrap()
            );
            assert!(model.state().payload.get_ref().is_none());
        });
    }
    #[test]
    fn touch_default_focus_is_scoped_to_the_opening_and_explicit_policy_takes_precedence() {
        use super::super::{DialogFocus, DialogFocusTarget};
        use gfx_ui::{
            input::{ModifiersState, MouseButton},
            scene::focus_scope::FocusScopeInitialFocus,
        };

        let model = Model::<()>::default();
        let popup = ElementId::new(1701);
        let target = ElementId::new(1702);
        let source = ActivationSource::Pointer {
            x: 21.,
            y: 42.,
            button: MouseButton::Left,
            modifiers: ModifiersState::empty(),
        };
        assert!(
            model
                .request_from_device(
                    true,
                    DialogChangeReason::TriggerPress,
                    None,
                    None,
                    Some(source),
                    Some(PointerDevice::Touch)
                )
                .unwrap()
        );
        assert_eq!(
            model.entry_scope_options(popup, None).initial_focus,
            FocusScopeInitialFocus::Target(popup)
        );
        model.0.props.borrow_mut().initial_focus = DialogFocus::Target(target);
        assert_eq!(
            model.entry_scope_options(popup, None).initial_focus,
            FocusScopeInitialFocus::Target(target)
        );
        model.0.props.borrow_mut().initial_focus =
            DialogFocus::Resolve(Rc::new(|_| DialogFocusTarget::Auto));
        assert_eq!(
            model.entry_scope_options(popup, None).initial_focus,
            FocusScopeInitialFocus::FirstTabbable
        );
        model.0.props.borrow_mut().initial_focus = DialogFocus::default();
        assert!(
            model
                .request(false, DialogChangeReason::EscapeKey, None, None, None)
                .unwrap()
        );
        assert!(
            model
                .request(
                    true,
                    DialogChangeReason::TriggerPress,
                    None,
                    None,
                    Some(ActivationSource::Accessibility)
                )
                .unwrap()
        );
        assert_eq!(
            model.entry_scope_options(popup, None).initial_focus,
            FocusScopeInitialFocus::FirstTabbable
        );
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
    #[test]
    fn popover_focus_trapping_follows_live_close_parts_in_its_actual_popup_subtree() {
        use crate::{
            button::{Button, ButtonProps},
            dialog::{Dialog, DialogActionEvents, DialogClose},
            theme::Theme,
        };
        use gfx_ui::{build::Widget, elements::Rect, testing::with_build_context};
        with_build_context(|ctx| {
            let root = Dialog::<()>::build(ctx).unwrap();
            let context = root.context();
            let model = context.model().unwrap();
            model.0.kind.set(super::super::PopupKind::Popover);
            let popup = Rect::build(ctx).unwrap();
            model.0.lifecycle.popup.set(Some(popup.id()));
            let mut close = DialogClose::<Button>::build(ctx).unwrap();
            assert!(!model.live_scope_options().trap_focus);
            // A Close outside Popup may close the root but is not a focus-manager close part.
            close
                .configure(
                    ctx,
                    &Theme::default(),
                    &context,
                    ButtonProps {
                        label: "Close",
                        ..Default::default()
                    },
                    DialogActionEvents::default(),
                )
                .unwrap();
            assert!(!model.live_scope_options().trap_focus);
            ctx.tree.set_children(popup.id(), &[close.id()]).unwrap();
            close
                .configure(
                    ctx,
                    &Theme::default(),
                    &context,
                    ButtonProps {
                        label: "Close",
                        ..Default::default()
                    },
                    DialogActionEvents::default(),
                )
                .unwrap();
            assert!(model.live_scope_options().trap_focus);
            assert!(model.live_scope_options().isolate_semantics);
            close.drop_widget(ctx).unwrap();
            assert!(!model.live_scope_options().trap_focus);
        });
    }
}
