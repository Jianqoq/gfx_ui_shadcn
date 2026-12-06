//! Root-owned proposals and weak same-window contexts; no application callback runs under a borrow.
use super::{
    CollapsibleChangeEvent, CollapsibleChangeReason, CollapsibleEvents, CollapsibleSnapshot,
    CollapsibleState,
    attributes::{Part, Phase, StateAttributes},
    transition::Transition,
};
use crate::bindings::Bindings;
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    interaction::component_event::ActivationSource,
    layout::LayoutTreeScope,
    var::StateCell,
};
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};
struct Config {
    state: CollapsibleState,
    events: CollapsibleEvents,
}
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct CollapsibleView {
    pub(crate) snapshot: CollapsibleSnapshot,
    pub(super) phase: Phase,
    pub(super) mounted: bool,
}

pub(super) struct Inner {
    alive: Cell<bool>,
    scope: LayoutTreeScope,
    owner: ElementId,
    generation: Cell<u64>,
    command: Cell<u64>,
    next_lease: Cell<u64>,
    config: RefCell<Option<Config>>,
    bindings: Bindings,
    panels: RefCell<Vec<(ElementId, u64)>>,
    view: StateCell<CollapsibleView>,
    transition: Transition,
    attributes: StateAttributes,
    redraw: Rc<Cell<bool>>,
}
#[derive(Clone)]
pub(super) struct Model(Rc<Inner>);
#[derive(Clone)]
pub struct CollapsibleContext(Weak<Inner>);
struct Retirement(Model);
impl Drop for Retirement {
    fn drop(&mut self) {
        self.0.retire();
    }
}
pub(super) struct PanelLease {
    root: CollapsibleContext,
    id: ElementId,
    lease: u64,
}
impl PanelLease {
    pub(super) fn serial(&self) -> u64 {
        self.lease
    }
}
impl Drop for PanelLease {
    fn drop(&mut self) {
        if let Ok(model) = self.root.model() {
            model
                .0
                .panels
                .borrow_mut()
                .retain(|&(id, lease)| id != self.id || lease != self.lease);
            model.publish();
        }
    }
}
impl Model {
    pub fn new(ctx: &mut BuildContext, root: &impl Widget) -> gfx_ui::errors::Result<Self> {
        let model = Self(Rc::new(Inner {
            alive: Cell::new(true),
            scope: ctx.tree.scope().clone(),
            owner: root.id(),
            generation: Cell::new(0),
            command: Cell::new(0),
            next_lease: Cell::new(0),
            config: RefCell::new(None),
            bindings: Bindings::default(),
            panels: RefCell::default(),
            view: StateCell::default(),
            transition: Transition::default(),
            attributes: StateAttributes::new(ctx, root, Part::Root)?,
            redraw: root.get_base().get_redraw_signal(),
        }));
        let retirement = Retirement(model.clone());
        ctx.on_unmount(root.id(), move |_| {
            drop(retirement);
            Ok(())
        })?;
        let owner = model.context();
        model
            .0
            .transition
            .attach(ctx.frame_callback(root.id(), move || {
                if let Ok(model) = owner.model() {
                    model.0.transition.advance_frame();
                    model.publish();
                }
                Ok(())
            })?);
        model.bind_config(&CollapsibleState::default(), CollapsibleEvents::default());
        Ok(model)
    }
    pub fn context(&self) -> CollapsibleContext {
        CollapsibleContext(Rc::downgrade(&self.0))
    }
    pub fn configure(&self, state: &CollapsibleState, events: CollapsibleEvents) {
        self.0.transition.initialize(state.open.get_val());
        self.bind_config(state, events);
    }
    fn bind_config(&self, state: &CollapsibleState, events: CollapsibleEvents) {
        self.0
            .generation
            .set(self.0.generation.get().wrapping_add(1));
        self.0.bindings.clear();
        let old = self.0.config.replace(Some(Config {
            state: state.clone(),
            events,
        }));
        let root = self.context();
        self.0.bindings.watch(&state.open, move |_| {
            if let Ok(root) = root.model() {
                root.publish();
            }
        });
        let root = self.context();
        self.0.bindings.watch(&state.disabled, move |_| {
            if let Ok(root) = root.model() {
                root.publish();
            }
        });
        // Drop resources after publishing the replacement: destructors can inspect/reconfigure us.
        drop(old);
    }
    pub(super) fn publish(&self) {
        let mut snapshot =
            self.0
                .config
                .borrow()
                .as_ref()
                .map_or(CollapsibleSnapshot::default(), |c| CollapsibleSnapshot {
                    open: c.state.open.get_val(),
                    disabled: c.state.disabled.get_val(),
                    panel: None,
                });
        snapshot.panel = self.0.panels.borrow().last().map(|p| p.0);
        let (phase, mounted) = self.0.transition.observe(snapshot.open);
        self.0
            .attributes
            .publish(snapshot.open, snapshot.disabled, phase);
        self.0.view.set_if_changed(CollapsibleView {
            snapshot,
            phase,
            mounted,
        });
        self.0.redraw.set(true);
    }
    fn retire(&self) {
        if !self.0.alive.replace(false) {
            return;
        }
        self.0
            .generation
            .set(self.0.generation.get().wrapping_add(1));
        self.0.transition.cancel_frame();
        self.0.bindings.clear();
        let old = self.0.config.take();
        self.0.panels.borrow_mut().clear();
        drop(old);
    }
    pub fn register_panel(&self, id: ElementId) -> PanelLease {
        let lease = self.0.next_lease.get().wrapping_add(1);
        self.0.next_lease.set(lease);
        self.0.panels.borrow_mut().push((id, lease));
        PanelLease {
            root: self.context(),
            id,
            lease,
        }
    }
    pub fn request(
        &self,
        next: bool,
        reason: CollapsibleChangeReason,
        trigger: Option<ElementId>,
        source: Option<ActivationSource>,
        valid_input: impl Fn() -> bool,
    ) -> anyhow::Result<bool> {
        if !self.0.alive.get() || !valid_input() {
            return Ok(false);
        }
        let (state, handler) = {
            let c = self.0.config.borrow();
            let c = c
                .as_ref()
                .ok_or_else(|| anyhow::anyhow!("Collapsible has retired"))?;
            (c.state.clone(), c.events.on_open_change.clone())
        };
        let generation = self.0.generation.get();
        let command = self.0.command.get().wrapping_add(1);
        self.0.command.set(command);
        let revision = state.open.revision();
        let mut event = CollapsibleChangeEvent::new(reason, trigger, source);
        if let Some(handler) = handler {
            handler(next, &mut event)?;
        }
        if event.is_canceled()
            || !self.0.alive.get()
            || self.0.generation.get() != generation
            || self.0.command.get() != command
            || !valid_input()
        {
            return Ok(false);
        }
        // Explicit publications, including same-value ones, supersede an earlier uncontrolled proposal.
        if !state.controlled && state.open.revision() == revision {
            state.open.set(next);
        }
        Ok(true)
    }
}
impl CollapsibleContext {
    pub(super) fn model(&self) -> anyhow::Result<Model> {
        self.0
            .upgrade()
            .filter(|m| m.alive.get())
            .map(Model)
            .ok_or_else(|| anyhow::anyhow!("Collapsible context has retired"))
    }
    pub(super) fn validate(&self, ctx: &BuildContext) -> anyhow::Result<Model> {
        let m = self.model()?;
        anyhow::ensure!(
            m.0.scope == *ctx.tree.scope(),
            "Collapsible context belongs to another window"
        );
        anyhow::ensure!(
            ctx.tree.has_node(m.0.owner),
            "Collapsible owner has retired"
        );
        Ok(m)
    }
    pub fn snapshot(&self) -> anyhow::Result<CollapsibleSnapshot> {
        Ok(self.view()?.snapshot)
    }
    pub(super) fn view(&self) -> anyhow::Result<CollapsibleView> {
        Ok(self.model()?.0.view.get_val())
    }
    pub(crate) fn changes(&self) -> anyhow::Result<StateCell<CollapsibleView>> {
        Ok(self.model()?.0.view.clone())
    }
    pub(super) fn panel_finished_closing(&self, id: ElementId, serial: u64) {
        let Ok(model) = self.model() else { return };
        let registered = model.0.panels.borrow().contains(&(id, serial));
        if registered && model.0.transition.finish_closed_panel() {
            model.publish();
        }
    }
    pub(super) fn finish_close_without_panel(&self) {
        let Ok(model) = self.model() else { return };
        if model.0.panels.borrow().is_empty() && model.0.transition.finish_closed_panel() {
            model.publish();
        }
    }
    /// Native search/programmatic proposal, equivalent to the primitive's reason:none path.
    pub fn request_open(&self, open: bool) -> anyhow::Result<bool> {
        self.model()?
            .request(open, CollapsibleChangeReason::None, None, None, || true)
    }
    pub(super) fn activate(
        &self,
        id: ElementId,
        source: ActivationSource,
        valid: impl Fn() -> bool,
    ) -> anyhow::Result<bool> {
        let m = self.model()?;
        let open = m.0.view.get_val().snapshot.open;
        m.request(
            !open,
            CollapsibleChangeReason::TriggerPress,
            Some(id),
            Some(source),
            valid,
        )
    }
}
