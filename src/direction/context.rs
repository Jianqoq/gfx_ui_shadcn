//! Context membership and owned subscriptions, independent of paint and component recipes.
use super::Direction;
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

struct Registry {
    next: Cell<u64>,
    providers: RefCell<HashMap<u64, Weak<ProviderEntry>>>,
    readings: RefCell<HashMap<u64, Weak<ReadingEntry>>>,
    revision: Cell<u64>,
    prepared: Cell<Option<(u64, u64)>>,
    redraw: Weak<Cell<bool>>,
}
impl Registry {
    fn get(ctx: &mut BuildContext, owner: &impl Widget) -> Weak<Self> {
        let redraw = Rc::downgrade(&owner.get_base().get_redraw_signal());
        ctx.window_shared(|| Self {
            next: Cell::new(0),
            providers: RefCell::default(),
            readings: RefCell::default(),
            revision: Cell::new(0),
            prepared: Cell::new(None),
            redraw,
        })
    }
    fn lease(&self) -> u64 {
        let next = self
            .next
            .get()
            .checked_add(1)
            .expect("direction lease space exhausted");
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
        let mut providers: HashMap<ElementId, Rc<ProviderEntry>> = HashMap::new();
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
struct ProviderEntry {
    owner: ElementId,
    lease: u64,
    alive: Cell<bool>,
    direction: StateCell<Direction>,
}
struct ReadingEntry {
    owner: ElementId,
    lease: u64,
    alive: Cell<bool>,
    provider: Cell<Option<u64>>,
    direction: StateCell<Direction>,
    redraw: Weak<Cell<bool>>,
    bindings: Bindings,
}
impl ReadingEntry {
    fn bind(self: &Rc<Self>, provider: Option<&ProviderEntry>) {
        let lease = provider.map(|p| p.lease);
        if self.provider.replace(lease) == lease {
            return;
        }
        self.bindings.clear();
        if let Some(provider) = provider {
            let reading = Rc::downgrade(self);
            self.bindings.watch(&provider.direction, move |value| {
                if let Some(reading) = reading.upgrade() {
                    reading.publish(value);
                }
            });
        } else {
            self.publish(Direction::Ltr);
        }
    }
    fn publish(&self, value: Direction) {
        if self.alive.get() && self.direction.get_val() != value {
            self.direction.set(value);
            // A context consumer may branch during preparation without binding a paint property.
            // Programmatic publications must schedule that preparation even without an input event.
            if let Some(redraw) = self.redraw.upgrade() {
                redraw.set(true);
            }
        }
    }
}
struct Membership<T> {
    entry: Rc<T>,
    registry: Weak<Registry>,
    window: LayoutTreeScope,
}
trait Entry {
    fn owner(&self) -> ElementId;
    fn alive(&self) -> &Cell<bool>;
    fn retire(&self, registry: &Registry);
}
impl Entry for ProviderEntry {
    fn owner(&self) -> ElementId {
        self.owner
    }
    fn alive(&self) -> &Cell<bool> {
        &self.alive
    }
    fn retire(&self, registry: &Registry) {
        registry.providers.borrow_mut().remove(&self.lease);
    }
}
impl Entry for ReadingEntry {
    fn owner(&self) -> ElementId {
        self.owner
    }
    fn alive(&self) -> &Cell<bool> {
        &self.alive
    }
    fn retire(&self, registry: &Registry) {
        self.bindings.clear();
        registry.readings.borrow_mut().remove(&self.lease);
    }
}
impl<T: Entry> Membership<T> {
    fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.window == *ctx.tree.scope(),
            "Direction context belongs to another window"
        );
        anyhow::ensure!(
            self.entry.alive().get() && ctx.tree.has_node(self.entry.owner()),
            "Direction context has retired"
        );
        Ok(())
    }
    fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.validate(ctx)?;
        self.registry
            .upgrade()
            .ok_or_else(|| anyhow::anyhow!("Direction window has retired"))?
            .refresh(ctx)
    }
}
struct Retirement<T: Entry> {
    entry: Weak<T>,
    registry: Weak<Registry>,
}
impl<T: Entry> Drop for Retirement<T> {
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
pub(super) struct Provider {
    _retirement: Retirement<ProviderEntry>,
    member: Membership<ProviderEntry>,
}
impl Provider {
    pub fn new(ctx: &mut BuildContext, owner: &impl Widget) -> gfx_ui::errors::Result<Self> {
        let registry = Registry::get(ctx, owner);
        let shared = registry.upgrade().expect("window owns direction registry");
        let lease = shared.lease();
        let entry = Rc::new(ProviderEntry {
            owner: owner.id(),
            lease,
            alive: Cell::new(true),
            direction: StateCell::default(),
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
    pub fn value(&self) -> StateCell<Direction> {
        self.member.entry.direction.clone()
    }
    pub fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        self.member.validate(ctx)
    }
    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.member.prepare(ctx)
    }
}
pub(super) struct Reading {
    _retirement: Retirement<ReadingEntry>,
    member: Membership<ReadingEntry>,
}
impl Reading {
    pub fn new(ctx: &mut BuildContext, owner: &impl Widget) -> gfx_ui::errors::Result<Self> {
        let registry = Registry::get(ctx, owner);
        let shared = registry.upgrade().expect("window owns direction registry");
        let lease = shared.lease();
        let entry = Rc::new(ReadingEntry {
            owner: owner.id(),
            lease,
            alive: Cell::new(true),
            provider: Cell::new(None),
            direction: StateCell::default(),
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
    pub fn value(&self) -> StateCell<Direction> {
        self.member.entry.direction.clone()
    }
    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.member.prepare(ctx)
    }
}
