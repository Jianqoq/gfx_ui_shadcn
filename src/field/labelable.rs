//! Committed labelable scopes for Base Field.Root and Field.Item.
use crate::{bindings::Bindings, data, label::link::LabelTarget};
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    semantics::{SemanticTargets, SemanticsHandle},
    var::{State, StateCell},
};
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, HashMap},
    rc::{Rc, Weak},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Role {
    Scope,
    Control,
    Group,
    Label,
    Message,
}

#[derive(Default)]
struct Scope {
    parent: Option<ElementId>,
    control: Option<LabelTarget>,
    label: Option<ElementId>,
    messages: Vec<ElementId>,
}

struct Entry {
    id: ElementId,
    role: Role,
    order: u64,
    live: Cell<bool>,
    active: Cell<bool>,
    disabled: Cell<bool>,
    force_focus_visible: Cell<bool>,
    authored_messages: State<Vec<ElementId>>,
    label: StateCell<Option<ElementId>>,
    control: StateCell<Option<LabelTarget>>,
    messages: State<Vec<ElementId>>,
}

struct Index {
    entries: RefCell<BTreeMap<u64, Weak<Entry>>>,
    next: Cell<u64>,
    revision: Cell<u64>,
    prepared: Cell<Option<(u64, u64, u64)>>,
    source: data::Reading,
    redraw: Weak<Cell<bool>>,
}

impl Index {
    fn changed(&self) {
        self.revision.set(self.revision.get().wrapping_add(1));
        self.redraw();
    }

    fn redraw(&self) {
        if let Some(signal) = self.redraw.upgrade() {
            signal.set(true);
        }
    }

    fn prepare(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        let key = (
            ctx.tree.structure_generation(),
            self.revision.get(),
            self.source.presence_revision(),
        );
        if self.prepared.get() == Some(key) {
            return Ok(());
        }
        let (entries, detached): (Vec<_>, Vec<_>) = self
            .entries
            .borrow()
            .values()
            .filter_map(Weak::upgrade)
            .filter(|entry| entry.live.get())
            .partition(|entry| entry.active.get() && self.source.is_mounted(ctx, entry.id));
        let mut scopes: HashMap<_, Scope> = entries
            .iter()
            .filter(|entry| entry.role == Role::Scope)
            .map(|entry| (entry.id, Scope::default()))
            .collect();
        let mut associations = Vec::with_capacity(entries.len());
        for entry in entries {
            let ancestor = ctx
                .tree
                .node(entry.id)?
                .ancestors()
                .skip(1)
                .find_map(|node| scopes.contains_key(&node.id()).then_some(node.id()));
            if entry.role == Role::Scope {
                scopes.get_mut(&entry.id).unwrap().parent = ancestor;
            } else if let Some(scope) = ancestor.and_then(|id| scopes.get_mut(&id)) {
                match entry.role {
                    Role::Control => {
                        scope.control.get_or_insert(LabelTarget {
                            id: entry.id,
                            disabled: entry.disabled.get(),
                            force_focus_visible: entry.force_focus_visible.get(),
                        });
                    }
                    Role::Label => scope.label = Some(entry.id),
                    Role::Message => scope.messages.push(entry.id),
                    Role::Group | Role::Scope => {}
                }
            }
            associations.push((entry, ancestor));
        }

        // Membership snapshots are computed before publishing state. No registry borrow survives
        // publication, so retiring an element from a watcher cannot leave a recycled attachment.
        self.prepared.set(Some(key));
        let mut changed = false;
        for (entry, ancestor) in associations {
            if self.revision.get() != key.1 {
                break;
            }
            let scope = ancestor.and_then(|id| scopes.get(&id));
            match entry.role {
                Role::Control | Role::Group => {
                    let label = scope.and_then(|scope| scope.label);
                    let mut messages = Vec::new();
                    if let Some(scope) = scope {
                        if let Some(parent) = scope.parent.and_then(|id| scopes.get(&id)) {
                            messages.extend_from_slice(&parent.messages);
                        }
                        messages.extend_from_slice(&scope.messages);
                    }
                    changed |=
                        entry.label.get_val() != label || *entry.messages.get_ref() != messages;
                    entry.label.set_if_changed(label);
                    entry.messages.set_if_changed(messages);
                }
                Role::Label => {
                    let control = scope.and_then(|scope| scope.control);
                    changed |= entry.control.get_val() != control;
                    entry.control.set_if_changed(control);
                }
                Role::Message | Role::Scope => {}
            }
        }
        // Detached controls may still be retained by their owner. Drop their old associations
        // before their next controlled reattachment rather than exposing stale tree edges.
        for entry in detached {
            changed |= entry.clear();
        }
        if changed {
            self.redraw();
        }
        Ok(())
    }
}

impl Entry {
    fn clear(&self) -> bool {
        let changed = self.label.get_val().is_some()
            || self.control.get_val().is_some()
            || !self.messages.get_ref().is_empty();
        self.label.set_if_changed(None);
        self.control.set_if_changed(None);
        self.messages.set_if_changed(Vec::new());
        changed
    }
}

pub(crate) struct Member {
    entry: Rc<Entry>,
    index: Weak<Index>,
}

struct Lease(Weak<Entry>, Weak<Index>);
impl Drop for Lease {
    fn drop(&mut self) {
        if let Some(entry) = self.0.upgrade() {
            retire(&entry, &self.1);
        }
    }
}

fn retire(entry: &Entry, index: &Weak<Index>) {
    if !entry.live.replace(false) {
        return;
    }
    if let Some(index) = index.upgrade() {
        index.entries.borrow_mut().remove(&entry.order);
        index.changed();
    }
    entry.clear();
}

impl Drop for Member {
    fn drop(&mut self) {
        retire(&self.entry, &self.index);
    }
}

impl Member {
    pub fn attach(
        ctx: &mut BuildContext,
        root: &impl Widget,
        role: Role,
        active: bool,
    ) -> gfx_ui::errors::Result<Self> {
        ctx.validate_widget_owner(root)?;
        let id = root.id();
        let redraw = Rc::downgrade(&root.get_base().get_redraw_signal());
        let source = data::Reading::new(ctx, redraw.clone());
        let index = ctx.window_shared(|| Index {
            entries: RefCell::default(),
            next: Cell::default(),
            revision: Cell::default(),
            prepared: Cell::default(),
            source,
            redraw,
        });
        let shared = index.upgrade().expect("window owns Field associations");
        let order = shared
            .next
            .get()
            .checked_add(1)
            .expect("Field registration order overflow");
        shared.next.set(order);
        let entry = Rc::new(Entry {
            id,
            role,
            order,
            live: Cell::new(true),
            active: Cell::new(active),
            disabled: Cell::new(false),
            force_focus_visible: Cell::new(false),
            authored_messages: State::default(),
            label: StateCell::default(),
            control: StateCell::default(),
            messages: State::default(),
        });
        let lease = Lease(Rc::downgrade(&entry), index.clone());
        ctx.on_unmount(id, move |_| {
            drop(lease);
            Ok(())
        })?;
        let projection = index.clone();
        ctx.on_layout_inputs_prepared(id, move |ctx| {
            if let Some(index) = projection.upgrade() {
                index.prepare(ctx)?;
            }
            Ok(false)
        })?;
        shared
            .entries
            .borrow_mut()
            .insert(order, Rc::downgrade(&entry));
        shared.changed();
        Ok(Self { entry, index })
    }

    pub fn set_active(&self, active: bool) {
        if self.entry.active.replace(active) != active
            && let Some(index) = self.index.upgrade()
        {
            index.changed();
        }
    }

    pub fn bind_active(&self, bindings: &Bindings, active: &StateCell<bool>) {
        let entry = Rc::downgrade(&self.entry);
        let index = self.index.clone();
        bindings.watch(active, move |active| {
            if let Some(entry) = entry.upgrade()
                && entry.active.replace(active) != active
                && let Some(index) = index.upgrade()
            {
                index.changed();
            }
        });
    }

    pub fn label(&self) -> &StateCell<Option<ElementId>> {
        &self.entry.label
    }

    pub fn control(&self) -> &StateCell<Option<LabelTarget>> {
        &self.entry.control
    }

    pub fn bind_control(
        &self,
        bindings: &Bindings,
        disabled: &StateCell<bool>,
        force_focus_visible: bool,
    ) {
        if self.entry.force_focus_visible.replace(force_focus_visible) != force_focus_visible
            && let Some(index) = self.index.upgrade()
        {
            index.changed();
        }
        let entry = Rc::downgrade(&self.entry);
        let index = self.index.clone();
        bindings.watch(disabled, move |disabled| {
            if let Some(entry) = entry.upgrade()
                && entry.disabled.replace(disabled) != disabled
                && let Some(index) = index.upgrade()
            {
                index.changed();
            }
        });
    }

    pub fn set_authored_descriptions(&self, targets: impl IntoIterator<Item = ElementId>) {
        self.entry
            .authored_messages
            .set_if_changed(targets.into_iter().collect());
    }

    pub fn descriptions(
        &self,
        bindings: &Bindings,
        semantics: SemanticsHandle,
        error: Option<Rc<dyn Fn() -> Option<ElementId>>>,
    ) {
        let scoped = self.entry.messages.clone();
        let authored = self.entry.authored_messages.clone();
        let messages = bindings
            .value([scoped.dependency(), authored.dependency()], move || {
                let mut merged = Vec::new();
                for id in authored
                    .get_ref()
                    .iter()
                    .chain(scoped.get_ref().iter())
                    .copied()
                {
                    if !merged.contains(&id) {
                        merged.push(id);
                    }
                }
                merged
            })
            .as_state()
            .clone();
        if let Some(error) = error {
            semantics.set_described_by(SemanticTargets::computed(move || {
                let mut described_by = messages.get_ref().clone();
                if let Some(id) = error()
                    && !described_by.contains(&id)
                {
                    described_by.push(id);
                }
                described_by
            }));
            bindings.on_retire(move || semantics.clear_described_by());
            return;
        }

        // A plain checkbox outside these scopes leaves its authored descriptions alone.
        let owned = Rc::new(Cell::new(false));
        let retire = owned.clone();
        let target = semantics.clone();
        bindings.on_retire(move || {
            if retire.get() {
                target.clear_described_by();
            }
        });
        let current = messages.clone();
        let apply = move || {
            let ids = current.get_ref();
            if !ids.is_empty() {
                owned.set(true);
                semantics.set_described_by(ids.clone());
            } else if owned.replace(false) {
                semantics.clear_described_by();
            }
        };
        apply();
        let watch = messages.watch(apply);
        bindings.on_retire(move || drop(watch));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gfx_ui::{elements::Rect, macros::component, testing::with_build_context};

    #[component(hierarchy:root { shared first { label_a hint_a control } second { label_b hint_b } })]
    struct Scene {
        #[child]
        root: Rect,
        #[child]
        shared: Rect,
        #[child]
        first: Rect,
        #[child]
        label_a: Rect,
        #[child]
        hint_a: Rect,
        #[child]
        control: Rect,
        #[child]
        second: Rect,
        #[child]
        label_b: Rect,
        #[child]
        hint_b: Rect,
    }

    #[test]
    fn field_reparenting_updates_label_targets_and_description_membership_together() {
        with_build_context(|ctx| {
            let scene = Scene::build(ctx).unwrap();
            let root = Member::attach(ctx, scene.root.as_ref(), Role::Scope, true).unwrap();
            let _first = Member::attach(ctx, scene.first.as_ref(), Role::Scope, true).unwrap();
            let _second = Member::attach(ctx, scene.second.as_ref(), Role::Scope, true).unwrap();
            let label_a = Member::attach(ctx, scene.label_a.as_ref(), Role::Label, true).unwrap();
            let label_b = Member::attach(ctx, scene.label_b.as_ref(), Role::Label, true).unwrap();
            let _shared = Member::attach(ctx, scene.shared.as_ref(), Role::Message, true).unwrap();
            let _hint_a = Member::attach(ctx, scene.hint_a.as_ref(), Role::Message, true).unwrap();
            let hint_b = Member::attach(ctx, scene.hint_b.as_ref(), Role::Message, true).unwrap();
            let control = Member::attach(ctx, scene.control.as_ref(), Role::Control, true).unwrap();
            let index = root.index.upgrade().unwrap();
            index.prepare(ctx).unwrap();

            assert_eq!(
                label_a.control().get_val(),
                Some(LabelTarget {
                    id: scene.control.id(),
                    disabled: false,
                    force_focus_visible: false
                })
            );
            assert_eq!(control.label().get_val(), Some(scene.label_a.id()));
            assert_eq!(
                *control.entry.messages.get_ref(),
                [scene.shared.id(), scene.hint_a.id()]
            );
            assert_eq!(label_b.control().get_val(), None);

            ctx.tree
                .set_children(
                    scene.second.id(),
                    &[scene.label_b.id(), scene.hint_b.id(), scene.control.id()],
                )
                .unwrap();
            index.prepare(ctx).unwrap();
            assert_eq!(label_a.control().get_val(), None);
            assert_eq!(
                label_b.control().get_val(),
                Some(LabelTarget {
                    id: scene.control.id(),
                    disabled: false,
                    force_focus_visible: false
                })
            );
            assert_eq!(control.label().get_val(), Some(scene.label_b.id()));
            assert_eq!(
                *control.entry.messages.get_ref(),
                [scene.shared.id(), scene.hint_b.id()]
            );

            ctx.remove(scene.hint_b.id()).unwrap();
            index.prepare(ctx).unwrap();
            assert!(
                !hint_b.entry.live.get(),
                "Field message retires with the source node"
            );
            assert_eq!(*control.entry.messages.get_ref(), [scene.shared.id()]);

            ctx.remove(scene.control.id()).unwrap();
            index.prepare(ctx).unwrap();
            assert_eq!(label_b.control().get_val(), None);
            assert_eq!(control.label().get_val(), None);
            assert!(control.entry.messages.get_ref().is_empty());
        });
    }
}
