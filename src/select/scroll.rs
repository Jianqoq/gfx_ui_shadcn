//! One retained fractional scroll state, shared by wheel input and the two native arrows.
use super::position::AlignedPlacement;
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
    pub offset: StateCell<f64>,
    pub height: StateCell<f64>,
    pub content: Cell<f64>,
    pub matrix: StateCell<Affine>,
    pub aligned: Cell<Option<AlignedPlacement>>,
    pub auto_height: Cell<bool>,
    pub viewport: Cell<f64>,
    pub max_height: Cell<f64>,
    pub rows: RefCell<Vec<Row>>,
    pub clear_active: RefCell<Option<Rc<dyn Fn()>>>,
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
            s.up.set(false);
            s.down.set(false);
            s.rows.borrow_mut().clear();
            s.clear_active.borrow_mut().take();
        }
    }
}
impl Scroll {
    pub fn new(ctx: &mut BuildContext, owner: ElementId) -> anyhow::Result<Self> {
        let s = Self(Rc::new(Inner {
            alive: Cell::new(true),
            scope: ctx.tree.scope().clone(),
            open: StateCell::new(false),
            up: StateCell::new(false),
            down: StateCell::new(false),
            offset: StateCell::new(0.),
            height: StateCell::new(0.),
            content: Cell::new(0.),
            matrix: StateCell::new(Affine::IDENTITY),
            aligned: Cell::new(None),
            auto_height: Cell::new(false),
            viewport: Cell::new(0.),
            max_height: Cell::new(f64::INFINITY),
            rows: RefCell::default(),
            clear_active: RefCell::default(),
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
        // The stock normal-positioning recipe scrolls Popup, not List; its List arrows
        // therefore have no overflowing viewport. Effective alignment selects List scrolling.
        let arrows = self.0.alive.get()
            && self.0.open.get_val()
            && self.0.aligned.get().is_some()
            && !self.0.auto_height.get();
        let edge = edge_offset(offset, maximum);
        self.0.up.set_if_changed(arrows && edge > 0.);
        self.0.down.set_if_changed(arrows && edge < maximum);
    }
    pub fn move_by(&self, delta: f64) -> anyhow::Result<f64> {
        anyhow::ensure!(delta.is_finite(), "Select scroll delta must be finite");
        if !self.0.alive.get() || !self.0.open.get_val() {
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
        let before = self.0.offset.get_val();
        self.move_by(nearest_offset(row, before, self.0.height.get_val()) - before)
    }
    pub fn clear_active(&self) {
        let callback = self.0.clear_active.borrow().clone();
        if let Some(f) = callback {
            f();
        }
    }
    pub fn step(&self, up: bool, arrow_height: f64) -> anyhow::Result<bool> {
        if !self.0.open.get_val() || !self.0.alive.get() {
            return Ok(false);
        }
        if !(if up {
            self.0.up.get_val()
        } else {
            self.0.down.get_val()
        }) {
            return Ok(false);
        }
        let before = self.0.offset.get_val();
        let offset = edge_offset(before, self.range());
        if offset != before {
            self.move_by(offset - before)?;
        }
        self.clear_active();
        let next = arrow_target(
            &self.0.rows.borrow(),
            up,
            offset,
            self.0.height.get_val(),
            arrow_height,
            self.range(),
        );
        self.move_by(next - offset)?;
        Ok(if up {
            self.0.up.get_val()
        } else {
            self.0.down.get_val()
        })
    }
}
// CSS scrollIntoView(block: nearest): leave a row spanning both edges in place,
// otherwise align the nearest edge that can expose the row without unnecessary motion.
fn nearest_offset(row: Row, offset: f64, height: f64) -> f64 {
    let bottom = row.top + row.height;
    if row.top < offset && bottom > offset + height {
        offset
    } else if row.top < offset {
        if row.height <= height {
            row.top
        } else {
            bottom - height
        }
    } else if bottom > offset + height {
        if row.height >= height {
            row.top
        } else {
            bottom - height
        }
    } else {
        offset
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
