//! Native data-* attributes for structural selectors, independent of layout and semantics.
use crate::bindings::Bindings;
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::Rect,
    ids::ElementId,
    layout::{LayoutTreeScope, StyleExt},
    macros::component,
    var::State,
};
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, HashMap},
    rc::{Rc, Weak},
};
/// Unprefixed data-* keys. Absence and the empty string are different values.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Attributes(BTreeMap<String, String>);
impl Attributes {
    pub fn with(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.0.insert(key.into(), value.into());
        self
    }
    pub fn get(&self, key: &str) -> Option<&str> {
        self.0.get(key).map(String::as_str)
    }
}
struct Index {
    next: Cell<u64>,
    revision: Cell<u64>,
    entries: RefCell<HashMap<ElementId, BTreeMap<u64, Weak<Entry>>>>,
    redraw: Weak<Cell<bool>>,
}
impl Index {
    fn new(redraw: Weak<Cell<bool>>) -> Self {
        Self {
            next: Cell::new(0),
            revision: Cell::new(0),
            entries: RefCell::default(),
            redraw,
        }
    }
    fn changed(&self) {
        self.revision.set(self.revision.get().wrapping_add(1));
        if let Some(redraw) = self.redraw.upgrade() {
            redraw.set(true);
        }
    }
}
struct Entry {
    id: ElementId,
    token: u64,
    scope: LayoutTreeScope,
    alive: Cell<bool>,
    generation: Cell<u64>,
    values: RefCell<Attributes>,
    source: RefCell<Option<State<Attributes>>>,
    index: Weak<Index>,
    bindings: Bindings,
}
impl Entry {
    fn publish(&self) {
        if !self.alive.get() {
            return;
        }
        let source = self.source.borrow().clone();
        let Some(source) = source else {
            return;
        };
        let values = source.get_ref().clone();
        if *self.values.borrow() != values {
            self.values.replace(values);
            if let Some(index) = self.index.upgrade() {
                index.changed();
            }
        }
    }
    fn bind_source(self: &Rc<Self>, source: &State<Attributes>) {
        self.bindings.clear();
        let generation = self.generation.get().wrapping_add(1);
        self.generation.set(generation);
        self.source.replace(Some(source.clone()));
        let weak = Rc::downgrade(self);
        let watch = source.watch(move || {
            if let Some(entry) = weak.upgrade()
                && entry.generation.get() == generation
            {
                entry.publish();
            }
        });
        self.bindings.on_retire(move || drop(watch));
        self.publish();
    }
    fn retire(&self) {
        if !self.alive.replace(false) {
            return;
        }
        self.generation.set(self.generation.get().wrapping_add(1));
        self.bindings.clear();
        self.source.borrow_mut().take();
        self.values.replace(Attributes::default());
        if let Some(index) = self.index.upgrade() {
            let mut entries = index.entries.borrow_mut();
            if let Some(owners) = entries.get_mut(&self.id) {
                owners.remove(&self.token);
                if owners.is_empty() {
                    entries.remove(&self.id);
                }
            }
            drop(entries);
            index.changed();
        }
    }
}
struct Lease(Rc<Entry>);
impl Drop for Lease {
    fn drop(&mut self) {
        self.0.retire();
    }
}
/// A provider's stable priority is its native alias construction order; outer aliases override
/// only keys they supply. Reconfiguration never changes this priority.
pub(crate) struct Provider(Rc<Entry>);
impl Drop for Provider {
    fn drop(&mut self) {
        self.0.retire();
    }
}
impl Provider {
    pub fn new(ctx: &mut BuildContext, root: &impl Widget) -> anyhow::Result<Self> {
        ctx.validate_owner(root.id())?;
        let reading = Reading::new(ctx, Rc::downgrade(&root.get_base().get_redraw_signal()));
        let index = reading.0.upgrade().expect("window owns data index");
        let token = index
            .next
            .get()
            .checked_add(1)
            .ok_or_else(|| anyhow::anyhow!("Native data provider IDs exhausted"))?;
        index.next.set(token);
        let entry = Rc::new(Entry {
            id: root.id(),
            token,
            scope: ctx.tree.scope().clone(),
            alive: Cell::new(true),
            generation: Cell::new(0),
            values: RefCell::default(),
            source: RefCell::default(),
            index: reading.0,
            bindings: Bindings::default(),
        });
        let lease = Lease(entry.clone());
        ctx.on_unmount(root.id(), move |_| {
            drop(lease);
            Ok(())
        })?;
        index
            .entries
            .borrow_mut()
            .entry(root.id())
            .or_default()
            .insert(token, Rc::downgrade(&entry));
        index.changed();
        Ok(Self(entry))
    }
    pub fn bind(&self, ctx: &BuildContext, source: &State<Attributes>) -> anyhow::Result<()> {
        let entry = &self.0;
        anyhow::ensure!(
            &entry.scope == ctx.tree.scope(),
            "Native data provider belongs to another window"
        );
        anyhow::ensure!(entry.alive.get(), "Native data provider has retired");
        ctx.validate_owner(entry.id)?;
        entry.bind_source(source);
        Ok(())
    }
}
#[derive(Clone)]
pub(crate) struct Reading(Weak<Index>);
impl Reading {
    pub fn new(ctx: &mut BuildContext, redraw: Weak<Cell<bool>>) -> Self {
        Self(ctx.window_shared(|| Index::new(redraw)))
    }
    pub fn revision(&self) -> u64 {
        self.0.upgrade().map_or(0, |index| index.revision.get())
    }
    pub fn contains(&self, id: ElementId, key: &str) -> bool {
        let Some(index) = self.0.upgrade() else {
            return false;
        };
        index.entries.borrow().get(&id).is_some_and(|owners| {
            owners
                .values()
                .rev()
                .filter_map(Weak::upgrade)
                .any(|entry| entry.alive.get() && entry.values.borrow().get(key).is_some())
        })
    }
    pub fn matches(&self, id: ElementId, key: &str, value: &str) -> bool {
        let Some(index) = self.0.upgrade() else {
            return false;
        };
        index.entries.borrow().get(&id).is_some_and(|owners| {
            owners
                .values()
                .rev()
                .filter_map(Weak::upgrade)
                .filter(|entry| entry.alive.get())
                .find_map(|entry| entry.values.borrow().get(key).map(|actual| actual == value))
                .unwrap_or(false)
        })
    }
}
/// Caller-authored data attributes on a retained native root, without an extra layout node.
#[component(hierarchy:root,initialize:initialize)]
pub struct DataAttributes<W: Widget + StyleExt = Rect> {
    #[child]
    pub root: W,
    #[default(None)]
    provider: Option<Provider>,
}
impl<W: Widget + StyleExt> DataAttributes<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.provider = Some(Provider::new(ctx, self.root.as_ref())?);
        Ok(())
    }
    pub fn configure(&self, ctx: &BuildContext, source: &State<Attributes>) -> anyhow::Result<()> {
        self.provider.as_ref().unwrap().bind(ctx, source)
    }
}

#[cfg(test)]
mod tests;
