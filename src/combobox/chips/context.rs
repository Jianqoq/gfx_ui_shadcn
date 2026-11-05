//! Per-container chip membership, source selectors and focus intents follow committed native rows.
use super::super::ComboboxContext;
use crate::{data::Reading as DataReading, owner::Owner, retained_collection::Projection};
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    var::StateCell,
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
};
struct Index<T: Clone + PartialEq + 'static> {
    entries: RefCell<HashMap<ElementId, Weak<Inner<T>>>>,
}
pub(super) struct Entry {
    pub id: ElementId,
    pub alive: Cell<bool>,
}
pub(super) struct Pending {
    pub origin: ElementId,
    pub index: Option<usize>,
}
pub(super) struct Inner<T: Clone + PartialEq + 'static> {
    pub owner: Owner,
    pub id: ElementId,
    alive: Cell<bool>,
    root: RefCell<Option<ComboboxContext<T>>>,
    index: Weak<Index<T>>,
    data: DataReading,
    redraw: Rc<Cell<bool>>,
    revision: Cell<u64>,
    nodes: RefCell<HashMap<ElementId, Weak<Entry>>>,
    pub order: RefCell<Vec<ElementId>>,
    prepared: Cell<Option<(u64, u64, u64, u64)>>,
    pub has_slot: StateCell<bool>,
    pub highlighted: Cell<Option<usize>>,
    pub pending: RefCell<Option<Pending>>,
    projections: RefCell<Vec<Projection<T>>>,
    generation: Cell<u64>,
}
#[derive(Clone)]
pub struct ComboboxChipsContext<T: Clone + PartialEq + 'static = String>(pub(super) Weak<Inner<T>>);
struct Lease<T: Clone + PartialEq + 'static>(Rc<Inner<T>>);
impl<T: Clone + PartialEq + 'static> Drop for Lease<T> {
    fn drop(&mut self) {
        self.0.retire();
    }
}
impl<T: Clone + PartialEq + 'static> ComboboxChipsContext<T> {
    pub(super) fn inner(&self) -> anyhow::Result<Rc<Inner<T>>> {
        self.0
            .upgrade()
            .filter(|inner| inner.alive.get())
            .ok_or_else(|| anyhow::anyhow!("Combobox Chips has retired"))
    }
    pub fn root(&self) -> anyhow::Result<ComboboxContext<T>> {
        self.inner()?.root()
    }
    pub(super) fn prepare(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        self.inner()?.prepare(ctx)
    }
    pub(in crate::combobox) fn track(&self, projection: Projection<T>) -> anyhow::Result<()> {
        let inner = self.inner()?;
        let mut projections = inner.projections.borrow_mut();
        projections.retain(Projection::is_live);
        projections.push(projection);
        Ok(())
    }
    pub(super) fn focus(&self, origin: ElementId, index: Option<usize>) -> anyhow::Result<()> {
        let inner = self.inner()?;
        inner.highlighted.set(index);
        inner.pending.replace(Some(Pending { origin, index }));
        inner.redraw.set(true);
        Ok(())
    }
    /// None means a renderer has not committed yet. Some(None) consumes an unavailable target.
    pub(super) fn resolve_focus(
        &self,
        current: Option<ElementId>,
    ) -> anyhow::Result<Option<Option<ElementId>>> {
        let inner = self.inner()?;
        let Some((origin, index)) = inner.pending.borrow().as_ref().map(|p| (p.origin, p.index))
        else {
            return Ok(None);
        };
        if current.is_some_and(|id| id != origin) {
            inner.pending.take();
            return Ok(Some(None));
        }
        let root = inner.root()?.model()?;
        let state = root.config()?.state;
        let revision = state.value.revision();
        let values = state.value.get_ref().values().to_vec();
        let projections = inner.projections.borrow().clone();
        if projections.iter().any(|p| p.ready(&values) == Some(false))
            || state.value.revision() != revision
        {
            return Ok(None);
        }
        inner.pending.take();
        Ok(Some(match index {
            Some(index) => inner.order.borrow().get(index).copied(),
            None => root.0.input.get(),
        }))
    }
}
impl<T: Clone + PartialEq + 'static> Inner<T> {
    pub(super) fn new(
        ctx: &mut BuildContext,
        root: &impl Widget,
    ) -> gfx_ui::errors::Result<Rc<Self>> {
        let owner = Owner::new(ctx, root, "Combobox Chips")?;
        let index = ctx.window_shared(|| Index::<T> {
            entries: RefCell::default(),
        });
        let redraw = root.get_base().get_redraw_signal();
        let data = DataReading::new(ctx, Rc::downgrade(&redraw));
        let inner = Rc::new(Self {
            owner,
            id: root.id(),
            alive: Cell::new(true),
            root: RefCell::new(None),
            index: index.clone(),
            data,
            redraw,
            revision: Cell::new(0),
            nodes: RefCell::default(),
            order: RefCell::default(),
            prepared: Cell::new(None),
            has_slot: StateCell::new(false),
            highlighted: Cell::new(None),
            pending: RefCell::new(None),
            projections: RefCell::default(),
            generation: Cell::new(0),
        });
        let index = index.upgrade().unwrap();
        index
            .entries
            .borrow_mut()
            .insert(root.id(), Rc::downgrade(&inner));
        let lease = Lease(inner.clone());
        ctx.on_unmount(root.id(), move |_| {
            drop(lease);
            Ok(())
        })?;
        Ok(inner)
    }
    pub(super) fn context(self: &Rc<Self>) -> ComboboxChipsContext<T> {
        ComboboxChipsContext(Rc::downgrade(self))
    }
    pub(super) fn bind(&self, ctx: &BuildContext, root: &ComboboxContext<T>) -> anyhow::Result<()> {
        self.owner.validate(ctx)?;
        root.model()?.validate(ctx)?;
        self.root.replace(Some(root.clone()));
        self.generation.set(self.generation.get().wrapping_add(1));
        self.highlighted.set(None);
        self.pending.take();
        self.changed();
        Ok(())
    }
    pub(super) fn root(&self) -> anyhow::Result<ComboboxContext<T>> {
        anyhow::ensure!(self.alive.get(), "Combobox Chips has retired");
        self.root
            .borrow()
            .clone()
            .ok_or_else(|| anyhow::anyhow!("Combobox Chips is not configured"))
    }
    fn changed(&self) {
        self.revision.set(self.revision.get().wrapping_add(1));
        self.prepared.set(None);
        self.redraw.set(true);
    }
    pub(super) fn register(
        self: &Rc<Self>,
        entry: &Rc<Entry>,
        bindings: &crate::bindings::Bindings,
    ) {
        self.nodes
            .borrow_mut()
            .insert(entry.id, Rc::downgrade(entry));
        self.changed();
        let context = self.context();
        let entry = entry.clone();
        bindings.on_retire(move || {
            entry.alive.set(false);
            if let Ok(inner) = context.inner() {
                let remove = inner
                    .nodes
                    .borrow()
                    .get(&entry.id)
                    .is_some_and(|current| current.ptr_eq(&Rc::downgrade(&entry)));
                if remove {
                    inner.nodes.borrow_mut().remove(&entry.id);
                    inner.changed();
                }
            }
        });
    }
    pub(super) fn prepare(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        self.owner.validate(ctx)?;
        self.root()?.model()?.validate(ctx)?;
        let key = (
            ctx.tree.structure_generation(),
            self.revision.get(),
            self.data.revision(),
            self.data.presence_revision(),
        );
        if self.prepared.get() == Some(key) {
            return Ok(());
        }
        let mut order = Vec::new();
        let mut has_slot = false;
        let mut stack: Vec<_> = ctx.tree.children(self.id)?.into_iter().rev().collect();
        while let Some(id) = stack.pop() {
            if !self.data.is_mounted(ctx, id) {
                continue;
            }
            has_slot |= self.data.matches(ctx, id, "slot", "combobox-chip");
            if self
                .nodes
                .borrow()
                .get(&id)
                .and_then(Weak::upgrade)
                .is_some_and(|entry| entry.alive.get())
            {
                order.push(id);
            }
            stack.extend(ctx.tree.children(id)?.into_iter().rev());
        }
        self.prepared.set(Some(key));
        self.order.replace(order);
        self.has_slot.set_if_changed(has_slot);
        Ok(())
    }
    pub(super) fn generation(&self) -> u64 {
        self.generation.get()
    }
    pub(super) fn is_current(&self, generation: u64) -> bool {
        self.alive.get() && self.generation.get() == generation
    }
    fn retire(&self) {
        if !self.alive.replace(false) {
            return;
        }
        self.root.take();
        self.nodes.borrow_mut().clear();
        self.order.borrow_mut().clear();
        self.pending.take();
        self.projections.borrow_mut().clear();
        self.has_slot.set(false);
        if let Some(index) = self.index.upgrade() {
            index.entries.borrow_mut().remove(&self.id);
        }
    }
}
pub(in crate::combobox) fn nearest<T: Clone + PartialEq + 'static>(
    ctx: &mut BuildContext,
    id: ElementId,
) -> anyhow::Result<Option<ComboboxChipsContext<T>>> {
    let index = ctx
        .window_shared(|| Index::<T> {
            entries: RefCell::default(),
        })
        .upgrade()
        .unwrap();
    let entries = index.entries.borrow();
    for node in ctx.tree.node(id)?.ancestors() {
        if let Some(inner) = entries
            .get(&node.id())
            .and_then(Weak::upgrade)
            .filter(|inner| inner.alive.get())
        {
            return Ok(Some(inner.context()));
        }
    }
    Ok(None)
}
