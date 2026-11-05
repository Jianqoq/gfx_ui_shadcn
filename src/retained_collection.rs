//! Fragment rendering into an existing native host: retained identities and atomic structure.
use crate::bindings::Bindings;
use gfx_ui::{
    build::{BuildContext, Widget, WidgetTraceNode},
    elements::{DynChildId, DynChildren, DynChildrenHandle, DynMutationBatch, DynMutationOutcome},
    layout::StyleExt,
    var::{State, StateCell},
};
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};

/// Renderers bind these sources once. Reordering does not rebuild the native widget.
#[derive(Clone)]
pub struct CollectionItem<T: Clone + PartialEq + 'static> {
    pub value: State<T>,
    pub index: StateCell<usize>,
}
#[derive(Clone)]
struct Row<T: Clone + PartialEq + 'static> {
    id: DynChildId,
    item: CollectionItem<T>,
}
type Equal<T> = Rc<dyn Fn(&T, &T) -> bool>;
type Factory<T> =
    Rc<dyn Fn(&mut DynMutationBatch, usize, CollectionItem<T>) -> anyhow::Result<DynChildId>>;
struct Inner<T: Clone + PartialEq + 'static> {
    alive: Cell<bool>,
    source: State<Vec<T>>,
    equal: Equal<T>,
    host: DynChildrenHandle,
    factory: Factory<T>,
    rows: RefCell<Vec<Row<T>>>,
    pending: Cell<bool>,
    planning: Cell<bool>,
    dirty: Cell<bool>,
    attempted: Cell<Option<u64>>,
    bindings: Bindings,
    report: Rc<dyn Fn(anyhow::Error)>,
}
pub(crate) struct RetainedCollection<T: Clone + PartialEq + 'static>(Rc<Inner<T>>);
/// Read-only commit barrier for consumers that must focus newly projected native rows.
#[derive(Clone)]
pub(crate) struct Projection<T: Clone + PartialEq + 'static>(Weak<Inner<T>>);
impl<T: Clone + PartialEq + 'static> Projection<T> {
    pub(crate) fn is_live(&self) -> bool {
        self.0.upgrade().is_some_and(|inner| inner.alive.get())
    }
    pub(crate) fn ready(&self, expected: &[T]) -> Option<bool> {
        let inner = self.0.upgrade().filter(|inner| inner.alive.get())?;
        if inner.pending.get() || inner.planning.get() {
            return Some(false);
        }
        let revision = inner.source.revision();
        let source = inner.source.get_ref().clone();
        let rows = inner.rows.borrow().clone();
        let committed: Vec<_> = rows
            .iter()
            .map(|row| row.item.value.get_ref().clone())
            .collect();
        Some(
            source == expected
                && committed == expected
                && inner.attempted.get() == Some(revision)
                && inner.source.revision() == revision,
        )
    }
}
impl<T: Clone + PartialEq + 'static> RetainedCollection<T> {
    pub(crate) fn projection(&self) -> Projection<T> {
        Projection(Rc::downgrade(&self.0))
    }
}

struct Lease<T: Clone + PartialEq + 'static>(Weak<Inner<T>>);
impl<T: Clone + PartialEq + 'static> Drop for Lease<T> {
    fn drop(&mut self) {
        if let Some(inner) = self.0.upgrade() {
            inner.retire();
        }
    }
}
impl<T: Clone + PartialEq + 'static> Drop for RetainedCollection<T> {
    fn drop(&mut self) {
        self.0.retire();
    }
}
struct Planning<'a>(&'a Cell<bool>);
impl Drop for Planning<'_> {
    fn drop(&mut self) {
        self.0.set(false);
    }
}
impl<T: Clone + PartialEq + 'static> RetainedCollection<T> {
    /// Owns the host's leading dynamic range. Other dynamic children may follow it;
    /// ordinary authored children remain outside the range. No layout wrapper is introduced.
    /// The factory follows DynMutationBatch's candidate-only setup contract.
    pub fn mount<W: Widget + StyleExt + WidgetTraceNode + 'static>(
        ctx: &mut BuildContext,
        host: &mut DynChildren,
        source: State<Vec<T>>,
        equal: Equal<T>,
        render: impl Fn(&mut Box<W>, &mut BuildContext, CollectionItem<T>) -> gfx_ui::errors::Result<()>
        + 'static,
    ) -> gfx_ui::errors::Result<Self> {
        let render = Rc::new(render);
        let factory: Factory<T> = Rc::new(move |batch, index, item| {
            let render = render.clone();
            Ok(batch.insert_with::<W, _>(index, move |widget, ctx| render(widget, ctx, item))?)
        });
        let reporter = ctx.error_reporter();
        let inner = Rc::new(Inner {
            alive: Cell::new(true),
            source: source.clone(),
            equal,
            host: host.handle(),
            factory,
            rows: RefCell::new(Vec::new()),
            pending: Cell::new(false),
            planning: Cell::new(false),
            dirty: Cell::new(true),
            attempted: Cell::new(None),
            bindings: Bindings::default(),
            report: Rc::new(move |error| reporter.report(error)),
        });
        let weak = Rc::downgrade(&inner);
        let watcher = source.watch(move || {
            if let Some(inner) = weak.upgrade() {
                inner.dirty.set(true);
                if let Err(error) = inner.synchronize() {
                    (inner.report)(error);
                }
            }
        });
        inner.bindings.on_retire(move || drop(watcher));
        let lease = Lease(Rc::downgrade(&inner));
        ctx.on_unmount(host.id(), move |_| {
            drop(lease);
            Ok(())
        })?;
        let result = Self(inner);
        result.0.synchronize()?;
        Ok(result)
    }
}
impl<T: Clone + PartialEq + 'static> Inner<T> {
    fn synchronize(self: &Rc<Self>) -> anyhow::Result<()> {
        if !self.alive.get() || self.pending.get() || self.planning.replace(true) {
            return Ok(());
        }
        let _planning = Planning(&self.planning);
        for _ in 0..64 {
            let revision = self.source.revision();
            if self.attempted.get() == Some(revision) && !self.dirty.replace(false) {
                return Ok(());
            }
            self.dirty.set(false);
            let values = self.source.get_ref().clone();
            let old = self.rows.borrow().clone();
            // Copy before comparator calls: application equality can publish a newer source.
            let previous: Vec<_> = old.iter().map(|r| r.item.value.get_ref().clone()).collect();
            let mut used = vec![false; old.len()];
            let matches: Vec<_> = values
                .iter()
                .map(|value| {
                    let index = previous
                        .iter()
                        .enumerate()
                        .position(|(i, v)| !used[i] && (self.equal)(v, value));
                    if let Some(index) = index {
                        used[index] = true;
                    }
                    index
                })
                .collect();
            if !self.alive.get() {
                return Ok(());
            }
            if revision != self.source.revision() {
                continue;
            }
            let mut batch = self.host.batch();
            let mut structural = false;
            let mut current = Vec::new();
            for (i, row) in old.iter().enumerate() {
                if used[i] {
                    current.push(row.id);
                } else {
                    batch.remove(row.id)?;
                    structural = true;
                }
            }
            let mut next = Vec::with_capacity(values.len());
            for (index, (value, matched)) in values.iter().zip(matches).enumerate() {
                let row = if let Some(previous) = matched {
                    let row = old[previous].clone();
                    let position = current.iter().position(|id| *id == row.id).unwrap();
                    if position != index {
                        batch.move_child(row.id, index)?;
                        current.remove(position);
                        current.insert(index, row.id);
                        structural = true;
                    }
                    row
                } else {
                    let item = CollectionItem {
                        value: State::new(value.clone()),
                        index: StateCell::new(index),
                    };
                    let id = (self.factory)(&mut batch, index, item.clone())?;
                    current.insert(index, id);
                    structural = true;
                    Row { id, item }
                };
                next.push(row);
            }
            self.attempted.set(Some(revision));
            if !structural {
                self.rows.replace(next.clone());
                self.publish(&next, &values);
                if self.source.revision() != revision || self.dirty.get() {
                    continue;
                }
                return Ok(());
            }
            self.pending.set(true);
            let ticket = match self.host.submit(batch) {
                Ok(ticket) => ticket,
                Err(error) => {
                    self.pending.set(false);
                    return Err(error.into());
                }
            };
            // Keep cleanup ownership until the ticket settles, even when its public owner drops.
            let inner = self.clone();
            ticket.on_complete(move |outcome| {
                if matches!(outcome, DynMutationOutcome::Committed { .. }) {
                    inner.rows.replace(next.clone());
                    if inner.alive.get() {
                        inner.publish(&next, &values);
                    }
                }
                // Keep the commit gate during row publication too. A row observer may
                // replace the source; nested publication must wait until old updates finish.
                inner.pending.set(false);
                if !inner.alive.get() {
                    let rows = inner.rows.take();
                    inner.cleanup(&rows);
                    return;
                }
                // A rejected candidate leaves old structure and old row values untouched.
                // Retry only for a newer source, not an endlessly failing candidate factory.
                if (inner.source.revision() != revision || inner.dirty.get())
                    && let Err(error) = inner.synchronize()
                {
                    (inner.report)(error);
                }
            });
            return Ok(());
        }
        anyhow::bail!("collection source did not stabilize during equality comparison")
    }
    fn publish(&self, rows: &[Row<T>], values: &[T]) {
        for (index, (row, value)) in rows.iter().zip(values).enumerate() {
            if !self.alive.get() {
                return;
            }
            row.item.value.set_if_changed(value.clone());
            row.item.index.set_if_changed(index);
        }
    }
    fn cleanup(&self, rows: &[Row<T>]) {
        if rows.is_empty() {
            return;
        }
        let mut batch = self.host.batch();
        for row in rows {
            if batch.remove(row.id).is_err() {
                return;
            }
        }
        let _ = self.host.submit(batch);
    }
    fn retire(&self) {
        if !self.alive.replace(false) {
            return;
        }
        self.bindings.clear();
        if !self.pending.get() {
            let rows = self.rows.take();
            self.cleanup(&rows);
        }
    }
}
#[cfg(test)]
mod tests;
