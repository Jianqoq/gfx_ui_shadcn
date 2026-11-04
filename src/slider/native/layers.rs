//! Source z-index state is independent of pointer capture and physical child order.
use gfx_ui::{elements::DynChildId, var::State};
use std::{cell::RefCell, rc::Rc};

#[derive(Default)]
struct Projection {
    children: Vec<DynChildId>,
    values: usize,
    active: Option<usize>,
    last_used: Option<usize>,
}
#[derive(Clone, Default)]
pub(super) struct Layers {
    projection: Rc<RefCell<Projection>>,
    pub order: State<Vec<DynChildId>>,
}
impl Layers {
    pub fn update(&self, children: &[DynChildId], values: usize, disabled: bool) {
        let mut p = self.projection.borrow_mut();
        if p.children == children && p.values == values && (!disabled || p.active.is_none()) {
            return;
        }
        if p.children != children {
            p.children = children.to_vec();
        }
        p.values = values;
        if disabled {
            p.active = None;
        }
        drop(p);
        self.publish();
    }
    pub fn focus(&self, ordinal: usize) {
        let mut p = self.projection.borrow_mut();
        // Both physical thumbs of a scalar wrapper address logical index zero.
        let index = if p.values > 1 { ordinal } else { 0 };
        if p.active == Some(index) && p.last_used == Some(index) {
            return;
        }
        p.active = Some(index);
        p.last_used = Some(index);
        drop(p);
        self.publish();
    }
    pub fn blur(&self) {
        let active = self.projection.borrow_mut().active.take();
        if active.is_some() {
            self.publish();
        }
    }
    fn publish(&self) {
        let p = self.projection.borrow();
        let mut order = Vec::new();
        if p.values > 1 {
            // An unfocused range retains its last-used thumb at z=1; active is z=2.
            if let Some(index) = p
                .last_used
                .filter(|i| *i < p.values && Some(*i) != p.active)
                && let Some(id) = p.children.get(index)
            {
                order.push(*id);
            }
            if let Some(id) = p.active.and_then(|i| p.children.get(i)) {
                order.push(*id);
            }
        } else if p.active == Some(0) {
            order.extend_from_slice(&p.children);
        }
        drop(p);
        self.order.set_if_changed(order);
    }
}
