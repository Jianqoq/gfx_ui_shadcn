//! Native data-* attributes for structural selectors, independent of paint visibility and semantics.
mod native_disabled;
mod presence;
pub(crate) mod source;
use crate::bindings::Bindings;
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::Rect,
    ids::ElementId,
    layout::{LayoutTreeScope, StyleExt},
    macros::component,
    semantics::SemanticRole,
    var::{State, StateCell},
};
pub(crate) use native_disabled::{FieldOpacity, NativeDisabledControl};
pub(crate) use presence::Presence;
pub use source::SourceElement;
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, HashMap},
    rc::{Rc, Weak},
};
/// Unprefixed data-* keys. A missing declaration, an explicit removal and an empty string
/// have distinct effects when aliases provide the same key.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Attributes(BTreeMap<String, Option<String>>);
impl Attributes {
    pub fn with(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.0.insert(key.into(), Some(value.into()));
        self
    }
    /// Suppress this key on the actual root, including values from lower-priority aliases.
    pub fn without(mut self, key: impl Into<String>) -> Self {
        self.0.insert(key.into(), None);
        self
    }
    pub(crate) fn overlay(&mut self, attributes: &Self) {
        self.0.extend(attributes.0.clone());
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.0.get(key).and_then(Option::as_deref)
    }
}
struct Index {
    scope: LayoutTreeScope,
    next: Cell<u64>,
    revision: Cell<u64>,
    presence_revision: Cell<u64>,
    slot_revision: Cell<u64>,
    element_revision: Cell<u64>,
    aria_revision: Cell<u64>,
    disabled_fields: native_disabled::DisabledFields,
    entries: RefCell<HashMap<ElementId, BTreeMap<u64, Weak<Entry>>>>,
    redraw: Weak<Cell<bool>>,
}
impl Index {
    fn new(scope: LayoutTreeScope, redraw: Weak<Cell<bool>>) -> Self {
        Self {
            scope,
            next: Cell::new(0),
            revision: Cell::new(0),
            presence_revision: Cell::new(0),
            slot_revision: Cell::new(0),
            element_revision: Cell::new(0),
            aria_revision: Cell::new(0),
            disabled_fields: native_disabled::DisabledFields::default(),
            entries: RefCell::default(),
            redraw,
        }
    }
    fn mounted(&self, ctx: &BuildContext, id: ElementId) -> bool {
        if self.scope != *ctx.tree.scope() {
            return false;
        }
        let Ok(node) = ctx.tree.node(id) else {
            return false;
        };
        let entries = self.entries.borrow();
        for owner in node.ancestors() {
            if entries.get(&owner.id()).is_some_and(|providers| {
                providers
                    .values()
                    .filter_map(Weak::upgrade)
                    .any(|entry| entry.alive.get() && entry.present.get() == Some(false))
            }) {
                return false;
            }
        }
        true
    }
    fn is_assembly_host(&self, id: ElementId) -> bool {
        let entries = self.entries.borrow();
        let Some(providers) = entries.get(&id) else {
            return false;
        };
        let mut host = false;
        for entry in providers
            .values()
            .filter_map(Weak::upgrade)
            .filter(|entry| entry.alive.get())
        {
            if !entry.children_host.get() {
                return false;
            }
            host = true;
        }
        host
    }

    fn boundary(&self, id: ElementId) -> source::Boundary {
        let entries = self.entries.borrow();
        entries
            .get(&id)
            .into_iter()
            .flat_map(|owners| owners.values())
            .filter_map(Weak::upgrade)
            .filter(|entry| entry.alive.get())
            .map(|entry| entry.boundary.get())
            .find(|boundary| *boundary != source::Boundary::None)
            .unwrap_or_default()
    }

    fn presence_changed(&self) {
        self.presence_revision
            .set(self.presence_revision.get().wrapping_add(1));
        self.changed();
    }
    fn element_changed(&self) {
        self.element_revision
            .set(self.element_revision.get().wrapping_add(1));
    }
    fn aria_changed(&self) {
        self.aria_revision
            .set(self.aria_revision.get().wrapping_add(1));
        if let Some(redraw) = self.redraw.upgrade() {
            redraw.set(true);
        }
    }
    fn slot_changed(&self) {
        self.slot_revision
            .set(self.slot_revision.get().wrapping_add(1));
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
    present: Cell<Option<bool>>,
    children_host: Cell<bool>,
    boundary: Cell<source::Boundary>,
    named_group: Cell<Option<source::NamedGroup>>,
    source_tag: Cell<Option<source::SourceTag>>,
    source_role: Cell<Option<SemanticRole>>,
    source_expanded: Cell<Option<bool>>,
    expanded_bindings: RefCell<Option<Bindings>>,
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
            let slot_changed = self.values.borrow().0.get("slot") != values.0.get("slot");
            self.values.replace(values);
            if let Some(index) = self.index.upgrade() {
                if slot_changed {
                    index.slot_changed();
                }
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
        if !self.alive.get() {
            return;
        }
        let index = self.index.upgrade();
        let was_host = index
            .as_ref()
            .is_some_and(|index| index.is_assembly_host(self.id));
        self.alive.set(false);
        self.generation.set(self.generation.get().wrapping_add(1));
        self.bindings.clear();
        if let Some(bindings) = self.expanded_bindings.take() {
            bindings.clear();
        }
        self.source.borrow_mut().take();
        let had_slot = self.values.take().0.contains_key("slot");
        if let Some(index) = index {
            if self.source_role.get().is_some() || self.source_expanded.get().is_some() {
                index.aria_changed();
            }
            if self.source_tag.get().is_some() {
                index.element_changed();
            }
            if self.named_group.get() == Some(source::NamedGroup::Field) {
                index.disabled_fields.invalidate();
            }
            if had_slot {
                index.slot_changed();
            }
            let mut entries = index.entries.borrow_mut();
            if let Some(owners) = entries.get_mut(&self.id) {
                owners.remove(&self.token);
                if owners.is_empty() {
                    entries.remove(&self.id);
                }
            }
            drop(entries);
            if self.present.get().is_some()
                || self.boundary.get() != source::Boundary::None
                || was_host != index.is_assembly_host(self.id)
            {
                index.presence_changed();
            } else {
                index.changed();
            }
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
    pub(crate) fn slot(
        ctx: &mut BuildContext,
        root: &impl Widget,
        slot: &str,
    ) -> anyhow::Result<Self> {
        let provider = Self::new(ctx, root)?;
        provider.bind_slot(ctx, slot)?;
        Ok(provider)
    }

    pub(crate) fn bind_slot(&self, ctx: &BuildContext, slot: &str) -> anyhow::Result<()> {
        self.bind(ctx, &State::new(Attributes::default().with("slot", slot)))
    }

    pub fn new(ctx: &mut BuildContext, root: &impl Widget) -> anyhow::Result<Self> {
        ctx.validate_widget_owner(root)?;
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
            present: Cell::new(None),
            children_host: Cell::new(false),
            boundary: Cell::new(source::Boundary::None),
            named_group: Cell::new(None),
            source_tag: Cell::new(None),
            source_role: Cell::new(None),
            source_expanded: Cell::new(None),
            expanded_bindings: RefCell::default(),
            source: RefCell::default(),
            index: reading.0,
            bindings: Bindings::default(),
        });
        let lease = Lease(entry.clone());
        ctx.on_unmount(root.id(), move |_| {
            drop(lease);
            Ok(())
        })?;
        let was_host = index.is_assembly_host(root.id());
        index
            .entries
            .borrow_mut()
            .entry(root.id())
            .or_default()
            .insert(token, Rc::downgrade(&entry));
        if was_host {
            index.presence_changed();
        } else {
            index.changed();
        }
        Ok(Self(entry))
    }
    /// Native assembly hosts have no Source element. Authored/component providers on the
    /// same root keep it opaque, including DataAttributes with an empty attribute map.
    pub(crate) fn children_host(
        ctx: &mut BuildContext,
        root: &impl Widget,
    ) -> anyhow::Result<Self> {
        let provider = Self::new(ctx, root)?;
        provider.0.children_host.set(true);
        if let Some(index) = provider.0.index.upgrade()
            && index.is_assembly_host(root.id())
        {
            index.presence_changed();
        }
        Ok(provider)
    }
    pub(crate) fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        let entry = &self.0;
        anyhow::ensure!(
            &entry.scope == ctx.tree.scope(),
            "Native data provider belongs to another window"
        );
        anyhow::ensure!(entry.alive.get(), "Native data provider has retired");
        ctx.validate_owner(entry.id)
    }
    pub fn bind(&self, ctx: &BuildContext, source: &State<Attributes>) -> anyhow::Result<()> {
        self.validate(ctx)?;
        self.0.bind_source(source);
        Ok(())
    }
}
#[derive(Clone)]
pub(crate) struct Reading(Weak<Index>);
impl Reading {
    pub fn new(ctx: &mut BuildContext, redraw: Weak<Cell<bool>>) -> Self {
        let scope = ctx.tree.scope().clone();
        Self(ctx.window_shared(|| Index::new(scope, redraw)))
    }
    pub(crate) fn source_parent(
        &self,
        ctx: &BuildContext,
        id: ElementId,
    ) -> gfx_ui::errors::Result<Option<ElementId>> {
        let Some(index) = self
            .0
            .upgrade()
            .filter(|index| index.scope == *ctx.tree.scope())
        else {
            return Ok(None);
        };
        Ok(self
            .source_ancestors(ctx, id)?
            .skip(1)
            .find(|&ancestor| !index.is_assembly_host(ancestor)))
    }

    /// Source first/last element children. Native-only carriers may contain other
    /// elements, or may be leaves that render literal text without a source element.
    pub(crate) fn source_child_edges(
        &self,
        ctx: &BuildContext,
        parent: ElementId,
    ) -> gfx_ui::errors::Result<Option<(ElementId, ElementId)>> {
        let mut edges = None;
        self.visit_source_children(ctx, parent, |id| {
            let first = edges.map_or(id, |(first, _)| first);
            edges = Some((first, id));
        })?;
        Ok(edges)
    }

    /// Visit the source's immediate element children in authored order, including
    /// children carried by native-only assembly nodes. Never cross a Portal.
    pub(crate) fn visit_source_children(
        &self,
        ctx: &BuildContext,
        parent: ElementId,
        mut visit: impl FnMut(ElementId),
    ) -> gfx_ui::errors::Result<()> {
        let Some(index) = self
            .0
            .upgrade()
            .filter(|index| index.scope == *ctx.tree.scope())
        else {
            return Ok(());
        };
        let mut pending = ctx.tree.children(parent)?;
        pending.reverse();
        while let Some(id) = pending.pop() {
            if !index.mounted(ctx, id) || index.boundary(id) != source::Boundary::None {
                continue;
            }
            if index.is_assembly_host(id) {
                let offset = pending.len();
                pending.extend(ctx.tree.node(id)?.child_ids());
                pending[offset..].reverse();
            } else {
                visit(id);
            }
        }
        Ok(())
    }

    pub(crate) fn is_source_child(&self, ctx: &BuildContext, id: ElementId) -> bool {
        self.0.upgrade().is_some_and(|index| {
            index.mounted(ctx, id) && index.boundary(id) == source::Boundary::None
        })
    }

    pub fn is_mounted(&self, ctx: &BuildContext, id: ElementId) -> bool {
        self.0.upgrade().is_some_and(|index| index.mounted(ctx, id))
    }
    pub fn presence_revision(&self) -> u64 {
        self.0
            .upgrade()
            .map_or(0, |index| index.presence_revision.get())
    }
    pub(crate) fn slot_revision(&self) -> (u64, u64) {
        self.0.upgrade().map_or((0, 0), |index| {
            (index.slot_revision.get(), index.presence_revision.get())
        })
    }
    pub fn revision(&self) -> u64 {
        self.0.upgrade().map_or(0, |index| index.revision.get())
    }
    pub fn contains(&self, ctx: &BuildContext, id: ElementId, key: &str) -> bool {
        self.read(ctx, id, key, |_| ()).is_some()
    }
    /// Read one effective data-* value for measured native behavior. Empty and absent values
    /// remain distinct; reading does not create a watcher or retain the source widget.
    pub fn value(&self, ctx: &BuildContext, id: ElementId, key: &str) -> Option<String> {
        self.read(ctx, id, key, str::to_owned)
    }
    pub fn matches(&self, ctx: &BuildContext, id: ElementId, key: &str, value: &str) -> bool {
        self.read(ctx, id, key, |actual| actual == value)
            .unwrap_or(false)
    }

    /// Find effective attribute values across mounted providers without walking unmarked layout
    /// subtrees. Reuse the caller's selector strings instead of allocating copies of attributes.
    pub fn matching_values<'a>(
        &self,
        ctx: &BuildContext,
        key: &str,
        candidates: &[&'a str],
    ) -> Vec<(ElementId, &'a str)> {
        let Some(index) = self
            .0
            .upgrade()
            .filter(|index| index.scope == *ctx.tree.scope())
        else {
            return Vec::new();
        };
        index
            .entries
            .borrow()
            .iter()
            .filter_map(|(&id, owners)| {
                let matching = effective_attribute(owners, key, |actual| {
                    candidates
                        .iter()
                        .copied()
                        .find(|&candidate| candidate == actual)
                })
                .flatten()??;
                index.mounted(ctx, id).then_some((id, matching))
            })
            .collect()
    }

    pub(crate) fn read<T>(
        &self,
        ctx: &BuildContext,
        id: ElementId,
        key: &str,
        read: impl FnOnce(&str) -> T,
    ) -> Option<T> {
        self.read_declaration(ctx, id, key, read).flatten()
    }

    /// A winning declaration can explicitly remove a lower-priority alias's attribute.
    /// An absent source element also suppresses caller defaults.
    pub(crate) fn read_declaration<T>(
        &self,
        ctx: &BuildContext,
        id: ElementId,
        key: &str,
        read: impl FnOnce(&str) -> T,
    ) -> Option<Option<T>> {
        let index = self.0.upgrade()?;
        if !index.mounted(ctx, id) {
            return Some(None);
        }
        index
            .entries
            .borrow()
            .get(&id)
            .and_then(|owners| effective_attribute(owners, key, read))
    }
}

fn effective_attribute<T>(
    owners: &BTreeMap<u64, Weak<Entry>>,
    key: &str,
    read: impl FnOnce(&str) -> T,
) -> Option<Option<T>> {
    for entry in owners
        .values()
        .rev()
        .filter_map(Weak::upgrade)
        .filter(|entry| entry.alive.get())
    {
        if let Some(value) = entry.values.borrow().0.get(key) {
            return Some(value.as_deref().map(read));
        }
    }
    None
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
    /// Describe the source element for structural selectors and native label association.
    /// Passing None removes this wrapper's declaration and preserves any underlying declaration.
    pub fn set_source_element(
        &self,
        ctx: &BuildContext,
        element: Option<SourceElement>,
    ) -> anyhow::Result<()> {
        let provider = self.provider.as_ref().unwrap();
        provider.validate(ctx)?;
        provider.set_source_element(element);
        Ok(())
    }

    pub fn configure(&self, ctx: &BuildContext, source: &State<Attributes>) -> anyhow::Result<()> {
        self.provider.as_ref().unwrap().bind(ctx, source)
    }

    /// Declare an explicit role for source selectors on a custom root.
    /// Passing None restores any declaration from its wrapped component.
    pub fn set_source_role(
        &self,
        ctx: &BuildContext,
        role: Option<SemanticRole>,
    ) -> anyhow::Result<()> {
        let provider = self.provider.as_ref().unwrap();
        provider.validate(ctx)?;
        provider.set_source_role(role);
        Ok(())
    }

    /// Bind an authored aria-expanded attribute for source selectors on a custom root.
    /// The semantic expansion state and its actions are configured on the native widget.
    pub fn bind_source_expanded(
        &self,
        ctx: &BuildContext,
        expanded: Option<&StateCell<bool>>,
    ) -> anyhow::Result<()> {
        let provider = self.provider.as_ref().unwrap();
        provider.validate(ctx)?;
        provider.bind_source_expanded(expanded);
        Ok(())
    }
}

#[cfg(test)]
mod tests;
