//! Weak window-owned membership. Tree order is cached; user callbacks never run under borrows.
mod navigation;
mod node;
mod selection;
use super::{
    TabsActivationDirection, TabsChangeEvent, TabsChangeReason, TabsEvents, TabsListState,
    TabsOrientation, TabsState,
};
use crate::bindings::Bindings;
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    layout::LayoutTreeScope,
};
pub(super) use node::{Kind, Node};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
};
struct Config<T: Clone + PartialEq + 'static> {
    state: TabsState<T>,
    events: TabsEvents<T>,
}
pub(super) struct Inner<T: Clone + PartialEq + 'static> {
    alive: Cell<bool>,
    owner: ElementId,
    scope: LayoutTreeScope,
    generation: Cell<u64>,
    membership: Cell<u64>,
    epoch: Cell<u64>,
    config: RefCell<Option<Config<T>>>,
    nodes: RefCell<HashMap<ElementId, Weak<node::Inner<T>>>>,
    order: RefCell<Vec<ElementId>>,
    structure: Cell<Option<(u64, u64)>>,
    prepared: Cell<Option<(u64, u64)>>,
    initial_notify: Cell<bool>,
    honor_disabled: Cell<bool>,
    did_register: Cell<bool>,
    focused: Cell<Option<ElementId>>,
    highlighted: Cell<Option<usize>>,
    last_value: RefCell<Option<Option<T>>>,
    bindings: Bindings,
    redraw: Rc<Cell<bool>>,
}
pub(super) struct Model<T: Clone + PartialEq + 'static>(Rc<Inner<T>>);
impl<T: Clone + PartialEq + 'static> Clone for Model<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
pub struct TabsContext<T: Clone + PartialEq + 'static = usize>(Weak<Inner<T>>);
impl<T: Clone + PartialEq + 'static> Clone for TabsContext<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
struct Retirement<T: Clone + PartialEq + 'static>(Model<T>);
impl<T: Clone + PartialEq + 'static> Drop for Retirement<T> {
    fn drop(&mut self) {
        self.0.retire();
    }
}
impl<T: Clone + PartialEq + 'static> TabsContext<T> {
    pub(super) fn same_owner(&self, other: &Self) -> bool {
        self.0.ptr_eq(&other.0)
    }

    pub(super) fn model(&self) -> anyhow::Result<Model<T>> {
        self.0
            .upgrade()
            .filter(|i| i.alive.get())
            .map(Model)
            .ok_or_else(|| anyhow::anyhow!("Tabs context has retired"))
    }
    pub fn value(&self) -> anyhow::Result<gfx_ui::var::State<Option<T>>> {
        Ok(self.model()?.state()?.value)
    }
}
impl<T: Clone + PartialEq + 'static> Model<T> {
    pub fn new(ctx: &mut BuildContext, root: &impl Widget) -> gfx_ui::errors::Result<Self> {
        let model = Self(Rc::new(Inner {
            alive: Cell::new(true),
            owner: root.id(),
            scope: ctx.tree.scope().clone(),
            generation: Cell::new(0),
            membership: Cell::new(0),
            epoch: Cell::new(0),
            config: RefCell::new(None),
            nodes: RefCell::default(),
            order: RefCell::default(),
            structure: Cell::new(None),
            prepared: Cell::new(None),
            initial_notify: Cell::new(false),
            honor_disabled: Cell::new(false),
            did_register: Cell::new(false),
            focused: Cell::new(None),
            highlighted: Cell::new(None),
            last_value: RefCell::new(None),
            bindings: Bindings::default(),
            redraw: root.get_base().get_redraw_signal(),
        }));
        let retirement = Retirement(model.clone());
        ctx.on_unmount(root.id(), move |_| {
            drop(retirement);
            Ok(())
        })?;
        Ok(model)
    }
    pub fn context(&self) -> TabsContext<T> {
        TabsContext(Rc::downgrade(&self.0))
    }
    pub fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.0.alive.get() && ctx.tree.has_node(self.0.owner),
            "Tabs root has retired"
        );
        anyhow::ensure!(
            self.0.scope == *ctx.tree.scope(),
            "Tabs context belongs to another window"
        );
        Ok(())
    }
    pub fn configure(
        &self,
        ctx: &BuildContext,
        state: &TabsState<T>,
        events: TabsEvents<T>,
    ) -> anyhow::Result<()> {
        self.validate(ctx)?;
        self.0.bindings.clear();
        self.0
            .generation
            .set(self.0.generation.get().wrapping_add(1));
        self.0.initial_notify.set(state.implicit);
        self.0.honor_disabled.set(!state.implicit);
        self.0.did_register.set(false);
        let old = self.0.config.replace(Some(Config {
            state: state.clone(),
            events,
        }));
        drop(old);
        let weak = self.context();
        let live = Rc::new(Cell::new(true));
        let active = live.clone();
        let watch = state.value.watch(move || {
            if active.get()
                && let Ok(model) = weak.model()
            {
                model.invalidate();
            }
        });
        self.0.bindings.on_retire(move || {
            live.set(false);
            drop(watch)
        });
        let weak = self.context();
        self.0.bindings.watch(&state.orientation, move |_| {
            if let Ok(model) = weak.model() {
                model.invalidate();
            }
        });
        self.invalidate();
        Ok(())
    }
    pub fn state(&self) -> anyhow::Result<TabsState<T>> {
        self.0
            .config
            .borrow()
            .as_ref()
            .map(|c| c.state.clone())
            .ok_or_else(|| anyhow::anyhow!("Tabs is not configured"))
    }
    pub fn invalidate(&self) {
        if self.0.alive.get() {
            self.0.epoch.set(self.0.epoch.get().wrapping_add(1));
            self.0.redraw.set(true);
        }
    }
    fn members(&self) -> Vec<Node<T>> {
        let nodes = self.0.nodes.borrow();
        self.0
            .order
            .borrow()
            .iter()
            .filter_map(|id| nodes.get(id)?.upgrade())
            .filter(|n| n.alive.get())
            .map(Node)
            .collect()
    }
    pub fn prepare(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        self.validate(ctx)?;
        if self.0.config.borrow().is_none() {
            return Ok(());
        }
        for _ in 0..64 {
            let key = (ctx.tree.structure_generation(), self.0.epoch.get());
            if self.0.prepared.get() == Some(key) {
                return Ok(());
            }
            let structure = (key.0, self.0.membership.get());
            if self.0.structure.get() != Some(structure) {
                let mut order = Vec::new();
                let mut stack = vec![self.0.owner];
                while let Some(id) = stack.pop() {
                    if self
                        .0
                        .nodes
                        .borrow()
                        .get(&id)
                        .and_then(Weak::upgrade)
                        .is_some_and(|n| n.alive.get())
                    {
                        order.push(id);
                    }
                    stack.extend(ctx.tree.children(id)?.into_iter().rev());
                }
                self.0.order.replace(order);
                self.0.structure.set(Some(structure));
            }
            let generation = self.0.generation.get();
            self.fallback()?;
            // An automatic-change callback can retire or replace this root. Its old pass must
            // not publish against the replacement config, or dereference a retired controller.
            if !self.0.alive.get() {
                return Ok(());
            }
            if generation != self.0.generation.get() {
                continue;
            }
            self.publish()?;
            if self.0.alive.get() && self.0.epoch.get() == key.1 {
                self.0.prepared.set(Some(key));
                return Ok(());
            }
            if !self.0.alive.get() {
                return Ok(());
            }
        }
        anyhow::bail!("Tabs state did not stabilize")
    }
    fn publish(&self) -> anyhow::Result<()> {
        let state = self.state()?;
        let value = state.value.get_ref().clone();
        let members = self.members();
        let tabs: Vec<_> = members.iter().filter(|n| n.kind() == Kind::Tab).collect();
        let changed = self.0.last_value.borrow().as_ref() != Some(&value);
        let previous = self.0.last_value.replace(Some(value.clone()));
        drop(previous);
        // Base's composite owns a remembered index, independently of selection. Blurring must
        // not reset it; disabled tabs and a shifted index after removal remain keyboard targets.
        if self.0.highlighted.get().is_none() && !tabs.is_empty() {
            self.0.highlighted.set(Some(
                tabs.iter()
                    .position(|n| n.matches(value.as_ref()))
                    .unwrap_or(0),
            ));
        } else if changed
            && self.0.focused.get().is_none()
            && let Some(index) = tabs
                .iter()
                .position(|n| n.matches(value.as_ref()) && !n.disabled())
        {
            self.0.highlighted.set(Some(index));
        }
        let highlighted = self
            .0
            .highlighted
            .get()
            .and_then(|index| tabs.get(index))
            .map(|n| n.id());
        let generation = self.0.generation.get();
        for node in &members {
            if !self.0.alive.get() || self.0.generation.get() != generation {
                break;
            }
            let other = members
                .iter()
                .find(|other| other.kind() != node.kind() && other.matches(node.value().as_ref()))
                .map(Node::id);
            node.publish(
                node.matches(value.as_ref()),
                highlighted == Some(node.id()),
                other,
            );
        }
        Ok(())
    }
    fn retire(&self) {
        if !self.0.alive.replace(false) {
            return;
        }
        self.0
            .generation
            .set(self.0.generation.get().wrapping_add(1));
        self.0.bindings.clear();
        let nodes: Vec<_> = self
            .0
            .nodes
            .borrow_mut()
            .drain()
            .filter_map(|(_, n)| n.upgrade())
            .map(Node)
            .collect();
        for node in nodes {
            node.retire();
        }
        self.0.order.borrow_mut().clear();
        let old = self.0.config.take();
        let value = self.0.last_value.take();
        drop(value);
        drop(old);
    }
}

#[cfg(test)]
mod tests;
