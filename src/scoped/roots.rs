//! A fragment-like provider shares one source across disjoint native composition roots.
use super::*;

pub(super) struct ScopeOrder {
    pub id: u64,
    parent: Option<Rc<Self>>,
}
impl ScopeOrder {
    pub fn descends_from(&self, ancestor: u64) -> bool {
        let mut parent = self.parent.as_deref();
        while let Some(order) = parent {
            if order.id == ancestor {
                return true;
            }
            parent = order.parent.as_deref();
        }
        false
    }
    fn related(&self, other: &Self) -> bool {
        self.id == other.id || self.descends_from(other.id) || other.descends_from(self.id)
    }
}
pub(super) struct RootsEntry<V: Value> {
    owner: ElementId,
    alive: Cell<bool>,
    order: Rc<ScopeOrder>,
    value: StateCell<V>,
    bindings: Bindings,
    roots: RefCell<Vec<Provider<V>>>,
    prepared: Cell<Option<u64>>,
}
fn contains(ctx: &BuildContext, ancestor: ElementId, node: ElementId) -> anyhow::Result<bool> {
    Ok(ctx
        .tree
        .node(node)?
        .ancestors()
        .any(|node| node.id() == ancestor))
}
impl<V: Value> RootsEntry<V> {
    pub fn prepare_roots(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        let generation = ctx.tree.structure_generation();
        if !self.alive.get() || self.prepared.get() == Some(generation) {
            return Ok(());
        }
        let mut roots = self.roots.borrow_mut();
        roots.retain(|root| {
            root.member.entry.alive.get() && ctx.tree.has_node(root.member.entry.owner)
        });
        for (i, a) in roots.iter().enumerate() {
            for b in &roots[i + 1..] {
                anyhow::ensure!(
                    !contains(ctx, a.member.entry.owner, b.member.entry.owner)?
                        && !contains(ctx, b.member.entry.owner, a.member.entry.owner)?,
                    "Context roots must remain disjoint"
                );
            }
        }
        self.prepared.set(Some(generation));
        Ok(())
    }
}
impl<V: Value> Entry<V> for RootsEntry<V> {
    fn owner(&self) -> ElementId {
        self.owner
    }
    fn alive(&self) -> &Cell<bool> {
        &self.alive
    }
    fn retire(&self, registry: &Registry<V>) {
        registry.groups.borrow_mut().remove(&self.order.id);
        if let Some(owner) = registry.owners.borrow_mut().get_mut(&self.owner) {
            owner.groups.retain(|&lease| lease != self.order.id);
        }
        self.bindings.clear();
        let roots = std::mem::take(&mut *self.roots.borrow_mut());
        drop(roots);
    }
}
pub(crate) struct ProviderRoots<V: Value> {
    _retirement: Retirement<RootsEntry<V>, V>,
    member: Membership<RootsEntry<V>, V>,
}
impl<V: Value> ProviderRoots<V> {
    pub fn new(ctx: &mut BuildContext, owner: &impl Widget) -> gfx_ui::errors::Result<Self> {
        Self::create(ctx, owner, None)
    }
    fn create(
        ctx: &mut BuildContext,
        owner: &impl Widget,
        parent: Option<Rc<ScopeOrder>>,
    ) -> gfx_ui::errors::Result<Self> {
        let registry = Registry::<V>::get(ctx, owner)?;
        let shared = registry.upgrade().expect("window owns context registry");
        shared.ensure_cleanup(ctx, owner.id())?;
        let id = shared.lease();
        let entry = Rc::new(RootsEntry {
            owner: owner.id(),
            alive: Cell::new(true),
            order: Rc::new(ScopeOrder { id, parent }),
            value: StateCell::default(),
            bindings: Bindings::default(),
            roots: RefCell::default(),
            prepared: Cell::new(None),
        });
        shared.groups.borrow_mut().insert(id, Rc::downgrade(&entry));
        shared
            .owners
            .borrow_mut()
            .get_mut(&owner.id())
            .unwrap()
            .groups
            .push(id);
        // An empty context changes no readings and schedules no frame.
        Ok(Self {
            _retirement: Retirement::new(&entry, &registry),
            member: Membership {
                entry,
                registry,
                window: ctx.tree.scope().clone(),
            },
        })
    }
    pub fn nested(
        &self,
        ctx: &mut BuildContext,
        owner: &impl Widget,
    ) -> gfx_ui::errors::Result<Self> {
        self.member.validate(ctx)?;
        Self::create(ctx, owner, Some(self.member.entry.order.clone()))
    }
    pub fn configure(
        &self,
        ctx: &BuildContext,
        source: Option<&StateCell<V>>,
    ) -> gfx_ui::errors::Result<()> {
        self.member.validate(ctx)?;
        let entry = &self.member.entry;
        entry.bindings.clear();
        let output = entry.value.clone();
        if let Some(source) = source {
            entry
                .bindings
                .watch(source, move |value| output.set_if_changed(value));
        } else {
            output.set_if_changed(V::default());
        }
        self.prepare(ctx)
    }
    pub fn add_root(
        &self,
        ctx: &mut BuildContext,
        root: &impl Widget,
    ) -> gfx_ui::errors::Result<()> {
        ctx.validate_widget_owner(root)?;
        self.add_root_id(ctx, root.id())
    }

    pub(crate) fn add_root_id(
        &self,
        ctx: &mut BuildContext,
        root: ElementId,
    ) -> gfx_ui::errors::Result<()> {
        self.member.validate(ctx)?;
        ctx.validate_owner(root)?;
        let entry = &self.member.entry;
        entry.prepare_roots(ctx)?;
        {
            let roots = entry.roots.borrow();
            if roots.iter().any(|p| p.member.entry.owner == root) {
                drop(roots);
                return self.prepare(ctx);
            }
            for member in roots.iter() {
                if contains(ctx, member.member.entry.owner, root)?
                    || contains(ctx, root, member.member.entry.owner)?
                {
                    return Err(anyhow::anyhow!("Context roots must be disjoint").into());
                }
            }
        }
        let registry = self
            .member
            .registry
            .upgrade()
            .ok_or_else(|| anyhow::anyhow!("Context window has retired"))?;
        for provider in registry
            .providers
            .borrow()
            .values()
            .filter_map(Weak::upgrade)
            .filter(|p| p.alive.get() && p.owner == root)
        {
            if let ProviderOrder::Roots(order) = &provider.order
                && !entry.order.related(order)
            {
                return Err(anyhow::anyhow!(
                    "Shared roots require explicitly nested context scopes"
                )
                .into());
            }
        }
        let provider = Provider::register(
            ctx,
            root,
            self.member.registry.clone(),
            entry.value.clone(),
            ProviderOrder::Roots(entry.order.clone()),
        )?;
        entry.roots.borrow_mut().push(provider);
        entry.prepared.set(None);
        self.prepare(ctx)
    }
    pub fn remove_root(
        &self,
        ctx: &BuildContext,
        root: &impl Widget,
    ) -> gfx_ui::errors::Result<()> {
        ctx.validate_widget_owner(root)?;
        self.remove_root_id(ctx, root.id())
    }

    pub(crate) fn remove_root_id(
        &self,
        ctx: &BuildContext,
        root: ElementId,
    ) -> gfx_ui::errors::Result<()> {
        self.member.validate(ctx)?;
        ctx.validate_owner(root)?;
        let entry = &self.member.entry;
        let removed = {
            let mut roots = entry.roots.borrow_mut();
            roots
                .iter()
                .position(|p| p.member.entry.owner == root)
                .map(|i| roots.remove(i))
        };
        drop(removed);
        entry.prepared.set(None);
        self.prepare(ctx)
    }
    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.member.prepare(ctx)
    }
}
