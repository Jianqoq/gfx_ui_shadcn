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
            let skip = usize::from(reading.ancestors_only);
            let provider = if reading.physical {
                source
                    .as_ref()
                    .expect("physical reading owns a source projection")
                    .source_ancestors(ctx, reading.owner)?
                    .skip(skip)
                    .find_map(|id| providers.get(&id).cloned())
            } else {
                ctx.tree
                    .node(reading.owner)?
                    .ancestors()
                    .skip(skip)
                    .find_map(|node| providers.get(&node.id()).cloned())
            };
            changes.push((reading, provider));
        }
        // No registry borrow survives publication. Cache first: observers may retire a scope.
        self.prepared.set(Some(key));
        for (reading, provider) in changes {
            if self.key(ctx) != key {
                break;
            }
            if reading.alive.get() {
                reading.bind(provider.as_deref());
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
    order: Option<Rc<roots::ScopeOrder>>,
}
impl<V: Value> ProviderEntry<V> {
    fn precedes(&self, other: &Self) -> bool {
        match (&self.order, &other.order) {
            // Inner root aliases build first and are inside an external forest scope.
            (None, None) => self.lease < other.lease,
            (None, Some(_)) => true,
            (Some(_), None) => false,
            (Some(a), Some(b)) => a.descends_from(b.id),
        }
    }
}
struct ReadingEntry<V: Value> {
    owner: ElementId,
    ancestors_only: bool,
    physical: bool,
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
        Self::with_value(ctx, owner, StateCell::default(), None)
    }
    fn with_value(
        ctx: &mut BuildContext,
        owner: &impl Widget,
        value: StateCell<V>,
        order: Option<Rc<roots::ScopeOrder>>,
    ) -> gfx_ui::errors::Result<Self> {
        let registry = Registry::<V>::get(ctx, owner)?;
        let shared = registry.upgrade().expect("window owns context registry");
        shared.ensure_cleanup(ctx, owner.id())?;
        let lease = shared.lease();
        let entry = Rc::new(ProviderEntry {
            owner: owner.id(),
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
            .get_mut(&owner.id())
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
        Self::register(ctx, owner, false, false)
    }
    pub fn new_source_ancestor(
        ctx: &mut BuildContext,
        owner: &impl Widget,
    ) -> gfx_ui::errors::Result<Self> {
        Self::register(ctx, owner, true, true)
    }
    /// CSS inheritance uses source ancestry; React-style contexts use new().
    pub fn new_source(ctx: &mut BuildContext, owner: &impl Widget) -> gfx_ui::errors::Result<Self> {
        Self::register(ctx, owner, false, true)
    }
    fn register(
        ctx: &mut BuildContext,
        owner: &impl Widget,
        ancestors_only: bool,
        physical: bool,
    ) -> gfx_ui::errors::Result<Self> {
        let registry = Registry::<V>::get(ctx, owner)?;
        let shared = registry.upgrade().expect("window owns context registry");
        shared.ensure_cleanup(ctx, owner.id())?;
        let lease = shared.lease();
        if physical && shared.source.borrow().is_none() {
            let projection = crate::data::Reading::new(
                ctx,
                Rc::downgrade(&owner.get_base().get_redraw_signal()),
            );
            shared.source.replace(Some(projection));
        }
        let entry = Rc::new(ReadingEntry {
            owner: owner.id(),
            ancestors_only,
            physical,
            lease,
            alive: Cell::new(true),
            provider: Cell::new(None),
            value: StateCell::default(),
            redraw: Rc::downgrade(&owner.get_base().get_redraw_signal()),
            bindings: Bindings::default(),
        });
        shared
            .readings
            .borrow_mut()
            .insert(lease, Rc::downgrade(&entry));
        shared
            .owners
            .borrow_mut()
            .get_mut(&owner.id())
            .unwrap()
            .readings
            .push(lease);
        shared.changed();
        let reading = Self {
            _retirement: Retirement::new(&entry, &registry),
            member: Membership {
                entry,
                registry,
                window: ctx.tree.scope().clone(),
            },
        };
        reading.prepare(ctx)?;
        Ok(reading)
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
#[cfg(test)]
mod tests;
