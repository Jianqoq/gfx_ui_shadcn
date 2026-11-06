use super::{
    DrawerChangeReason, DrawerDirection, DrawerInitialSnap, DrawerModal, DrawerProps,
    DrawerSnapChangeEvent, DrawerSnapChangeHandler, DrawerSnapPoint, DrawerState,
};
use crate::{bindings::Bindings, dialog::DialogContext};
use gfx_ui::{
    build::BuildContext,
    ids::ElementId,
    var::{State, StateCell, batch},
};
use std::{
    cell::{Cell, RefCell},
    ops::Deref,
    rc::{Rc, Weak},
};

#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Geometry {
    pub direction: DrawerDirection,
    pub inset: f32,
    pub handle: bool,
    pub sequential: bool,
}

#[derive(Default)]
pub(super) struct Controller {
    pub geometry: StateCell<Geometry>,
    pub viewport: StateCell<(f32, f32)>,
    pub open: StateCell<bool>,
    pub modal: StateCell<DrawerModal>,
    pub points: State<Vec<DrawerSnapPoint>>,
    pub active: StateCell<Option<DrawerSnapPoint>>,
    initial: Cell<DrawerInitialSnap>,
    local: StateCell<Option<DrawerSnapPoint>>,
    controlled: RefCell<Option<StateCell<Option<DrawerSnapPoint>>>>,
    callback: RefCell<Option<DrawerSnapChangeHandler>>,
    pub generation: Cell<u64>,
    command: Cell<u64>,
    alive: Cell<bool>,
    configured: Cell<bool>,
    bindings: Bindings,
}
impl Controller {
    pub fn attach(
        self: &Rc<Self>,
        ctx: &mut BuildContext,
        owner: ElementId,
    ) -> gfx_ui::errors::Result<()> {
        self.alive.set(true);
        self.viewport
            .set(ctx.viewport_size().unwrap_or((960.0, 720.0)));
        self.bindings.attach(ctx, owner)?;
        let weak = Rc::downgrade(self);
        ctx.on_unmount(owner, move |_| {
            if let Some(model) = weak.upgrade() {
                model.alive.set(false);
                model.callback.take();
                model.controlled.take();
            }
            Ok(())
        })?;
        Ok(())
    }
    pub fn configure<P: Clone + 'static>(
        self: &Rc<Self>,
        state: &DrawerState<P>,
        props: &DrawerProps<'_>,
        callback: Option<DrawerSnapChangeHandler>,
    ) {
        self.bindings.clear();
        self.generation.set(self.generation.get().wrapping_add(1));
        self.callback.replace(callback);
        self.initial.set(props.default_snap_point);
        let previous = self.controlled.replace(props.snap_point.cloned());
        let geometry = Geometry {
            direction: props
                .direction_source
                .map_or(props.direction, StateCell::get_val),
            inset: props.inset,
            handle: props.show_swipe_handle,
            sequential: props.snap_to_sequential_points,
        };
        let points = props.snap_points_source.map_or_else(
            || props.snap_points.to_vec(),
            |points| points.get_ref().clone(),
        );
        batch(|| {
            self.open.set_if_changed(state.open.get_val());
            self.modal.set_if_changed(state.modal.get_val());
            self.geometry.set_if_changed(geometry);
            self.points.set(points);
            if !self.configured.replace(true) {
                self.local.set(self.default_snap());
            } else if let Some(previous) = previous.filter(|_| props.snap_point.is_none()) {
                self.local.set(previous.get_val());
            }
            self.publish_selection();
        });
        let open = self.open.clone();
        self.bindings
            .watch(&state.open, move |value| open.set_if_changed(value));
        let modal = self.modal.clone();
        self.bindings
            .watch(&state.modal, move |value| modal.set_if_changed(value));
        if let Some(points) = props.snap_points_source {
            let model = Rc::downgrade(self);
            let input = points.clone();
            let generation = self.generation.get();
            let watch = points.watch(move || {
                if let Some(model) = model
                    .upgrade()
                    .filter(|model| model.generation.get() == generation)
                {
                    batch(|| {
                        model.points.set(input.get_ref().clone());
                        model.publish_selection();
                    });
                }
            });
            self.bindings.on_retire(move || drop(watch));
        }
        if let Some(direction) = props.direction_source {
            let output = self.geometry.clone();
            self.bindings.watch(direction, move |direction| {
                output.set_if_changed(Geometry {
                    direction,
                    ..output.get_val()
                });
            });
        }
        if let Some(source) = props.snap_point {
            let output = self.active.clone();
            self.bindings
                .watch(source, move |value| output.set_if_changed(value));
        }
    }
    pub fn default_snap(&self) -> Option<DrawerSnapPoint> {
        self.initial.get().resolve(&self.points.get_ref())
    }
    fn publish_selection(&self) {
        let selected = if let Some(source) = self.controlled.borrow().as_ref() {
            source.get_val()
        } else {
            let current = self.local.get_val();
            let points = self.points.get_ref();
            if !points.is_empty() && current.is_none_or(|p| !points.contains(&p)) {
                self.initial.get().resolve(&points)
            } else {
                current
            }
        };
        self.active.set_if_changed(selected);
    }
    pub fn selection_revision(&self) -> u64 {
        self.controlled
            .borrow()
            .as_ref()
            .unwrap_or(&self.local)
            .revision()
    }
    pub fn propose(
        &self,
        point: Option<DrawerSnapPoint>,
        reason: DrawerChangeReason,
    ) -> anyhow::Result<bool> {
        anyhow::ensure!(
            self.alive.get() && self.configured.get(),
            "Drawer context has retired"
        );
        let (generation, command, revision) = (
            self.generation.get(),
            self.command.get(),
            self.local.revision(),
        );
        let mut details = DrawerSnapChangeEvent {
            reason,
            canceled: false,
        };
        let callback = self.callback.borrow().clone();
        if let Some(callback) = callback {
            callback(point, &mut details)?;
        }
        if details.is_canceled()
            || !self.alive.get()
            || self.generation.get() != generation
            || self.command.get() != command
        {
            return Ok(false);
        }
        self.command.set(command.wrapping_add(1));
        if self.controlled.borrow().is_none() && self.local.revision() == revision {
            self.local.set(point);
            self.publish_selection();
        }
        Ok(true)
    }
}

/// Owner-scoped control for the Drawer; dereferences to the shared dialog actions and queries.
#[derive(Clone)]
pub struct DrawerContext<P: Clone + 'static = ()> {
    controller: Weak<Controller>,
    dialog: DialogContext<P>,
}
impl<P: Clone + 'static> DrawerContext<P> {
    pub(super) fn new(controller: &Rc<Controller>, dialog: DialogContext<P>) -> Self {
        Self {
            controller: Rc::downgrade(controller),
            dialog,
        }
    }
    pub(super) fn controller(&self) -> anyhow::Result<Rc<Controller>> {
        self.controller
            .upgrade()
            .filter(|m| m.alive.get() && m.configured.get())
            .ok_or_else(|| anyhow::anyhow!("Drawer context has retired"))
    }
    /// Let a native editor, scroll surface or other subtree own its pointer gesture.
    pub fn exclude_swipe(
        &self,
        ctx: &mut BuildContext,
        owner: ElementId,
    ) -> gfx_ui::errors::Result<()> {
        self.validate_window(ctx)?;
        super::swipe::exclude(ctx, owner)
    }
    pub fn snap_point(&self) -> anyhow::Result<Option<DrawerSnapPoint>> {
        Ok(self.controller()?.active.get_val())
    }
    pub fn set_snap_point(&self, point: Option<DrawerSnapPoint>) -> anyhow::Result<bool> {
        self.controller()?
            .propose(point, DrawerChangeReason::ImperativeAction)
    }
}
impl<P: Clone + 'static> Deref for DrawerContext<P> {
    type Target = DialogContext<P>;
    fn deref(&self) -> &Self::Target {
        &self.dialog
    }
}
