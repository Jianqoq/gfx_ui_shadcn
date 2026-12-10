//! Propagate only changed frontmost geometry along the logical Drawer ancestry.
use gfx_ui::{build::BuildContext, ids::ElementId, var::StateCell};
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, HashMap},
    rc::{Rc, Weak},
};

#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Stack {
    pub count: u32,
    pub height: f32,
    pub progress: f32,
    pub swiping: bool,
}
#[derive(Default)]
struct Registry {
    next: Cell<u64>,
    by_popup: RefCell<HashMap<ElementId, Weak<Member>>>,
}
pub(super) struct Member {
    popup: ElementId,
    order: u64,
    registry: Weak<Registry>,
    parent: RefCell<Weak<Member>>,
    children: RefCell<BTreeMap<u64, Stack>>,
    geometry: Cell<(f32, f32, bool)>,
    topology: Cell<Option<u64>>,
    alive: Cell<bool>,
    open: Cell<bool>,
    pub nested: StateCell<bool>,
    pub stack: StateCell<Stack>,
}
impl Member {
    pub fn new(ctx: &mut BuildContext, popup: ElementId) -> gfx_ui::errors::Result<Rc<Self>> {
        let registry = ctx.window_shared(Registry::default);
        let live = registry.upgrade().expect("window owns Drawer registry");
        let order = live
            .next
            .get()
            .checked_add(1)
            .expect("Drawer order exhausted");
        live.next.set(order);
        let member = Rc::new(Self {
            popup,
            order,
            registry,
            parent: RefCell::default(),
            children: RefCell::default(),
            geometry: Cell::default(),
            topology: Cell::new(None),
            alive: Cell::new(true),
            open: Cell::new(false),
            nested: StateCell::new(false),
            stack: StateCell::default(),
        });
        live.by_popup
            .borrow_mut()
            .insert(popup, Rc::downgrade(&member));
        let weak = Rc::downgrade(&member);
        ctx.on_unmount(popup, move |_| {
            if let Some(member) = weak.upgrade() {
                member.retire();
            }
            Ok(())
        })?;
        Ok(member)
    }

    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        let topology = ctx.tree.structure_generation();
        if !self.alive.get() || self.topology.get() == Some(topology) {
            return Ok(());
        }
        let Some(registry) = self.registry.upgrade() else {
            return Ok(());
        };
        let parent = {
            let live = registry.by_popup.borrow();
            ctx.tree
                .node(self.popup)?
                .ancestors()
                .skip(1)
                .find_map(|node| {
                    live.get(&node.id())
                        .and_then(Weak::upgrade)
                        .filter(|m| m.alive.get())
                })
        };
        self.topology.set(Some(topology));
        let next = parent.as_ref().map_or_else(Weak::new, Rc::downgrade);
        if !self.parent.borrow().ptr_eq(&next) {
            let old = self.parent.replace(next);
            if let Some(old) = old.upgrade() {
                old.child(self.order, None);
            }
            self.nested.set_if_changed(parent.is_some());
            self.publish();
        }
        Ok(())
    }

    pub fn report(&self, height: f32, progress: f32, swiping: bool) {
        let next = (height, progress, swiping);
        if self.geometry.replace(next) != next {
            self.publish();
        }
    }

    pub fn set_open(&self, open: bool) {
        if self.open.replace(open) != open {
            self.publish();
        }
    }

    fn child(&self, order: u64, report: Option<Stack>) {
        let changed = {
            let mut children = self.children.borrow_mut();
            if let Some(report) = report {
                children.insert(order, report) != Some(report)
            } else {
                children.remove(&order).is_some()
            }
        };
        if changed {
            self.publish();
        }
    }

    fn publish(&self) {
        if !self.alive.get() {
            return;
        }
        let nested = {
            let children = self.children.borrow();
            children
                .last_key_value()
                .map_or_else(Stack::default, |(_, top)| Stack {
                    count: children.values().map(|child| child.count).sum(),
                    ..*top
                })
        };
        self.stack.set_if_changed(nested);
        let parent = self.parent.borrow().upgrade();
        if let Some(parent) = parent {
            let (height, progress, swiping) = self.geometry.get();
            parent.child(
                self.order,
                self.open.get().then_some(Stack {
                    count: nested.count + 1,
                    height: if nested.height > 0.0 {
                        nested.height
                    } else {
                        height
                    },
                    progress: if nested.count > 0 {
                        nested.progress
                    } else {
                        progress
                    },
                    swiping: if nested.count > 0 {
                        nested.swiping
                    } else {
                        swiping
                    },
                }),
            );
        }
    }

    pub fn retire(&self) {
        if self.alive.replace(false) {
            if let Some(registry) = self.registry.upgrade() {
                registry.by_popup.borrow_mut().remove(&self.popup);
            }
            if let Some(parent) = self.parent.take().upgrade() {
                parent.child(self.order, None);
            }
        }
    }
}
impl Drop for Member {
    fn drop(&mut self) {
        self.retire();
    }
}
