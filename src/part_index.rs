//! Window-local structural selectors shared by native component families, never layout offsets.
use crate::bindings::Bindings;
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    layout::LayoutTreeScope,
    var::StateCell,
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
};
pub(crate) trait Family: Sized + 'static {
    const NAME: &'static str;
    const ATTRIBUTE_SELECTORS: bool = false;
    /// Families whose only attribute dependency is data-slot can ignore high-frequency
    /// changes to unrelated control state. Presence is tracked independently below.
    const SLOT_SELECTORS: bool = false;
    const SOURCE_ARIA_SELECTORS: bool = false;
    type Kind: Copy + 'static;
    type Scope: Copy + PartialEq + 'static;
    type Facts: Copy + Default + PartialEq + 'static;
    fn compute(
        ctx: &BuildContext,
        live: &Entries<Self>,
        data: &crate::data::Reading,
    ) -> gfx_ui::errors::Result<HashMap<ElementId, Self::Facts>>;
}
pub(crate) type Entries<F> = HashMap<ElementId, Rc<Entry<F>>>;
pub(crate) struct Entry<F: Family> {
    pub id: ElementId,
    pub kind: F::Kind,
    pub scope: Cell<Option<F::Scope>>,
    alive: Cell<bool>,
    facts: StateCell<F::Facts>,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct PreparedRevision {
    topology: u64,
    parts: u64,
    presence: u64,
    data: u64,
    source_aria: u64,
}
struct Index<F: Family> {
    entries: RefCell<HashMap<ElementId, Weak<Entry<F>>>>,
    revision: Cell<u64>,
    prepared: Cell<Option<PreparedRevision>>,
    data: crate::data::Reading,
    redraw: Weak<Cell<bool>>,
}
impl<F: Family> Index<F> {
    fn new(redraw: Weak<Cell<bool>>, data: crate::data::Reading) -> Self {
        Self {
            entries: RefCell::default(),
            revision: Cell::new(0),
            prepared: Cell::new(None),
            data,
            redraw,
        }
    }
    fn changed(&self) {
        self.revision.set(self.revision.get().wrapping_add(1));
        if let Some(signal) = self.redraw.upgrade() {
            signal.set(true);
        }
    }
    fn refresh(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        let key = PreparedRevision {
            topology: ctx.tree.structure_generation(),
            parts: self.revision.get(),
            presence: self.data.presence_revision(),
            data: if F::ATTRIBUTE_SELECTORS {
                self.data.revision()
            } else if F::SLOT_SELECTORS {
                self.data.slot_revision().0
            } else {
                0
            },
            source_aria: if F::SOURCE_ARIA_SELECTORS {
                self.data.aria_revision()
            } else {
                0
            },
        };
        if self.prepared.get() == Some(key) {
            return Ok(());
        }
        let mut live: Entries<F> = HashMap::new();
        let mut absent = Vec::new();
        for (&id, weak) in self.entries.borrow().iter() {
            if let Some(entry) = weak.upgrade()
                && entry.alive.get()
                && ctx.tree.has_node(id)
            {
                if self.data.is_mounted(ctx, id) {
                    live.insert(id, entry);
                } else {
                    absent.push(entry);
                }
            }
        }
        let facts = F::compute(ctx, &live, &self.data)?;
        self.prepared.set(Some(key));
        // Clients compute private style facts. Publishing never holds membership borrows or
        // performs layout; actual Taffy geometry and explicit caller declarations stay authoritative.
        for (id, facts) in facts {
            if let Some(entry) = live.get(&id) {
                entry.facts.set_if_changed(facts);
            }
        }
        // Render-null membership is independent of CSS-like hiding and attribute selectors.
        // Retained native objects must not preserve style facts for an absent source subtree.
        for entry in absent {
            entry.facts.set_if_changed(F::Facts::default());
        }
        Ok(())
    }
}
fn retire<F: Family>(index: &Weak<Index<F>>, entry: &Weak<Entry<F>>) {
    if let Some(entry) = entry.upgrade()
        && entry.alive.replace(false)
        && let Some(index) = index.upgrade()
    {
        // A stale alias/teardown lease cannot erase a newer registration reusing the same root.
        if index
            .entries
            .borrow()
            .get(&entry.id)
            .is_some_and(|current| current.ptr_eq(&Rc::downgrade(&entry)))
        {
            index.entries.borrow_mut().remove(&entry.id);
            index.changed();
        }
    }
}
struct Retirement<F: Family> {
    index: Weak<Index<F>>,
    entry: Weak<Entry<F>>,
}
impl<F: Family> Drop for Retirement<F> {
    fn drop(&mut self) {
        retire(&self.index, &self.entry)
    }
}
pub(crate) struct Part<F: Family> {
    index: Weak<Index<F>>,
    entry: Rc<Entry<F>>,
    window: LayoutTreeScope,
    consumed_layout_facts: Option<Rc<Cell<Option<F::Facts>>>>,
    pub bindings: Bindings,
}
impl<F: Family> Drop for Part<F> {
    fn drop(&mut self) {
        retire(&self.index, &Rc::downgrade(&self.entry));
        // The native node lease can outlive the Rust part. Retire its computations now,
        // rather than retaining subscriptions/resources until that separate node is removed.
        self.bindings.clear();
    }
}
impl<F: Family> Part<F> {
    pub fn new(
        ctx: &mut BuildContext,
        root: &impl Widget,
        kind: F::Kind,
    ) -> gfx_ui::errors::Result<Self> {
        let id = root.id();
        let redraw = Rc::downgrade(&root.get_base().get_redraw_signal());
        let data = crate::data::Reading::new(ctx, redraw.clone());
        let index = ctx.window_shared(|| Index::<F>::new(redraw, data));
        let entry = Rc::new(Entry {
            id,
            kind,
            scope: Cell::new(None),
            alive: Cell::new(true),
            facts: StateCell::new(F::Facts::default()),
        });
        let shared = index.upgrade().expect("window owns structural index");
        shared
            .entries
            .borrow_mut()
            .insert(id, Rc::downgrade(&entry));
        shared.changed();
        let part = Self {
            index,
            entry,
            window: ctx.tree.scope().clone(),
            consumed_layout_facts: None,
            bindings: Bindings::default(),
        };
        let retirement = Retirement {
            index: part.index.clone(),
            entry: Rc::downgrade(&part.entry),
        };
        ctx.on_unmount(id, move |_| {
            drop(retirement);
            Ok(())
        })?;
        part.bindings.attach(ctx, id)?;
        Ok(part)
    }
    pub fn is_alive(&self) -> bool {
        self.entry.alive.get() && self.index.strong_count() != 0
    }

    pub fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.window == *ctx.tree.scope(),
            "{} part belongs to another window",
            F::NAME
        );
        anyhow::ensure!(
            self.entry.alive.get() && ctx.tree.has_node(self.entry.id),
            "{} part has retired",
            F::NAME
        );
        Ok(())
    }
    pub fn verify_layout_inputs(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.validate(ctx)?;
        if self.consumed_layout_facts.is_some() {
            return Ok(());
        }
        let consumed = Rc::new(Cell::new(None));
        let state = Rc::downgrade(&consumed);
        let entry = Rc::downgrade(&self.entry);
        let index = self.index.clone();
        ctx.on_layout_inputs_prepared(self.entry.id, move |ctx| {
            let (Some(consumed), Some(entry), Some(index)) =
                (state.upgrade(), entry.upgrade(), index.upgrade())
            else {
                return Ok(false);
            };
            if !entry.alive.get() {
                return Ok(false);
            }
            index.refresh(ctx)?;
            let current = entry.facts.get_val();
            // A sibling may already have published new facts after this owner prepared.
            // Compare against what its layout actually consumed, rather than this refresh alone.
            Ok(consumed
                .replace(Some(current))
                .is_some_and(|value| value != current))
        })?;
        self.consumed_layout_facts = Some(consumed);
        Ok(())
    }

    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.validate(ctx)?;
        self.index
            .upgrade()
            .ok_or_else(|| anyhow::anyhow!("{} window has retired", F::NAME))?
            .refresh(ctx)?;
        if let Some(consumed) = &self.consumed_layout_facts {
            consumed.set(Some(self.entry.facts.get_val()));
        }
        Ok(())
    }
    pub fn reading(&self) -> Reading<F> {
        Reading {
            index: self.index.clone(),
            owner: Rc::downgrade(&self.entry),
            window: self.window.clone(),
        }
    }
    pub fn kind(&self) -> F::Kind {
        self.entry.kind
    }
    pub fn facts(&self) -> StateCell<F::Facts> {
        self.entry.facts.clone()
    }
    pub fn layout_revision(&self) -> Option<u64> {
        self.index.upgrade().map(|index| index.revision.get())
    }
    pub fn bind_scope_source(&self, source: &StateCell<F::Scope>) {
        let entry = Rc::downgrade(&self.entry);
        let index = self.index.clone();
        self.bindings.watch(source, move |scope| {
            if let Some(entry) = entry.upgrade().filter(|e| e.alive.get())
                && entry.scope.replace(Some(scope)) != Some(scope)
                && let Some(index) = index.upgrade()
            {
                index.changed();
            }
        });
    }
}

pub(crate) struct Reading<F: Family> {
    index: Weak<Index<F>>,
    owner: Weak<Entry<F>>,
    window: LayoutTreeScope,
}
pub(crate) struct PreparedPart<F: Family> {
    pub kind: F::Kind,
    pub facts: F::Facts,
    pub scope: Option<F::Scope>,
}
impl<F: Family> Reading<F> {
    pub(crate) fn prepared_revision(&self) -> Option<PreparedRevision> {
        self.index.upgrade()?.prepared.get()
    }

    pub(crate) fn prepared_part(&self, id: ElementId) -> Option<PreparedPart<F>> {
        let index = self.index.upgrade()?;
        let entry = index.entries.borrow().get(&id)?.upgrade()?;
        entry.alive.get().then(|| PreparedPart {
            kind: entry.kind,
            facts: entry.facts.get_val(),
            scope: entry.scope.get(),
        })
    }

    pub fn first_descendant(
        &self,
        ctx: &BuildContext,
        parent: ElementId,
        matches: impl Fn(&Entry<F>) -> bool,
    ) -> anyhow::Result<Option<ElementId>> {
        anyhow::ensure!(
            self.window == *ctx.tree.scope(),
            "{} selector belongs to another window",
            F::NAME
        );
        if self.owner.upgrade().is_none_or(|e| !e.alive.get()) {
            return Ok(None);
        }
        let Some(index) = self.index.upgrade() else {
            return Ok(None);
        };
        let entries = index.entries.borrow();
        let mut pending: Vec<_> = ctx.tree.node(parent)?.child_ids().collect();
        pending.reverse();
        while let Some(id) = pending.pop() {
            if let Some(entry) = entries.get(&id).and_then(Weak::upgrade)
                && entry.alive.get()
                && matches(&entry)
            {
                return Ok(Some(id));
            }
            let start = pending.len();
            pending.extend(ctx.tree.node(id)?.child_ids());
            pending[start..].reverse();
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests;
