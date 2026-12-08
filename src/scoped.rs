//! Window-local nonvisual context membership over native logical ancestry.
mod lifetime;
mod roots;
pub(crate) use roots::ProviderRoots;

use crate::bindings::Bindings;
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    layout::LayoutTreeScope,
    var::StateCell,
};
use lifetime::{Entry, Membership, OwnerEntries, Retirement};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
};

pub(crate) trait Value: Copy + Default + Eq + 'static {}
impl<V: Copy + Default + Eq + 'static> Value for V {}

struct Registry<V: Value> {
    next: Cell<u64>,
    providers: RefCell<HashMap<u64, Weak<ProviderEntry<V>>>>,
    readings: RefCell<HashMap<u64, Weak<ReadingEntry<V>>>>,
    groups: RefCell<HashMap<u64, Weak<roots::RootsEntry<V>>>>,
    owners: RefCell<HashMap<ElementId, OwnerEntries>>,
    revision: Cell<u64>,
    prepared: Cell<Option<(u64, u64, u64)>>,
    source: RefCell<Option<crate::data::Reading>>,
    redraw: Weak<Cell<bool>>,
}
impl<V: Value> Registry<V> {
    fn get(ctx: &mut BuildContext, owner: &impl Widget) -> gfx_ui::errors::Result<Weak<Self>> {
        // IDs are window-local. Reject foreign widgets before installing any registry/resource.
        ctx.validate_widget_owner(owner)?;
        let redraw = Rc::downgrade(&owner.get_base().get_redraw_signal());
        Ok(ctx.window_shared(|| Self {
            next: Cell::new(0),
            providers: RefCell::default(),
            readings: RefCell::default(),
            groups: RefCell::default(),
            owners: RefCell::default(),
            revision: Cell::new(0),
            prepared: Cell::new(None),
            source: RefCell::new(None),
            redraw,
        }))
    }
    fn lease(&self) -> u64 {
        let next = self
            .next
            .get()
            .checked_add(1)
            .expect("context lease space exhausted");
        self.next.set(next);
        next
    }
    fn changed(&self) {
        self.revision.set(self.revision.get().wrapping_add(1));
        if let Some(redraw) = self.redraw.upgrade() {
            redraw.set(true);
        }
    }
    fn key(&self, ctx: &BuildContext) -> (u64, u64, u64) {
        (
            ctx.tree.structure_generation(),
            self.revision.get(),
            self.source
                .borrow()
                .as_ref()
                .map_or(0, crate::data::Reading::presence_revision),
        )
    }
    fn refresh(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        let key = self.key(ctx);
        if self.prepared.get() == Some(key) {
            return Ok(());
        }
        let groups: Vec<_> = self
            .groups
            .borrow()
            .values()
            .filter_map(Weak::upgrade)
            .collect();
        for group in groups {
            group.prepare_roots(ctx)?;
        }
        let key = self.key(ctx);
        let mut providers: HashMap<ElementId, Rc<ProviderEntry<V>>> = HashMap::new();
        for entry in self
            .providers
            .borrow()
            .values()
            .filter_map(Weak::upgrade)
            .filter(|p| p.alive.get() && ctx.tree.has_node(p.owner))
        {
            let current = providers
                .entry(entry.owner)
                .or_insert_with(|| entry.clone());
            if entry.precedes(current) {
                *current = entry;
            }
        }
        let readings: Vec<_> = self
            .readings
            .borrow()
            .values()
            .filter_map(Weak::upgrade)
            .filter(|r| r.alive.get() && ctx.tree.has_node(r.owner))
            .collect();
        let mut changes = Vec::with_capacity(readings.len());
        let source = self.source.borrow().clone();
        for reading in readings {
            let candidates = match &reading.lookup {
                Lookup::Logical => Candidates::Nearest(
                    ctx.tree
                        .node(reading.owner)?
                        .ancestors()
                        .find_map(|node| providers.get(&node.id()).cloned()),
                ),
                Lookup::Source { ancestors_only } => Candidates::Nearest(
                    source
                        .as_ref()
                        .expect("physical reading owns a source projection")
                        .source_ancestors(ctx, reading.owner)?
                        .skip(usize::from(*ancestors_only))
                        .find_map(|id| providers.get(&id).cloned()),
                ),
                Lookup::SourceMatching(_) => Candidates::Matching(
                    source
                        .as_ref()
                        .expect("physical reading owns a source projection")
                        .source_ancestors(ctx, reading.owner)?
                        .filter_map(|id| providers.get(&id).cloned())
                        .collect(),
                ),
            };
            changes.push((reading, candidates));
        }
        // No registry borrow survives publication. Cache first: observers may retire a scope.
        self.prepared.set(Some(key));
        for (reading, candidates) in changes {
            if self.key(ctx) != key {
                break;
            }
            if reading.alive.get() {
                match candidates {
                    Candidates::Nearest(provider) => reading.bind(provider.as_deref()),
                    Candidates::Matching(providers) => reading.bind_matching(&providers),
                }
            }
        }
        Ok(())
    }
}
struct ProviderEntry<V: Value> {
    owner: ElementId,
    lease: u64,
    alive: Cell<bool>,
    value: StateCell<V>,
    order: ProviderOrder,
}

enum ProviderOrder {
    Alias,
    Roots(Rc<roots::ScopeOrder>),
    Inherited,
}

impl<V: Value> ProviderEntry<V> {
    fn precedes(&self, other: &Self) -> bool {
        match (&self.order, &other.order) {
            // Same-root aliases build inside-out. Authored scopes shadow a portal's
            // inherited direction even when the portal registered its fallback first.
            (ProviderOrder::Alias, ProviderOrder::Alias)
            | (ProviderOrder::Inherited, ProviderOrder::Inherited) => self.lease < other.lease,
            (ProviderOrder::Alias, _) | (_, ProviderOrder::Inherited) => true,
            (_, ProviderOrder::Alias) | (ProviderOrder::Inherited, _) => false,
            (ProviderOrder::Roots(a), ProviderOrder::Roots(b)) => a.descends_from(b.id),
        }
    }
}
enum Lookup<V: Value> {
    Logical,
    Source { ancestors_only: bool },
    SourceMatching(Box<SourceMatch<V>>),
}

struct SourceMatch<V: Value> {
    predicate: fn(V) -> bool,
    leases: RefCell<Vec<u64>>,
}

enum Candidates<V: Value> {
    Nearest(Option<Rc<ProviderEntry<V>>>),
    Matching(Vec<Rc<ProviderEntry<V>>>),
}

struct ReadingEntry<V: Value> {
    owner: ElementId,
    lookup: Lookup<V>,
    lease: u64,
    alive: Cell<bool>,
    provider: Cell<Option<u64>>,
    value: StateCell<V>,
    redraw: Weak<Cell<bool>>,
    bindings: Bindings,
}
impl<V: Value> ReadingEntry<V> {
    fn bind(self: &Rc<Self>, provider: Option<&ProviderEntry<V>>) {
        let lease = provider.map(|p| p.lease);
        if self.provider.replace(lease) == lease {
            return;
        }
        self.bindings.clear();
        if let Some(provider) = provider {
            let reading = Rc::downgrade(self);
            self.bindings.watch(&provider.value, move |value| {
                if let Some(reading) = reading.upgrade() {
                    reading.publish(value);
                }
            });
        } else {
            self.publish(V::default());
        }
    }
    fn bind_matching(self: &Rc<Self>, providers: &[Rc<ProviderEntry<V>>]) {
        let Lookup::SourceMatching(query) = &self.lookup else {
            unreachable!("matching candidates require a predicate");
        };
        let leases = providers.iter().map(|p| p.lease);
        if query.leases.borrow().iter().copied().eq(leases.clone()) {
            return;
        }
        query.leases.replace(leases.collect());
        self.bindings.clear();
        if providers.is_empty() {
            self.publish(V::default());
            return;
        }

        // Nonmatching declarations remain observed. A value can start matching without a
        // topology update, and an inner nonmatch does not hide an eligible outer declaration.
        let sources: Vec<_> = providers.iter().map(|p| p.value.clone()).collect();
        let inputs: Vec<_> = sources.iter().map(StateCell::dependency).collect();
        let predicate = query.predicate;
        let selected = self.bindings.cell(inputs, move || {
            sources
                .iter()
                .map(StateCell::get_val)
                .find(|value| predicate(*value))
                .unwrap_or_default()
        });
        let reading = Rc::downgrade(self);
        self.bindings.watch(selected.as_state(), move |value| {
            if let Some(reading) = reading.upgrade() {
                reading.publish(value);
            }
        });
    }

    fn publish(&self, value: V) {
        if self.alive.get() && self.value.get_val() != value {
            self.value.set(value);
            if let Some(redraw) = self.redraw.upgrade() {
                redraw.set(true);
            }
        }
    }
}
pub(crate) struct Provider<V: Value> {
    // Retire before Membership releases the strong entry.
    _retirement: Retirement<ProviderEntry<V>, V>,
    member: Membership<ProviderEntry<V>, V>,
}
impl<V: Value> Provider<V> {
    pub fn new(ctx: &mut BuildContext, owner: &impl Widget) -> gfx_ui::errors::Result<Self> {
        Self::with_value(ctx, owner, StateCell::default(), ProviderOrder::Alias)
    }

    /// Supplies a logically inherited value at the root of a relocated subtree.
    pub fn inherited(ctx: &mut BuildContext, owner: &impl Widget) -> gfx_ui::errors::Result<Self> {
        Self::with_value(ctx, owner, StateCell::default(), ProviderOrder::Inherited)
    }
    fn with_value(
        ctx: &mut BuildContext,
        owner: &impl Widget,
        value: StateCell<V>,
        order: ProviderOrder,
    ) -> gfx_ui::errors::Result<Self> {
        let registry = Registry::<V>::get(ctx, owner)?;
        Self::register(ctx, owner.id(), registry, value, order)
    }

    fn register(
        ctx: &mut BuildContext,
        owner: ElementId,
        registry: Weak<Registry<V>>,
        value: StateCell<V>,
        order: ProviderOrder,
    ) -> gfx_ui::errors::Result<Self> {
        let shared = registry
            .upgrade()
            .ok_or_else(|| anyhow::anyhow!("Context window has retired"))?;
        shared.ensure_cleanup(ctx, owner)?;
        let lease = shared.lease();
        let entry = Rc::new(ProviderEntry {
            owner,
            lease,
            alive: Cell::new(true),
            value,
            order,
        });
        shared
            .providers
            .borrow_mut()
            .insert(lease, Rc::downgrade(&entry));
        shared
            .owners
            .borrow_mut()
            .get_mut(&owner)
            .unwrap()
            .providers
            .push(lease);
        shared.changed();
        Ok(Self {
            _retirement: Retirement::new(&entry, &registry),
            member: Membership {
                entry,
                registry,
                window: ctx.tree.scope().clone(),
            },
        })
    }
    pub fn value(&self) -> StateCell<V> {
        self.member.entry.value.clone()
    }
    pub fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        self.member.validate(ctx)
    }
    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.member.prepare(ctx)
    }
}
pub(crate) struct Reading<V: Value> {
    _retirement: Retirement<ReadingEntry<V>, V>,
    member: Membership<ReadingEntry<V>, V>,
}
impl<V: Value> Reading<V> {
    pub fn new(ctx: &mut BuildContext, owner: &impl Widget) -> gfx_ui::errors::Result<Self> {
        Self::register(ctx, owner, Lookup::Logical)
    }
    pub fn new_source_ancestor(
        ctx: &mut BuildContext,
        owner: &impl Widget,
    ) -> gfx_ui::errors::Result<Self> {
        Self::register(
            ctx,
            owner,
            Lookup::Source {
                ancestors_only: true,
            },
        )
    }
    /// CSS inheritance uses source ancestry; React-style contexts use new().
    pub fn new_source(ctx: &mut BuildContext, owner: &impl Widget) -> gfx_ui::errors::Result<Self> {
        Self::register(
            ctx,
            owner,
            Lookup::Source {
                ancestors_only: false,
            },
        )
    }

    /// Caller prepares the scope after registering the complete set of element readings.
    pub(crate) fn new_source_at(
        ctx: &mut BuildContext,
        host: &impl Widget,
        id: ElementId,
    ) -> gfx_ui::errors::Result<Self> {
        ctx.validate_owner(id)?;
        Self::register_at(
            ctx,
            host,
            id,
            Lookup::Source {
                ancestors_only: false,
            },
        )
    }

    /// First matching authored declaration in the physical source chain. All candidates are
    /// observed, including shadowed declarations and values that do not currently match.
    pub fn new_source_matching(
        ctx: &mut BuildContext,
        owner: &impl Widget,
        predicate: fn(V) -> bool,
    ) -> gfx_ui::errors::Result<Self> {
        Self::register(
            ctx,
            owner,
            Lookup::SourceMatching(Box::new(SourceMatch {
                predicate,
                leases: RefCell::default(),
            })),
        )
    }

    fn register(
        ctx: &mut BuildContext,
        owner: &impl Widget,
        lookup: Lookup<V>,
    ) -> gfx_ui::errors::Result<Self> {
        let reading = Self::register_at(ctx, owner, owner.id(), lookup)?;
        reading.prepare(ctx)?;
        Ok(reading)
    }

    fn register_at(
        ctx: &mut BuildContext,
        host: &impl Widget,
        owner: ElementId,
        lookup: Lookup<V>,
    ) -> gfx_ui::errors::Result<Self> {
        let registry = Registry::<V>::get(ctx, host)?;
        let shared = registry.upgrade().expect("window owns context registry");
        shared.ensure_cleanup(ctx, owner)?;
        let lease = shared.lease();
        let redraw = Rc::downgrade(&host.get_base().get_redraw_signal());
        if !matches!(lookup, Lookup::Logical) && shared.source.borrow().is_none() {
            let projection = crate::data::Reading::new(ctx, redraw.clone());
            shared.source.replace(Some(projection));
        }
        let entry = Rc::new(ReadingEntry {
            owner,
            lookup,
            lease,
            alive: Cell::new(true),
            provider: Cell::new(None),
            value: StateCell::default(),
            redraw,
            bindings: Bindings::default(),
        });
        shared
            .readings
            .borrow_mut()
            .insert(lease, Rc::downgrade(&entry));
        shared
            .owners
            .borrow_mut()
            .get_mut(&owner)
            .unwrap()
            .readings
            .push(lease);
        shared.changed();
        Ok(Self {
            _retirement: Retirement::new(&entry, &registry),
            member: Membership {
                entry,
                registry,
                window: ctx.tree.scope().clone(),
            },
        })
    }
    pub fn value(&self) -> StateCell<V> {
        self.member.entry.value.clone()
    }
    pub fn read_source(&self, ctx: &BuildContext) -> anyhow::Result<StateCell<V>> {
        self.member.validate_read(ctx)?;
        Ok(self.value())
    }
    pub fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        self.member.validate(ctx)
    }
    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.member.prepare(ctx)
    }
}
#[cfg(test)]
mod tests;
