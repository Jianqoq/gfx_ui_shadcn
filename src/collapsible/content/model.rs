mod factory;
mod keyframes;
mod measurement;
mod size;
use super::{CollapsibleContentDimensions, CollapsibleContentStatus};
use crate::{
    bindings::Bindings,
    collapsible::{
        CollapsibleContext,
        attributes::{Part, Phase, StateAttributes},
    },
    data::Presence,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{DynMutationOutcome, DynMutationTicket, DynSlot, DynSlotHandle},
    ids::ElementId,
    layout::LayoutTreeScope,
    motion::MotionPolicy,
    var::StateCell,
};
pub use keyframes::CollapsiblePanelKeyframes;
use keyframes::Keyframes;
use measurement::Measurement;
use size::SizeTransition;
pub(super) use size::{Axis, SizeRecipe};
use std::{
    any::TypeId,
    cell::{Cell, OnceCell, RefCell},
    rc::{Rc, Weak},
};
type Factory =
    Rc<dyn Fn(&DynSlotHandle, CollapsibleContentContext, u64) -> anyhow::Result<DynMutationTicket>>;
struct Config {
    root: CollapsibleContext,
    registration: Option<u64>,
    staged: bool,
    keep: StateCell<bool>,
    found: StateCell<bool>,
    body_type: TypeId,
}
#[derive(Clone, Copy, Default)]
struct Reading {
    active: bool,
    open: bool,
    disabled: bool,
    retained: bool,
    found: bool,
    phase: Phase,
    source_mounted: bool,
}
impl Reading {
    fn needs_body(self, exiting: bool) -> bool {
        self.active && (self.open || self.retained || exiting)
    }
}
struct Inner {
    alive: Cell<bool>,
    scope: LayoutTreeScope,
    owner: ElementId,
    slot: DynSlotHandle,
    redraw: Rc<Cell<bool>>,
    config: RefCell<Option<Config>>,
    factory: RefCell<Option<Factory>>,
    bindings: Bindings,
    serial: Cell<u64>,
    body: Cell<Option<ElementId>>,
    candidate: Cell<Option<ElementId>>,
    pending: Cell<bool>,
    status: Cell<CollapsibleContentStatus>,
    attributes: StateAttributes,
    _presence: Presence,
    present: StateCell<bool>,
    visible: StateCell<bool>,
    shown: StateCell<bool>,
    width: OnceCell<SizeTransition>,
    height: OnceCell<SizeTransition>,
    keyframes: Keyframes,
}
#[derive(Clone)]
pub(super) struct Panel(Rc<Inner>);
#[derive(Clone)]
pub struct CollapsibleContentContext(Weak<Inner>);
struct Retirement(Panel);
impl Drop for Retirement {
    fn drop(&mut self) {
        self.0.retire();
    }
}
impl Panel {
    pub fn new(ctx: &mut BuildContext, root: &DynSlot) -> gfx_ui::errors::Result<Self> {
        let present = StateCell::new(false);
        let panel = Self(Rc::new(Inner {
            alive: Cell::new(true),
            scope: ctx.tree.scope().clone(),
            owner: root.id(),
            slot: root.handle(),
            redraw: root.get_base().get_redraw_signal(),
            config: RefCell::new(None),
            factory: RefCell::new(None),
            bindings: Bindings::default(),
            serial: Cell::new(0),
            body: Cell::new(None),
            candidate: Cell::new(None),
            pending: Cell::new(false),
            status: Cell::new(CollapsibleContentStatus::Unmounted),
            attributes: StateAttributes::new(ctx, root, Part::Panel)?,
            _presence: Presence::new(ctx, root, &present)?,
            present,
            visible: StateCell::new(false),
            shown: StateCell::new(false),
            width: OnceCell::new(),
            height: OnceCell::new(),
            keyframes: Keyframes::default(),
        }));
        let retirement = Retirement(panel.clone());
        ctx.on_unmount(root.id(), move |_| {
            drop(retirement);
            Ok(())
        })?;
        Ok(panel)
    }
    pub fn context(&self) -> CollapsibleContentContext {
        CollapsibleContentContext(Rc::downgrade(&self.0))
    }
    pub fn visibility(&self) -> &StateCell<bool> {
        &self.0.visible
    }
    pub(super) fn present(&self) -> bool {
        self.0.present.get_val()
    }
    fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.0.alive.get() && ctx.tree.has_node(self.0.owner),
            "CollapsibleContent has retired"
        );
        anyhow::ensure!(
            self.0.scope == *ctx.tree.scope(),
            "CollapsibleContent belongs to another window"
        );
        Ok(())
    }
    pub fn configure_transition(
        &self,
        ctx: &mut BuildContext,
        slot: &mut DynSlot,
        policy: &StateCell<MotionPolicy>,
        recipe: SizeRecipe<'_>,
    ) -> gfx_ui::errors::Result<()> {
        self.validate(ctx)?;
        ctx.validate_widget_owner(slot)?;
        if slot.id() != self.0.owner {
            return Err(anyhow::anyhow!("Motion must target the configured Panel root").into());
        }
        recipe.easing.sample(0.5).map_err(anyhow::Error::new)?;
        let axis = self.transition_slot(recipe.axis);
        if axis.get().is_none() {
            let transition = SizeTransition::new(ctx, slot, self, recipe.axis)?;
            let _ = axis.set(transition);
        }
        axis.get().unwrap().configure(self, policy, recipe);
        Ok(())
    }
    fn transition_slot(&self, axis: Axis) -> &OnceCell<SizeTransition> {
        match axis {
            Axis::Width => &self.0.width,
            Axis::Height => &self.0.height,
        }
    }
    fn transitions(&self) -> impl Iterator<Item = &SizeTransition> {
        [self.0.width.get(), self.0.height.get()]
            .into_iter()
            .flatten()
    }
    fn exiting(&self) -> bool {
        self.0.keyframes.exiting() || self.transitions().any(SizeTransition::exiting)
    }
    fn body_status(&self, state: Reading) -> CollapsibleContentStatus {
        if state.open {
            CollapsibleContentStatus::Open
        } else if self.exiting() {
            CollapsibleContentStatus::Exiting
        } else {
            CollapsibleContentStatus::Retained
        }
    }
    fn size_transition_active(&self) -> bool {
        self.transitions().any(SizeTransition::animating)
    }
    fn update_sizes(&self) {
        let active = self.size_transition_active();
        let measuring_width = self
            .0
            .width
            .get()
            .is_some_and(SizeTransition::measuring_open_width);
        for transition in self.transitions() {
            transition.update_layout(active, measuring_width);
        }
    }
    fn size_frame(&self) {
        self.update_sizes();
        self.0.redraw.set(true);
    }
    fn invalidate(&self) {
        // A factory can close/reconfigure its owner while its candidate commits. Publishing only
        // redraw let that obsolete body paint for one frame. Visibility is immediate; actual
        // mount/unmount still uses the Core's safe mutation phase (root-cause fix, no delay).
        let state = self.reading();
        self.0.keyframes.observe(state, self.0.body.get().is_some());
        if state.active {
            for transition in self.transitions() {
                transition.sync(state.open);
            }
            self.update_sizes();
        }
        self.publish_panel_state(state);
        self.0.redraw.set(true);
    }
    fn publish_panel_state(&self, state: Reading) -> bool {
        let exiting = self.exiting();
        let shown = state.active && (state.open || exiting);
        let present = state.needs_body(exiting);
        let completed = if state.source_mounted && !state.open && !exiting {
            self.0
                .config
                .borrow()
                .as_ref()
                .and_then(|c| c.registration.map(|serial| (c.root.clone(), serial)))
        } else {
            None
        };
        let phase = if state.active && state.found && !shown {
            Phase::Starting
        } else if shown
            && (!state.open
                || self.0.keyframes.opening()
                || self.transitions().any(SizeTransition::uses_open_transition))
        {
            state.phase
        } else {
            Phase::Resting
        };
        self.0.attributes.publish(state.open, state.disabled, phase);
        // The native slot owner remains available to mount the next body. Source selectors
        // see no such element once a non-retained Panel has left its exit lifecycle.
        self.0.present.set_if_changed(present);
        self.0.shown.set_if_changed(shown);
        self.0.visible.set_if_changed(
            state.active
                && (shown || state.found)
                && self.0.status.get() != CollapsibleContentStatus::Failed,
        );
        if let Some((root, serial)) = completed {
            root.panel_finished_closing(self.0.owner, serial);
        }
        present
    }
    fn reading(&self) -> Reading {
        let config = self.0.config.borrow();
        let Some(config) = config.as_ref() else {
            return Reading::default();
        };
        if config.staged {
            return Reading::default();
        }
        match config.root.view() {
            Ok(root) => {
                let found = config.found.get_val();
                Reading {
                    active: true,
                    open: root.snapshot.open,
                    disabled: root.snapshot.disabled,
                    retained: config.keep.get_val() || found,
                    found,
                    phase: root.phase,
                    source_mounted: root.mounted,
                }
            }
            Err(_) => Reading::default(),
        }
    }
    fn required(&self) -> bool {
        self.reading().needs_body(self.exiting())
    }
    fn clear(&self) -> anyhow::Result<()> {
        self.0.serial.set(self.0.serial.get().wrapping_add(1));
        self.0.pending.set(false);
        self.0.body.set(None);
        self.0.candidate.set(None);
        self.0.status.set(CollapsibleContentStatus::Removing);
        let serial = self.0.serial.get();
        let weak = self.context();
        self.0.slot.clear()?.on_complete(move |outcome| {
            if let Ok(panel) = weak.panel() {
                if panel.0.serial.get() != serial {
                    return;
                }
                panel
                    .0
                    .status
                    .set(if matches!(outcome, DynMutationOutcome::Rejected { .. }) {
                        CollapsibleContentStatus::Failed
                    } else {
                        CollapsibleContentStatus::Unmounted
                    });
                panel.invalidate();
            }
        });
        Ok(())
    }
    pub fn prepare(&self, ctx: &mut BuildContext) -> anyhow::Result<()> {
        if !self.0.alive.get() {
            // A replacement can retire the Panel before its presence host removes the whole
            // subtree. A separate slot clear would race that structural removal.
            return Ok(());
        }
        self.validate(ctx)?;
        let state = self.reading();
        self.0.keyframes.prepare(ctx, self, state)?;
        // A settled style callback can synchronously publish a new logical value.
        let state = self.reading();
        if state.active {
            for transition in self.transitions() {
                transition.sync(state.open);
                transition.settle_finished_track(ctx);
            }
            self.update_sizes();
        }
        let required = self.publish_panel_state(state);
        if !required {
            if self.0.body.get().is_some() || self.0.pending.get() {
                self.clear()?;
            } else if self.0.status.get() == CollapsibleContentStatus::Failed {
                self.0.status.set(CollapsibleContentStatus::Unmounted);
            }
        } else if self.0.body.get().is_some() {
            self.0.status.set(self.body_status(state));
        } else if !self.0.pending.get() && self.0.status.get() != CollapsibleContentStatus::Failed {
            let factory = self.0.factory.borrow().clone();
            if let Some(factory) = factory {
                let serial = self.0.serial.get().wrapping_add(1);
                self.0.serial.set(serial);
                self.0.pending.set(true);
                self.0.status.set(CollapsibleContentStatus::Pending);
                if let Err(e) = factory(&self.0.slot, self.context(), serial) {
                    self.0.pending.set(false);
                    self.0.status.set(CollapsibleContentStatus::Failed);
                    return Err(e);
                }
            }
        }
        Ok(())
    }
    pub(super) fn retire(&self) {
        if !self.0.alive.replace(false) {
            return;
        }
        self.0.serial.set(self.0.serial.get().wrapping_add(1));
        self.0.bindings.clear();
        self.0.keyframes.retire();
        for transition in self.transitions() {
            transition.retire();
        }
        self.0.present.set_if_changed(false);
        self.0.visible.set(false);
        self.0.shown.set(false);
        let old = self.0.config.take();
        let factory = self.0.factory.take();
        self.0.body.set(None);
        self.0.status.set(CollapsibleContentStatus::Unmounted);
        drop(factory);
        drop(old);
    }
}
impl CollapsibleContentContext {
    fn panel(&self) -> anyhow::Result<Panel> {
        self.0
            .upgrade()
            .filter(|p| p.alive.get())
            .map(Panel)
            .ok_or_else(|| anyhow::anyhow!("CollapsibleContent context has retired"))
    }
    pub(super) fn measure(
        &self,
        tree: &gfx_ui::layout::LayoutTree,
        id: ElementId,
        serial: u64,
        body_visible: bool,
    ) -> anyhow::Result<bool> {
        let Ok(panel) = self.panel() else {
            return Ok(false);
        };
        // Skipped factories and replaced bodies cannot publish the next target's geometry.
        if panel.0.serial.get() != serial || panel.0.body.get() != Some(id) {
            return Ok(false);
        }
        let width = panel.0.width.get();
        let height = panel.0.height.get().filter(|_| body_visible);
        if width.is_none() && height.is_none() && !panel.0.keyframes.awaiting_measurement() {
            return Ok(false);
        }
        let state = panel.reading();
        let body = body_visible.then_some(id);
        if panel.0.keyframes.needs_measurement(state) {
            panel
                .0
                .keyframes
                .measure(Measurement::read_scroll(tree, panel.0.owner, body)?);
            // The next stabilization pass starts playback with the committed snapshot.
            return Ok(true);
        }
        if !state.open || (width.is_none() && height.is_none()) {
            return Ok(false);
        }
        // Mid-animation width can re-wrap descendants. Only the unpresented expanded
        // width pass may feed the targets, otherwise measuring would chase each sample.
        if width.is_some_and(|axis| axis.is_open_width_constrained(panel.size_transition_active()))
        {
            return Ok(false);
        }
        let size = Measurement::read(tree, panel.0.owner, body)?;
        let mut changed = false;
        for transition in [width, height].into_iter().flatten() {
            changed |= transition.measured(size);
        }
        if changed {
            panel.update_sizes();
            panel.publish_panel_state(state);
        }
        Ok(changed)
    }

    /// Returns the measured panel scroll dimensions during keyframes or a size transition.
    pub fn transition_dimensions(&self) -> Option<CollapsibleContentDimensions> {
        let panel = self.panel().ok()?;
        panel
            .transitions()
            .find_map(SizeTransition::dimensions)
            .or_else(|| panel.0.keyframes.dimensions())
    }

    pub fn status(&self) -> CollapsibleContentStatus {
        self.panel()
            .map_or(CollapsibleContentStatus::Unmounted, |p| p.0.status.get())
    }
    pub fn body_id(&self) -> Option<ElementId> {
        self.panel().ok().and_then(|p| p.0.body.get())
    }
    /// Native find-in-page/beforematch integration. Search can reveal a disabled Root too.
    pub fn reveal(&self) -> anyhow::Result<bool> {
        let panel = self.panel()?;
        let root = {
            let c = panel.0.config.borrow();
            let c = c
                .as_ref()
                .ok_or_else(|| anyhow::anyhow!("CollapsibleContent is not configured"))?;
            if !c.found.get_val() {
                return Ok(false);
            }
            c.root.clone()
        };
        let closed = !panel.reading().open;
        if closed {
            panel.0.keyframes.suppress_next_open(true);
            for transition in panel.transitions() {
                transition.skip_next_open.set(true);
            }
        }
        let result = root.request_open(true);
        if closed && !matches!(result, Ok(true)) {
            panel.0.keyframes.suppress_next_open(false);
            for transition in panel.transitions() {
                transition.skip_next_open.set(false);
            }
        }
        result
    }
}
