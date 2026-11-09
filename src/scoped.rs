//! Window-local nonvisual provider membership and owned subscriptions over native logical ancestry.
use crate::bindings::Bindings;
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    layout::LayoutTreeScope,
    var::StateCell,
};
pub(crate) trait Value: Copy + Default + Eq + 'static {}
impl<V: Copy + Default + Eq + 'static> Value for V {}

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
};

struct Registry<V: Value> {
    next: Cell<u64>,
    providers: RefCell<HashMap<u64, Weak<ProviderEntry<V>>>>,
    readings: RefCell<HashMap<u64, Weak<ReadingEntry<V>>>>,
    revision: Cell<u64>,
    prepared: Cell<Option<(u64, u64)>>,
    redraw: Weak<Cell<bool>>,
}
impl<V: Value> Registry<V> {
    fn get(ctx: &mut BuildContext, owner: &impl Widget) -> gfx_ui::errors::Result<Weak<Self>> {
        // Numeric node IDs are window-local. Reject a foreign widget before it can seed
        // this window's registry, redraw source or teardown registrations.
        ctx.validate_widget_owner(owner)?;
        let redraw = Rc::downgrade(&owner.get_base().get_redraw_signal());
        Ok(ctx.window_shared(|| Self {
            next: Cell::new(0),
            providers: RefCell::default(),
            readings: RefCell::default(),
            revision: Cell::new(0),
            prepared: Cell::new(None),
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
    fn refresh(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        let key = (ctx.tree.structure_generation(), self.revision.get());
        if self.prepared.get() == Some(key) {
            return Ok(());
        }
        let mut providers: HashMap<ElementId, Rc<ProviderEntry<V>>> = HashMap::new();
        for entry in self
            .providers
            .borrow()
            .values()
            .filter_map(Weak::upgrade)
            .filter(|p| p.alive.get() && ctx.tree.has_node(p.owner))
        {
            // Aliases add no DOM/layout node. Inner providers build first, so their earlier lease
            // is the nearest scope when multiple provider aliases share one physical root.
            let current = providers
                .entry(entry.owner)
                .or_insert_with(|| entry.clone());
            if entry.lease < current.lease {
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
        let mut changes = Vec::new();
        for reading in readings {
            let provider = ctx
                .tree
                .node(reading.owner)?
                .ancestors()
                .skip(usize::from(reading.ancestors_only))
                .find_map(|node| providers.get(&node.id()).cloned());
            changes.push((reading, provider));
        }
        // Publications may run application observers. Release all registry borrows first and
        // cache before publishing so reentrant changes cannot be overwritten by an older pass.
        self.prepared.set(Some(key));
        for (reading, provider) in changes {
            // An observer may retire another hook/provider from this cached work list. Finish
            // that topology on the next invalidated pass instead of resurrecting a subscription.
            if self.revision.get() != key.1 {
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
}
struct ReadingEntry<V: Value> {
    owner: ElementId,
    ancestors_only: bool,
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
            // A context consumer may branch during preparation without binding a paint property.
            // Programmatic publications must schedule that preparation even without an input event.
            if let Some(redraw) = self.redraw.upgrade() {
                redraw.set(true);
            }
        }
    }
}
struct Membership<T: Entry<V>, V: Value> {
    entry: Rc<T>,
    registry: Weak<Registry<V>>,
    window: LayoutTreeScope,
}
trait Entry<V: Value> {
    fn owner(&self) -> ElementId;
    fn alive(&self) -> &Cell<bool>;
    fn retire(&self, registry: &Registry<V>);
}
impl<V: Value> Entry<V> for ProviderEntry<V> {
    fn owner(&self) -> ElementId {
        self.owner
    }
    fn alive(&self) -> &Cell<bool> {
        &self.alive
    }
    fn retire(&self, registry: &Registry<V>) {
        registry.providers.borrow_mut().remove(&self.lease);
    }
}
impl<V: Value> Entry<V> for ReadingEntry<V> {
    fn owner(&self) -> ElementId {
        self.owner
    }
    fn alive(&self) -> &Cell<bool> {
        &self.alive
    }
    fn retire(&self, registry: &Registry<V>) {
        self.bindings.clear();
        registry.readings.borrow_mut().remove(&self.lease);
    }
}
impl<T: Entry<V>, V: Value> Membership<T, V> {
    fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.window == *ctx.tree.scope(),
            "Context belongs to another window"
        );
        anyhow::ensure!(
            self.entry.alive().get() && ctx.tree.has_node(self.entry.owner()),
            "Context has retired"
        );
        Ok(())
    }
    fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.validate(ctx)?;
        self.registry
            .upgrade()
            .ok_or_else(|| anyhow::anyhow!("Context window has retired"))?
            .refresh(ctx)
    }
}
struct Retirement<T: Entry<V>, V: Value> {
    entry: Weak<T>,
    registry: Weak<Registry<V>>,
}
impl<T: Entry<V>, V: Value> Drop for Retirement<T, V> {
    fn drop(&mut self) {
        if let Some(entry) = self.entry.upgrade()
            && entry.alive().replace(false)
            && let Some(registry) = self.registry.upgrade()
        {
            entry.retire(&registry);
            registry.changed();
        }
    }
}
// Retire while Membership still owns the entry; reversing these fields loses the weak lease.
pub(crate) struct Provider<V: Value> {
    _retirement: Retirement<ProviderEntry<V>, V>,
    member: Membership<ProviderEntry<V>, V>,
}
impl<V: Value> Provider<V> {
    pub fn new(ctx: &mut BuildContext, owner: &impl Widget) -> gfx_ui::errors::Result<Self> {
        let registry = Registry::<V>::get(ctx, owner)?;
        let shared = registry.upgrade().expect("window owns context registry");
        let lease = shared.lease();
        let entry = Rc::new(ProviderEntry {
            owner: owner.id(),
            lease,
            alive: Cell::new(true),
            value: StateCell::default(),
        });
        shared
            .providers
            .borrow_mut()
            .insert(lease, Rc::downgrade(&entry));
        shared.changed();
        let retirement = Retirement {
            entry: Rc::downgrade(&entry),
            registry: registry.clone(),
        };
        let cleanup = Retirement {
            entry: Rc::downgrade(&entry),
            registry: registry.clone(),
        };
        let cleanup_registry = registry.clone();
        ctx.on_unmount(owner.id(), move |ctx| {
            drop(cleanup);
            if let Some(registry) = cleanup_registry.upgrade() {
                registry.refresh(ctx)?;
            }
            Ok(())
        })?;
        Ok(Self {
            _retirement: retirement,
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
        Self::register(ctx, owner, false)
    }

    pub fn new_ancestor(
        ctx: &mut BuildContext,
        owner: &impl Widget,
    ) -> gfx_ui::errors::Result<Self> {
        Self::register(ctx, owner, true)
    }

    fn register(
        ctx: &mut BuildContext,
        owner: &impl Widget,
        ancestors_only: bool,
    ) -> gfx_ui::errors::Result<Self> {
        let registry = Registry::<V>::get(ctx, owner)?;
        let shared = registry.upgrade().expect("window owns context registry");
        let lease = shared.lease();
        let entry = Rc::new(ReadingEntry {
            owner: owner.id(),
            ancestors_only,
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
        shared.changed();
        let cleanup = Retirement {
            entry: Rc::downgrade(&entry),
            registry: registry.clone(),
        };
        ctx.on_unmount(owner.id(), move |_| {
            drop(cleanup);
            Ok(())
        })?;
        let retirement = Retirement {
            entry: Rc::downgrade(&entry),
            registry: registry.clone(),
        };
        let reading = Self {
            _retirement: retirement,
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
