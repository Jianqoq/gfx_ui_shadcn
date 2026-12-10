//! Window-local membership and one retained layout transaction per Resizable group.
mod events;
pub(super) mod parts;
mod resize;
use super::{
    ResizableGroupEvents, ResizableLayout, ResizableOrientation, ResizablePanelGroupProps,
    ResizablePanelProps,
    geometry::{ChildBox, Geometry},
    math::{self, Constraint},
    types::UnitContext,
};
use crate::{bindings::Bindings, direction::Direction, owner::Owner};
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    lib::peniko::kurbo::{Affine, Rect},
    var::StateCell,
};
use parts::{Child, HandlePart, PanelPart, Registry};
use resize::Capture;
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    rc::{Rc, Weak},
};

type Membership = (u64, u64, ResizableOrientation, Direction, bool);
type MemberKey = (ElementId, ResizablePanelProps);
type LastClick = (ElementId, (f32, f32), std::time::Instant);

#[derive(Default)]
struct Runtime {
    prepared: Option<Membership>,
    children: Vec<Child>,
    panels: Vec<Rc<PanelPart>>,
    handles: Vec<Rc<HandlePart>>,
    panel_signature: Vec<MemberKey>,
    panel_keys: Vec<String>,
    geometry: Geometry,
    boxes: Vec<ChildBox>,
    available: f64,
    viewport: (f64, f64),
    units: UnitContext,
    constraints: Vec<Constraint>,
    layout: Vec<f64>,
    scratch: Vec<f64>,
    needs_initial_layout: bool,
    measured: bool,
    drag: Option<Capture>,
    hovered: Option<ElementId>,
    last_click: Option<LastClick>,
    saved_layouts: HashMap<Vec<String>, Vec<f64>>,
    expanded: HashMap<String, f64>,
    published: events::Published,
}

pub(super) struct Model {
    pub id: ElementId,
    owner: Owner,
    pub alive: Cell<bool>,
    pub orientation: StateCell<ResizableOrientation>,
    pub direction: StateCell<Direction>,
    pub disabled: StateCell<bool>,
    pub disable_cursor: Cell<bool>,
    pub hit_size: Cell<f32>,
    font_size: Cell<f64>,
    default_layout: RefCell<Option<ResizableLayout>>,
    events: RefCell<ResizableGroupEvents>,
    bindings: Bindings,
    redraw: Rc<Cell<bool>>,
    registry: Rc<Registry>,
    state: RefCell<Runtime>,
}
impl Model {
    pub fn new(ctx: &mut BuildContext, root: &impl Widget) -> anyhow::Result<Rc<Self>> {
        let id = root.id();
        let owner = Owner::new(ctx, root, "ResizablePanelGroup")?;
        let bindings = Bindings::default();
        bindings.attach(ctx, id)?;
        let model = Rc::new(Self {
            id,
            owner,
            alive: Cell::new(true),
            bindings,
            orientation: StateCell::default(),
            direction: StateCell::default(),
            disabled: StateCell::default(),
            disable_cursor: Cell::default(),
            hit_size: Cell::new(10.),
            font_size: Cell::new(16.),
            default_layout: RefCell::default(),
            events: RefCell::default(),
            redraw: root.get_base().get_redraw_signal(),
            registry: Registry::get(ctx),
            state: RefCell::default(),
        });
        let lease = Retirement(Rc::downgrade(&model));
        ctx.on_unmount(id, move |_| {
            drop(lease);
            Ok(())
        })?;
        Ok(model)
    }

    pub fn configure(
        &self,
        ctx: &BuildContext,
        props: ResizablePanelGroupProps<'_>,
        events: ResizableGroupEvents,
    ) -> anyhow::Result<()> {
        self.owner.validate(ctx)?;
        props.resize_target_minimum_size.validate()?;
        super::types::validate_font(props.root_font_size)?;
        if let Some(layout) = &props.default_layout {
            validate_input_layout(layout)?;
        }
        self.bindings.clear();
        self.bind(
            &self.orientation,
            props.orientation,
            props.orientation_source,
        );
        self.bind(&self.direction, props.direction, props.direction_source);
        self.bind(&self.disabled, props.disabled, props.disabled_source);
        let hit = props.resize_target_minimum_size;
        self.hit_size.set(if props.coarse_pointer {
            hit.coarse
        } else {
            hit.fine
        });
        self.disable_cursor.set(props.disable_cursor);
        if *self.default_layout.borrow() != props.default_layout {
            self.default_layout.replace(props.default_layout);
            self.state.borrow_mut().needs_initial_layout = true;
        }
        if self.font_size.replace(props.root_font_size) != props.root_font_size {
            self.state.borrow_mut().available = -1.;
        }
        self.events.replace(events);
        self.redraw.set(true);
        Ok(())
    }

    fn bind<T: Copy + PartialEq + 'static>(
        &self,
        output: &StateCell<T>,
        initial: T,
        input: Option<&StateCell<T>>,
    ) {
        if let Some(input) = input {
            let output = output.clone();
            let redraw = self.redraw.clone();
            self.bindings.watch(input, move |value| {
                output.set_if_changed(value);
                redraw.set(true);
            });
        } else {
            output.set_if_changed(initial);
        }
    }

    pub fn prepare(self: &Rc<Self>, ctx: &BuildContext) -> anyhow::Result<()> {
        self.owner.validate(ctx)?;
        let orientation = self.orientation.get_val();
        let direction = self.direction.get_val();
        let disabled = self.disabled.get_val();
        let key = (
            ctx.tree.structure_generation(),
            self.registry.revision.get(),
            orientation,
            direction,
            disabled,
        );
        if self.state.borrow().prepared == Some(key) {
            return Ok(());
        }
        let root = ctx.tree.node(self.id)?;
        let mut children: Vec<_> = root.child_ids().map(|id| self.registry.child(id)).collect();
        if orientation == ResizableOrientation::Horizontal && direction == Direction::Rtl {
            children.reverse();
        }
        let panels: Vec<_> = children
            .iter()
            .filter_map(|child| {
                if let Child::Panel(part) = child {
                    Some(part.clone())
                } else {
                    None
                }
            })
            .collect();
        let handles: Vec<_> = children
            .iter()
            .filter_map(|child| {
                if let Child::Handle(part) = child {
                    Some(part.clone())
                } else {
                    None
                }
            })
            .collect();
        let keys: Vec<_> = panels.iter().map(|part| part.key()).collect();
        let mut unique = HashSet::new();
        for key in &keys {
            anyhow::ensure!(unique.insert(key), "Duplicate ResizablePanel id {key:?}");
        }
        let mut unique = HashSet::new();
        for handle in &handles {
            let key = handle.key.borrow().clone();
            anyhow::ensure!(
                unique.insert(key.clone()),
                "Duplicate ResizableHandle id {key:?}"
            );
        }
        let signature = panels
            .iter()
            .map(|part| (part.id, part.props.borrow().clone()))
            .collect::<Vec<_>>();

        let mut state = self.state.borrow_mut();
        let previous = state.prepared;
        let changed = previous
            .is_none_or(|old| (old.2, old.3, old.4) != (orientation, direction, disabled))
            || state.panel_signature != signature
            || !state
                .handles
                .iter()
                .map(|p| p.id)
                .eq(handles.iter().map(|p| p.id));
        let previous_children = state.children.iter().map(Child::id);
        let geometry_changed = !previous_children.eq(children.iter().map(Child::id));
        if changed || geometry_changed {
            state.geometry.targets.clear();
            state.geometry.inverse = None;
            self.clear_interaction(&mut state);
        }
        for part in &state.panels {
            if !panels.iter().any(|p| p.id == part.id)
                && part.group.borrow().ptr_eq(&Rc::downgrade(self))
            {
                part.group.replace(Weak::new());
            }
        }
        for part in &state.handles {
            if !handles.iter().any(|p| p.id == part.id)
                && part.group.borrow().ptr_eq(&Rc::downgrade(self))
            {
                part.group.replace(Weak::new());
                Self::update_handle_reading(part, None);
            }
        }
        for part in &panels {
            part.group.replace(Rc::downgrade(self));
        }
        for part in &handles {
            part.group.replace(Rc::downgrade(self));
            part.orientation.set_if_changed(orientation);
        }
        state.children = children;
        state.panels = panels;
        state.handles = handles;
        state.panel_keys = keys;
        state.panel_signature = signature;
        state.prepared = Some(key);
        if changed {
            state.needs_initial_layout = true;
            state.measured = false;
            // Pre-seed percentage weights before the first visible layout. Absolute constraints
            // use the measured pane space, which excludes splitters and interleaved children.
            let units = UnitContext::default();
            let constraints = resolve_constraints(&state.panels, units);
            let mut initial = self.initial(&state, &constraints);
            math::validate(&mut initial, &constraints);
            state.layout_changed();
            Self::apply_weights(&mut state, initial);
        }
        Ok(())
    }

    pub fn project(
        &self,
        ctx: &BuildContext,
        inverse: Option<Affine>,
        visible: bool,
    ) -> anyhow::Result<()> {
        let mut state = self.state.borrow_mut();
        if !visible || state.panels.is_empty() {
            state.geometry.inverse = None;
            self.clear_interaction(&mut state);
            drop(state);
            return self.notify(true);
        }
        let orientation = self.orientation.get_val();
        let Runtime {
            children, boxes, ..
        } = &mut *state;
        boxes.clear();
        let mut extent = 0.;
        let mut available = 0.;
        for child in children.iter() {
            let node = ctx.tree.node(child.id())?;
            let layout = node.layout();
            let (w, h) = node.size();
            if let Child::Panel(part) = child {
                let size = orientation.axis((w, h));
                part.pixels.set(size.round());
                extent += size.round();
                available += size;
            }
            if node.is_visible() {
                let rect = Rect::from_origin_size(
                    (f64::from(layout.location.x), f64::from(layout.location.y)),
                    (f64::from(w), f64::from(h)),
                );
                boxes.push(ChildBox {
                    id: child.id(),
                    kind: child.kind(),
                    rect,
                });
            } else if child.kind() == super::geometry::Kind::Panel {
                // Keep zero-size panels as ordered pivots, including a collapsed or hidden first panel.
                let x = f64::from(layout.location.x);
                let y = f64::from(layout.location.y);
                boxes.push(ChildBox {
                    id: child.id(),
                    kind: child.kind(),
                    rect: Rect::new(x, y, x, y),
                });
            }
        }
        let viewport = ctx
            .viewport_size()
            .map_or((0., 0.), |(x, y)| (f64::from(x), f64::from(y)));
        let needs_layout = state.needs_initial_layout
            || (state.available - available).abs() >= 0.01
            || state.viewport != viewport;
        state.geometry.inverse = inverse;
        state.geometry.extent = extent;
        let Runtime {
            geometry, boxes, ..
        } = &mut *state;
        geometry.targets(boxes, orientation);
        self.reconcile_capture(&mut state);
        let mut changed = false;
        if extent > 0. && needs_layout {
            let units = UnitContext {
                span: extent,
                viewport,
                rem: self.font_size.get(),
                em: 16.,
            };
            let constraints = resolve_constraints(&state.panels, units);
            let initial = state.needs_initial_layout || !state.measured;
            let mut next = if initial {
                self.initial(&state, &constraints)
            } else {
                state.layout.clone()
            };
            math::validate(&mut next, &constraints);
            changed = state.layout != next;
            state.units = units;
            state.constraints = constraints;
            state.available = available;
            state.viewport = viewport;
            Self::apply_weights(&mut state, next);
            state.needs_initial_layout = false;
            state.measured = true;
        }
        if state.measured
            && (needs_layout
                || state.handles.iter().any(|handle| {
                    let target = state
                        .geometry
                        .targets
                        .iter()
                        .find(|target| target.handle == Some(handle.id));
                    target.map(|target| state.panels[target.pivot].id)
                        != handle.reading.get().map(|reading| reading.panel)
                }))
        {
            self.update_readings(&mut state);
        }
        let committing = state.drag.is_none();
        drop(state);
        self.notify(committing)?;
        if !changed && extent > 0. {
            self.notify_panels(ctx, extent)?;
        }
        Ok(())
    }

    fn initial(&self, state: &Runtime, constraints: &[Constraint]) -> Vec<f64> {
        if let Some(layout) = state.saved_layouts.get(&state.panel_keys) {
            return layout.clone();
        }
        if let Some(layout) = self.default_layout.borrow().as_ref()
            && let Some(values) = ordered_layout(&state.panel_keys, layout)
        {
            return values;
        }
        math::defaults(constraints)
    }

    fn apply_weights(state: &mut Runtime, next: Vec<f64>) -> Vec<f64> {
        if state.layout != next {
            // Constraint remeasurement can collapse a panel in an existing layout.
            // Provisional weights from initial registration have no prior size to restore.
            if state.measured && !state.needs_initial_layout {
                for (index, (&previous, &value)) in state.layout.iter().zip(&next).enumerate() {
                    if previous != value && state.constraints[index].collapsed == Some(value) {
                        state
                            .expanded
                            .insert(state.panel_keys[index].clone(), previous);
                    }
                }
            }
            state.layout_changed();
        }
        // Huge absolute minimums can produce overconstrained weights above 100.
        // Scale them together before crossing Taffy's f32 boundary.
        let scale = next.iter().copied().fold(100., f64::max) / 100.;
        for (part, &weight) in state.panels.iter().zip(&next) {
            part.weight.set_if_changed((weight / scale) as f32);
        }
        std::mem::replace(&mut state.layout, next)
    }

    pub fn contains(&self, panel: ElementId) -> bool {
        self.alive.get()
            && self
                .state
                .borrow()
                .panels
                .iter()
                .any(|p| p.id == panel && p.alive.get())
    }
}

fn resolve_constraints(panels: &[Rc<PanelPart>], units: UnitContext) -> Vec<Constraint> {
    panels
        .iter()
        .map(|part| Constraint::resolve(&part.props.borrow(), units))
        .collect()
}
fn ordered_layout(keys: &[String], layout: &ResizableLayout) -> Option<Vec<f64>> {
    if keys.len() != layout.len() {
        return None;
    }
    keys.iter().map(|key| layout.get(key).copied()).collect()
}
fn validate_input_layout(layout: &ResizableLayout) -> anyhow::Result<()> {
    anyhow::ensure!(
        layout.values().all(|&v| (0. ..=100.).contains(&v))
            && (layout.is_empty() || layout.values().any(|&v| v > 0.)),
        "Resizable layout weights must be finite and within 0–100, with at least one positive weight"
    );
    Ok(())
}

struct Retirement(Weak<Model>);
impl Drop for Retirement {
    fn drop(&mut self) {
        if let Some(model) = self.0.upgrade() {
            model.alive.set(false);
        }
    }
}
