//! Retained popup scroll state for touch, wheel, native arrows and keyboard reveal.
mod fling;

use super::{Align, Side, position::AlignedPlacement};
use gfx_ui::{
    build::BuildContext, ids::ElementId, layout::LayoutTreeScope, lib::peniko::kurbo::Affine,
    var::StateCell,
};
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Row {
    pub id: ElementId,
    pub top: f64,
    pub height: f64,
}
pub(super) struct Inner {
    alive: Cell<bool>,
    scope: LayoutTreeScope,
    pub open: StateCell<bool>,
    pub up: StateCell<bool>,
    pub down: StateCell<bool>,
    /// The Positioner's rendered side and alignment. No side means selected-item alignment.
    pub source_position: StateCell<(Option<Side>, Align)>,
    pub offset: StateCell<f64>,
    pub height: StateCell<f64>,
    pub content: Cell<f64>,
    pub matrix: StateCell<Affine>,
    popup_matrix: RefCell<Option<StateCell<Affine>>>,
    pub aligned: Cell<Option<AlignedPlacement>>,
    pub auto_height: Cell<bool>,
    pub viewport: Cell<f64>,
    pub max_height: Cell<f64>,
    pub rows: RefCell<Vec<Row>>,
    pub clear_active: RefCell<Option<Rc<dyn Fn()>>>,
    fling: Rc<fling::Playback>,
}
#[derive(Clone)]
pub(super) struct Scroll(pub Rc<Inner>);
/// Window-local access for separately composed Select scrolling arrows.
#[derive(Clone)]
pub struct SelectScrollContext(Weak<Inner>);
impl SelectScrollContext {
    pub(super) fn state(&self, ctx: &BuildContext) -> anyhow::Result<Scroll> {
        let inner = self
            .0
            .upgrade()
            .filter(|s| s.alive.get())
            .ok_or_else(|| anyhow::anyhow!("Select scrolling owner has retired"))?;
        anyhow::ensure!(
            inner.scope == *ctx.tree.scope(),
            "Select scrolling context belongs to another window"
        );
        Ok(Scroll(inner))
    }
}
struct Lease(Weak<Inner>);
impl Drop for Lease {
    fn drop(&mut self) {
        if let Some(s) = self.0.upgrade() {
            s.alive.set(false);
            s.open.set(false);
            s.fling.stop();
            s.up.set(false);
            s.down.set(false);
            s.rows.borrow_mut().clear();
            s.clear_active.borrow_mut().take();
        }
    }
}
impl Scroll {
    pub fn new(ctx: &mut BuildContext, owner: ElementId) -> anyhow::Result<Self> {
        let s = Self(Rc::new_cyclic(|weak| Inner {
            alive: Cell::new(true),
            scope: ctx.tree.scope().clone(),
            open: StateCell::new(false),
            up: StateCell::new(false),
            down: StateCell::new(false),
            source_position: StateCell::new((Some(Side::Bottom), Align::Center)),
            offset: StateCell::new(0.),
            height: StateCell::new(0.),
            content: Cell::new(0.),
            matrix: StateCell::new(Affine::IDENTITY),
            popup_matrix: RefCell::default(),
            aligned: Cell::new(None),
            auto_height: Cell::new(false),
            viewport: Cell::new(0.),
            max_height: Cell::new(f64::INFINITY),
            rows: RefCell::default(),
            clear_active: RefCell::default(),
            fling: fling::Playback::new(ctx, owner, weak.clone()),
        }));
        // A window may retire by dropping hooks without dispatching an explicit unmount event.
        let lease = Lease(Rc::downgrade(&s.0));
        ctx.on_unmount(owner, move |_| {
            drop(lease);
            Ok(())
        })?;
        Ok(s)
    }
    pub fn context(&self) -> SelectScrollContext {
        SelectScrollContext(Rc::downgrade(&self.0))
    }
    pub fn range(&self) -> f64 {
        (self.0.content.get() - self.0.height.get_val()).max(0.)
    }
    pub(super) fn is_open(&self) -> bool {
        self.0.alive.get() && self.0.open.get_val()
    }
    fn scrolls_list(&self) -> bool {
        self.is_open() && self.list_is_viewport()
    }
    fn list_is_viewport(&self) -> bool {
        self.0.aligned.get().is_some() && !self.0.auto_height.get()
    }
    pub(super) fn popup_matrix_sample(&self) -> Affine {
        if self.list_is_viewport() {
            Affine::IDENTITY
        } else {
            self.0.matrix.get_val()
        }
    }
    pub(super) fn popup_matrix(&self) -> StateCell<Affine> {
        self.0
            .popup_matrix
            .borrow_mut()
            .get_or_insert_with(|| StateCell::new(self.popup_matrix_sample()))
            .clone()
    }
    pub fn start_fling(&self, velocity: f64, window: (f32, f32)) -> anyhow::Result<()> {
        self.0.fling.start(self, velocity, window)
    }
    pub fn stop_fling(&self) -> bool {
        self.0.fling.stop()
    }
    pub fn flinging(&self) -> bool {
        self.0.fling.active()
    }
    pub fn metrics(&self, content: f64, height: f64) {
        self.0.content.set(content);
        self.0.height.set_if_changed(height);
        self.publish(self.0.offset.get_val().min(self.range()));
    }
    pub fn publish(&self, offset: f64) {
        let maximum = self.range();
        let offset = offset.max(0.).min(maximum);
        self.0.offset.set_if_changed(offset);
        self.0
            .matrix
            .set_if_changed(Affine::translate((0., -offset)));
        let popup_matrix = self.0.popup_matrix.borrow().clone();
        if let Some(popup_matrix) = popup_matrix {
            popup_matrix.set_if_changed(self.popup_matrix_sample());
        }
        // The stock normal-positioning recipe scrolls Popup, not List; its List arrows
        // therefore have no overflowing viewport. Effective alignment selects List scrolling.
        let arrows = self.scrolls_list();
        let edge = edge_offset(offset, maximum);
        self.0.up.set_if_changed(arrows && edge > 0.);
        self.0.down.set_if_changed(arrows && edge < maximum);
    }
    /// A vertical-only Shift wheel is horizontal. A physical diagonal keeps its Y axis.
    pub fn wheel(&self, x: f32, y: f32, shift: bool) -> anyhow::Result<bool> {
        if y == 0. || (shift && x == 0.) || !self.is_open() {
            return Ok(false);
        }
        // Returning a clamped remainder scrolled the document in the same tick. Wheel
        // ownership is per event, unlike pixel scroll requests which report distance.
        Ok(self.flinging() || self.move_by(-f64::from(y) * 40.)? != 0.)
    }
    pub fn move_by(&self, delta: f64) -> anyhow::Result<f64> {
        anyhow::ensure!(delta.is_finite(), "Select scroll delta must be finite");
        if !self.is_open() {
            return Ok(0.);
        }
        let before = self.0.offset.get_val();
        let next = (before + delta).max(0.).min(self.range());
        if let Some(mut p) = self.0.aligned.get() {
            if self.0.auto_height.get() {
                // Clearing Popup height leaves List at natural height. Popup then scrolls;
                // it has no List scroll handler to grow the retained positioner.
                p.scroll = next;
            } else {
                p.scroll_to(
                    next,
                    self.0.content.get(),
                    self.0.viewport.get(),
                    self.0.max_height.get(),
                )?;
            }
            self.0.aligned.set(Some(p));
            self.0
                .height
                .set_if_changed(p.height.min(self.0.max_height.get()));
            self.publish(p.scroll);
        } else {
            self.publish(next);
        }
        Ok(next - before)
    }
    pub fn reveal(&self, id: ElementId) -> anyhow::Result<f64> {
        // Keep identity and unscrolled geometry together. Mixing a cached item's world
        // bounds with the scroller's newer world origin loses the next keyboard reveal.
        let row = self
            .0
            .rows
            .borrow()
            .iter()
            .find(|row| row.id == id)
            .copied();
        let Some(row) = row else {
            return Ok(0.);
        };
        self.stop_fling();
        let before = self.0.offset.get_val();
        self.move_by(
            crate::scroll_geometry::nearest_scroll_offset(
                row.top,
                row.height,
                before,
                self.0.height.get_val(),
            ) - before,
        )
    }
    pub fn clear_active(&self) {
        let callback = self.0.clear_active.borrow().clone();
        if let Some(f) = callback {
            f();
        }
    }
    pub fn step(&self, up: bool, arrow_height: f64) -> anyhow::Result<bool> {
        if !self.is_open() {
            return Ok(false);
        }
        // Base clears activeIndex even when the arrow is retained at an edge. In the ordinary
        // positioning recipe an overflowing Popup still has a naturally sized List.
        self.clear_active();
        if !self.scrolls_list() {
            return Ok(false);
        }
        let before = self.0.offset.get_val();
        let maximum = self.range();
        let offset = edge_offset(before, maximum);
        if offset != before {
            self.move_by(offset - before)?;
        }
        if offset == if up { 0. } else { maximum } {
            return Ok(false);
        }
        let next = {
            let rows = self.0.rows.borrow();
            (!rows.is_empty()).then(|| {
                arrow_target(
                    &rows,
                    up,
                    offset,
                    self.0.height.get_val(),
                    arrow_height,
                    maximum,
                )
            })
        };
        if let Some(next) = next {
            self.move_by(next - self.0.offset.get_val())?;
        }
        // The next tick rechecks the actual edge and handles rows registered since this tick.
        Ok(true)
    }
}
// Match Base UI's visual edge policy without quantizing the retained scroll position.
fn edge_offset(value: f64, maximum: f64) -> f64 {
    let value = value.max(0.).min(maximum);
    let end = maximum - value;
    if value <= 1. && (end > 1. || value <= end) {
        0.
    } else if end <= 1. {
        maximum
    } else {
        value
    }
}

fn arrow_target(rows: &[Row], up: bool, offset: f64, height: f64, arrow: f64, maximum: f64) -> f64 {
    let target = if up {
        let first = rows
            .iter()
            .position(|r| r.top >= offset + arrow - 1.)
            .unwrap_or(0);
        if first > 0 {
            rows[first - 1].top - arrow
        } else {
            0.
        }
    } else {
        let last = rows
            .iter()
            .position(|r| r.top + r.height > offset + height - arrow + 1.)
            .map_or(rows.len().saturating_sub(1), |i| i.saturating_sub(1));
        if last + 1 < rows.len() {
            let r = rows[last + 1];
            r.top + r.height - height + arrow
        } else {
            maximum
        }
    };
    edge_offset(target, maximum)
}
#[cfg(test)]
mod tests;
