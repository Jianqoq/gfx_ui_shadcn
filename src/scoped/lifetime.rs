//! One native cleanup lease per value type and owner, regardless of handle churn.
use super::*;

#[derive(Default)]
pub(super) struct OwnerEntries {
    pub providers: Vec<u64>,
    pub readings: Vec<u64>,
    pub groups: Vec<u64>,
}
struct OwnerRetirement<V: Value> {
    registry: Rc<Registry<V>>,
    owner: ElementId,
}
impl<V: Value> Drop for OwnerRetirement<V> {
    fn drop(&mut self) {
        self.registry.retire_owner(self.owner);
    }
}
impl<V: Value> Registry<V> {
    pub(super) fn ensure_cleanup(
        self: &Rc<Self>,
        ctx: &mut BuildContext,
        owner: ElementId,
    ) -> anyhow::Result<()> {
        if self.owners.borrow().contains_key(&owner) {
            return Ok(());
        }
        // Strong ownership is intentional: native context teardown can drop window_shared before
        // these callbacks. Registry entries are weak, so this creates no ownership cycle.
        let cleanup = OwnerRetirement {
            registry: self.clone(),
            owner,
        };
        ctx.on_unmount(owner, move |ctx| {
            if cleanup.registry.retire_owner(cleanup.owner) {
                cleanup.registry.refresh(ctx).map_err(Into::into)
            } else {
                Ok(())
            }
        })?;
        self.owners
            .borrow_mut()
            .insert(owner, OwnerEntries::default());
        Ok(())
    }
    fn retire_owner(&self, owner: ElementId) -> bool {
        let Some(entries) = self.owners.borrow_mut().remove(&owner) else {
            return false;
        };
        // Retiring a consumer cannot change another reading's provider. Defer that ancestry
        // work to the next preparation instead of walking the registry for each removed row.
        let affects_context = !entries.providers.is_empty() || !entries.groups.is_empty();
        let has_members = affects_context || !entries.readings.is_empty();
        // Retire readings before dropping groups/providers so dying consumers never receive a
        // transient default. No registry borrow may survive user-visible resource retirement.
        for lease in entries.readings {
            let entry = self
                .readings
                .borrow_mut()
                .remove(&lease)
                .and_then(|e| e.upgrade());
            if let Some(entry) = entry {
                entry.alive.set(false);
                entry.bindings.clear();
            }
        }
        for lease in entries.providers {
            if let Some(entry) = self
                .providers
                .borrow_mut()
                .remove(&lease)
                .and_then(|e| e.upgrade())
            {
                entry.alive.set(false);
            }
        }
        for lease in entries.groups {
            let entry = self
                .groups
                .borrow_mut()
                .remove(&lease)
                .and_then(|e| e.upgrade());
            if let Some(entry) = entry {
                entry.alive().set(false);
                entry.retire(self);
            }
        }
        if has_members {
            self.changed();
        }
        affects_context
    }
}
pub(super) trait Entry<V: Value> {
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
        if let Some(owner) = registry.owners.borrow_mut().get_mut(&self.owner) {
            owner.providers.retain(|&lease| lease != self.lease);
        }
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
        if let Some(owner) = registry.owners.borrow_mut().get_mut(&self.owner) {
            owner.readings.retain(|&lease| lease != self.lease);
        }
    }
}
pub(super) struct Membership<T: Entry<V>, V: Value> {
    pub entry: Rc<T>,
    pub registry: Weak<Registry<V>>,
    pub window: LayoutTreeScope,
}
impl<T: Entry<V>, V: Value> Membership<T, V> {
    pub fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        self.validate_read(ctx)?;
        ctx.validate_owner(self.entry.owner())
    }

    pub(super) fn validate_read(&self, ctx: &BuildContext) -> anyhow::Result<()> {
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
    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.validate(ctx)?;
        self.registry
            .upgrade()
            .ok_or_else(|| anyhow::anyhow!("Context window has retired"))?
            .refresh(ctx)
    }
}
pub(super) struct Retirement<T: Entry<V>, V: Value> {
    entry: Weak<T>,
    registry: Weak<Registry<V>>,
}
impl<T: Entry<V>, V: Value> Retirement<T, V> {
    pub fn new(entry: &Rc<T>, registry: &Weak<Registry<V>>) -> Self {
        Self {
            entry: Rc::downgrade(entry),
            registry: registry.clone(),
        }
    }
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
