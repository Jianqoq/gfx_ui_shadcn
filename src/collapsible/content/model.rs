mod factory;
mod height;
use super::CollapsibleContentStatus;
use crate::{
    bindings::Bindings,
    collapsible::{
        CollapsibleContext,
        attributes::{Part, StateAttributes},
    },
    data::Presence,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{DynMutationOutcome, DynMutationTicket, DynSlot, DynSlotHandle},
    ids::ElementId,
    layout::{LayoutTreeScope, StyleExt},
    var::StateCell,
};
use height::Height;
use std::{
    any::TypeId,
    cell::{Cell, OnceCell, RefCell},
    rc::{Rc, Weak},
};
type Factory =
    Rc<dyn Fn(&DynSlotHandle, CollapsibleContentContext, u64) -> anyhow::Result<DynMutationTicket>>;
struct Config {
    root: CollapsibleContext,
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
    height: OnceCell<Height>,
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
    pub fn new(ctx: &mut BuildContext, root: &mut DynSlot) -> gfx_ui::errors::Result<Self> {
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
            height: OnceCell::new(),
        }));
        root.visible(&panel.0.visible);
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
    pub fn enable_height_motion(
        &self,
        ctx: &mut BuildContext,
        slot: &mut DynSlot,
        policy: &StateCell<gfx_ui::motion::MotionPolicy>,
        duration: std::time::Duration,
    ) -> gfx_ui::errors::Result<()> {
        self.validate(ctx)?;
        if self.0.height.get().is_none() {
            let height = Height::new(ctx, slot, self, duration)?;
            let _ = self.0.height.set(height);
        }
        self.0.height.get().unwrap().bind_policy(self, policy);
        Ok(())
    }
    fn exiting(&self) -> bool {
        self.0.height.get().is_some_and(Height::exiting)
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
    fn height_frame(&self) {
        if let Some(height) = self.0.height.get() {
            height.update_layout();
            self.publish_panel_state(self.reading());
            self.0.redraw.set(true);
        }
    }
    fn invalidate(&self) {
        // A factory can close/reconfigure its owner while its candidate commits. Publishing only
        // redraw let that obsolete body paint for one frame. Visibility is immediate; actual
        // mount/unmount still uses the Core's safe mutation phase (root-cause fix, no delay).
        let state = self.reading();
        if let Some(height) = self.0.height.get().filter(|_| state.active) {
            height.sync(state.open);
        }
        self.publish_panel_state(state);
        self.0.redraw.set(true);
    }
    fn publish_panel_state(&self, state: Reading) -> bool {
        let exiting = self.exiting();
        let shown = state.active && (state.open || exiting);
        let present = state.needs_body(exiting);
        self.0.attributes.publish(state.open, state.disabled);
        // The native slot owner remains available to mount the next body. Source selectors
        // see no such element once a non-retained Panel has left its exit lifecycle.
        self.0.present.set_if_changed(present);
        self.0.shown.set_if_changed(shown);
        self.0.visible.set_if_changed(
            state.active
                && (shown || state.found)
                && self.0.status.get() != CollapsibleContentStatus::Failed,
        );
        present
    }
    fn reading(&self) -> Reading {
        let config = self.0.config.borrow();
        let Some(config) = config.as_ref() else {
            return Reading::default();
        };
        match config.root.snapshot() {
            Ok(root) => {
                let found = config.found.get_val();
                Reading {
                    active: true,
                    open: root.open,
                    disabled: root.disabled,
                    retained: config.keep.get_val() || found,
                    found,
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
    pub fn prepare(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        self.validate(ctx)?;
        let state = self.reading();
        if let Some(height) = self.0.height.get().filter(|_| state.active) {
            height.sync(state.open);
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
    fn retire(&self) {
        if !self.0.alive.replace(false) {
            return;
        }
        self.0.serial.set(self.0.serial.get().wrapping_add(1));
        self.0.bindings.clear();
        if let Some(height) = self.0.height.get() {
            height.retire();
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
    ) -> anyhow::Result<bool> {
        let Ok(panel) = self.panel() else {
            return Ok(false);
        };
        // A committed body's own layout is the source of its natural height. The viewport may
        // still have a zero animated height. Skipped factories and replaced bodies cannot publish.
        if panel.0.serial.get() != serial || panel.0.body.get() != Some(id) || !panel.reading().open
        {
            return Ok(false);
        }
        let Some(height) = panel.0.height.get() else {
            return Ok(false);
        };
        let measured = tree.size(id)?.1;
        anyhow::ensure!(
            measured.is_finite() && measured >= 0.0,
            "Collapsible body has invalid height"
        );
        Ok(height.measured(measured))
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
        let height = panel.0.height.get().filter(|_| !panel.reading().open);
        if let Some(height) = height {
            height.skip_next_open.set(true);
        }
        let result = root.request_open(true);
        if !matches!(result, Ok(true))
            && let Some(height) = height
        {
            height.skip_next_open.set(false);
        }
        result
    }
}
