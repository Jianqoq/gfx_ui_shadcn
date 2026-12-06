//! One window-local aggregate and observer pair per control, with weak label contributions.
use super::model::Model;
use crate::data;
use gfx_ui::{
    build::{BuildContext, HandlerScope, Widget},
    ids::ElementId,
    layout::LayoutTreeScope,
    semantics::SemanticTargets,
    var::StateCell,
};
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    rc::{Rc, Weak},
};
#[derive(Default)]
struct Position {
    root: Option<ElementId>,
    path: Vec<usize>,
    present: bool,
}
impl Position {
    fn prepare(
        &mut self,
        ctx: &BuildContext,
        id: ElementId,
        source: &data::Reading,
    ) -> anyhow::Result<()> {
        self.root = None;
        self.path.clear();
        self.present = source.is_mounted(ctx, id);
        if !self.present {
            return Ok(());
        }
        let mut node = ctx.tree.node(id)?;
        while let Some(parent) = node.parent() {
            self.path.push(
                parent
                    .child_ids()
                    .position(|child| child == node.id())
                    .ok_or_else(|| anyhow::anyhow!("Label parent is missing its authored child"))?,
            );
            node = parent;
        }
        self.root = Some(node.id());
        self.path.reverse();
        Ok(())
    }
}
struct Entry {
    id: ElementId,
    model: Weak<Model>,
    native_target: Cell<Option<ElementId>>,
    native_implicit: Cell<bool>,
    redraw: Weak<Cell<bool>>,
    position: RefCell<Position>,
}
struct Connection {
    label: Weak<Entry>,
    // A declared Label target supplies a relationship without extra focus observers.
    observe_focus: Option<bool>,
}
#[derive(Clone, Copy, Default, Eq, PartialEq)]
pub(super) enum ReferenceKind {
    #[default]
    Manual,
    Nonlabelable,
    Native,
    Generated,
}

impl ReferenceKind {
    fn is_labelable(self) -> bool {
        matches!(self, Self::Native | Self::Generated)
    }
}

#[derive(Default)]
struct Control {
    root: Option<ElementId>,
    kind: ReferenceKind,
    source_labelable: bool,
    authored_name: bool,
    field_label: Option<StateCell<Option<ElementId>>>,
    action_disabled: Option<StateCell<bool>>,
    source_parent: Option<ElementId>,
    source_next: Option<ElementId>,
    labels: Vec<Connection>,
    focus: HandlerScope,
    blur: HandlerScope,
}
pub(super) struct Index {
    scope: LayoutTreeScope,
    entries: RefCell<HashMap<ElementId, Weak<Entry>>>,
    controls: RefCell<HashMap<ElementId, Control>>,
    revision: Cell<u64>,
    native_revision: Cell<u64>,
    prepared: Cell<Option<(u64, u64, u64, u64)>>,
    source: data::Reading,
}
impl Index {
    fn shared(ctx: &mut BuildContext, root: &impl Widget) -> Weak<Self> {
        let source = data::Reading::new(ctx, Rc::downgrade(&root.get_base().get_redraw_signal()));
        let scope = ctx.tree.scope().clone();
        ctx.window_shared(|| Self {
            scope,
            entries: RefCell::default(),
            controls: RefCell::default(),
            revision: Cell::new(0),
            native_revision: Cell::new(0),
            prepared: Cell::new(None),
            source,
        })
    }

    fn register_control(
        self: &Rc<Self>,
        ctx: &mut BuildContext,
        id: ElementId,
    ) -> anyhow::Result<()> {
        if !self.controls.borrow().contains_key(&id) {
            let index = Rc::downgrade(self);
            ctx.on_unmount(id, move |_| {
                if let Some(index) = index.upgrade() {
                    index.remove_control(id);
                }
                Ok(())
            })?;
            self.controls.borrow_mut().insert(id, Control::default());
            self.changed();
        }
        Ok(())
    }

    fn targets(index: &Weak<Self>, id: ElementId) -> SemanticTargets {
        let index = index.clone();
        SemanticTargets::computed(move || {
            index
                .upgrade()
                .map_or_else(Vec::new, |index| index.labels(id))
        })
    }

    fn changed(&self) {
        self.revision.set(self.revision.get().wrapping_add(1));
    }
    fn source_labelable(&self, ctx: &BuildContext, id: ElementId) -> bool {
        use data::SourceElement;
        !matches!(
            self.source.element(ctx, id),
            Some(SourceElement::Other | SourceElement::Link | SourceElement::Image)
        )
    }

    pub(super) fn prepare(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.scope == *ctx.tree.scope(),
            "Label relationships belong to another window"
        );
        let element_revision = self.source.element_revision();
        let key = (
            ctx.tree.structure_generation(),
            self.revision.get(),
            self.source.presence_revision(),
            element_revision,
        );
        if self.prepared.get() == Some(key) {
            return Ok(());
        }
        let entries: Vec<_> = self
            .entries
            .borrow()
            .values()
            .filter_map(Weak::upgrade)
            .collect();
        let mut controls = self.controls.borrow_mut();
        for (&id, control) in controls.iter_mut() {
            control.labels.retain(|connection| {
                connection.observe_focus.is_some() && connection.label.strong_count() != 0
            });
            control.root = if self.source.is_mounted(ctx, id) {
                ctx.tree.node(id)?.ancestors().last().map(|node| node.id())
            } else {
                None
            };
            // A generated input is a separate source node from its styled widget.
            // Native button wrappers instead follow their effective rendered tag.
            control.source_labelable = control.root.is_some()
                && (control.kind == ReferenceKind::Generated || self.source_labelable(ctx, id));
        }
        drop(controls);
        // Discover targets once for the whole window after native candidates commit.
        // Release registry borrows before publishing targets to application observers.
        for entry in &entries {
            let Some(model) = entry.model.upgrade() else {
                continue;
            };
            let discover = entry.native_implicit.get();
            let changed = {
                let controls = self.controls.borrow();
                model.order.borrow_mut().prepare(
                    ctx,
                    entry.id,
                    discover.then(|| (self.native_revision.get(), element_revision)),
                    |id| {
                        discover
                            && controls
                                .get(&id)
                                .is_some_and(|c| c.kind.is_labelable() && c.source_labelable)
                    },
                )?
            };
            if changed {
                let previous = model.target.get_val();
                model.refresh_target();
                if previous != model.target.get_val()
                    && let Some(redraw) = entry.redraw.upgrade()
                {
                    redraw.set(true);
                }
            }
        }

        for entry in entries {
            let Some(model) = entry.model.upgrade() else {
                continue;
            };
            entry
                .position
                .borrow_mut()
                .prepare(ctx, entry.id, &self.source)?;
            let label = Rc::downgrade(&entry);
            let request = entry.native_target.get();
            if let Some(requested) = request {
                // Source Portals share the document/window for explicit associations. Use
                // the same mounted, labelable control for activation and accessible naming.
                let root = entry.position.borrow().root;
                let controls = self.controls.borrow();
                let target = root.is_some()
                    && match controls.get(&requested) {
                        Some(control) => {
                            control.root == root
                                && (control.source_labelable
                                    && control.kind != ReferenceKind::Nonlabelable
                                    || control.labels.iter().any(|link| link.label.ptr_eq(&label)))
                        }
                        // A caller can explicitly point at a custom native widget without
                        // giving it implicit HTML labelability. A declared nonlabelable tag
                        // must use a manual connection instead of an HTML association.
                        None => {
                            self.source.is_mounted(ctx, requested)
                                && self.source_labelable(ctx, requested)
                                && ctx
                                    .tree
                                    .node(requested)?
                                    .ancestors()
                                    .last()
                                    .map(|node| node.id())
                                    == root
                        }
                    };
                drop(controls);
                model.resolve_native_target(target.then_some(requested));
            }
            if (entry.native_implicit.get() || request.is_some())
                && let Some(id) = model.target.get_val()
                && let Some(control) = self.controls.borrow_mut().get_mut(&id)
                && !control
                    .labels
                    .iter()
                    .any(|connection| connection.label.ptr_eq(&label))
            {
                control.labels.push(Connection {
                    label,
                    observe_focus: None,
                });
            }
        }
        let mut controls = self.controls.borrow_mut();
        let mut parents = HashSet::new();
        for (&id, control) in controls.iter_mut() {
            control.labels.sort_by(|a, b| {
                // No callbacks run while sorting; the just-pruned weak entries are still live.
                let a = a.label.upgrade().unwrap();
                let b = b.label.upgrade().unwrap();
                a.position.borrow().path.cmp(&b.position.borrow().path)
            });
            control.source_parent = None;
            control.source_next = None;
            if control.kind == ReferenceKind::Generated && control.root.is_some() {
                control.source_parent = self.source.source_parent(ctx, id)?;
                if let Some(parent) = control.source_parent
                    && control.labels.len() > 1
                {
                    parents.insert(parent);
                }
            }
        }
        // Read each relevant source sibling list once. Only registered controls need a
        // cached successor, even when a parent has many unrelated children.
        for parent in parents {
            let mut previous = None;
            self.source.visit_source_children(ctx, parent, |child| {
                if let Some(control) = previous.replace(child).and_then(|id| controls.get_mut(&id))
                {
                    control.source_next = Some(child);
                }
            })?;
        }
        self.prepared.set(Some(key));
        Ok(())
    }
    pub(super) fn native_action_enabled(&self, id: ElementId) -> Option<bool> {
        self.controls
            .borrow()
            .get(&id)
            .filter(|control| control.kind.is_labelable() && control.source_labelable)
            .map(|control| {
                !control
                    .action_disabled
                    .as_ref()
                    .is_some_and(StateCell::get_val)
            })
    }

    fn labels(&self, id: ElementId) -> Vec<ElementId> {
        let controls = self.controls.borrow();
        let Some(control) = controls.get(&id).filter(|control| control.root.is_some()) else {
            return Vec::new();
        };
        if let Some(label) = control.field_label.as_ref().and_then(StateCell::get_val) {
            return vec![label];
        }
        if control.kind == ReferenceKind::Generated
            && let Some(parent) = control.source_parent
            && let Some(entry) = self.entries.borrow().get(&parent).and_then(Weak::upgrade)
            && entry
                .model
                .upgrade()
                .is_some_and(|model| model.active.get_val())
        {
            // The generated checkbox is a source sibling of the Switch root. A direct
            // wrapping Label names it even if the Label's explicit activation target differs.
            return vec![parent];
        }

        let mut labels = control.labels.iter().filter_map(|connection| {
            let entry = connection.label.upgrade()?;
            let model = entry.model.upgrade()?;
            let position = entry.position.borrow();
            (model.active.get_val()
                && (!control.authored_name || connection.observe_focus.is_some())
                && model.target.get_val() == Some(id)
                && position.present
                && position.root == control.root)
                .then(|| (entry.id, model.has_explicit_target()))
        });
        if control.kind == ReferenceKind::Generated {
            let Some((first, _)) = labels.next() else {
                return Vec::new();
            };
            // Base UI checks the explicit Label immediately after the generated input
            // before reading input.labels[0]. Only naming selection uses this priority.
            let selected = control
                .source_next
                .filter(|&next| {
                    next == first || labels.any(|(id, explicit)| explicit && id == next)
                })
                .unwrap_or(first);
            vec![selected]
        } else {
            labels.map(|(id, _)| id).collect()
        }
    }
    fn models(&self, id: ElementId) -> Vec<(Rc<Model>, Option<bool>)> {
        self.controls
            .borrow()
            .get(&id)
            .map_or_else(Vec::new, |control| {
                control
                    .labels
                    .iter()
                    .filter_map(|connection| {
                        Some((
                            connection.label.upgrade()?.model.upgrade()?,
                            connection.observe_focus,
                        ))
                    })
                    .collect()
            })
    }
    fn remove_control(&self, id: ElementId) {
        // Release the registry borrow before publishing focus or association state.
        let models = self.models(id);
        if self
            .controls
            .borrow_mut()
            .remove(&id)
            .is_some_and(|c| c.kind.is_labelable())
        {
            self.native_revision
                .set(self.native_revision.get().wrapping_add(1));
        }
        self.changed();
        for (model, _) in models {
            model.remove_control(id);
        }
    }
    fn retire(&self, entry: &Rc<Entry>) {
        let retired = Rc::downgrade(entry);
        let mut entries = self.entries.borrow_mut();
        if entries
            .get(&entry.id)
            .is_some_and(|current| current.ptr_eq(&retired))
        {
            entries.remove(&entry.id);
        }
        drop(entries);
        for control in self.controls.borrow_mut().values_mut() {
            control
                .labels
                .retain(|connection| !connection.label.ptr_eq(&retired));
        }
        // Keep empty controls until their own retirement: their observer pair still exists.
        // Recreating that slot after each label removal would stack duplicate native callbacks.
        self.changed();
    }
}
pub(super) fn use_reference(
    ctx: &mut BuildContext,
    owner: &mut impl Widget,
    kind: ReferenceKind,
    field_label: Option<StateCell<Option<ElementId>>>,
    authored_name: bool,
    action_disabled: Option<StateCell<bool>>,
) -> anyhow::Result<()> {
    let index = Index::shared(ctx, owner);
    let shared = index
        .upgrade()
        .expect("window owns native label relationships");
    let id = owner.id();
    shared.register_control(ctx, id)?;
    let mut controls = shared.controls.borrow_mut();
    let control = controls.get_mut(&id).unwrap();
    if control.kind != kind {
        control.kind = kind;
        shared
            .native_revision
            .set(shared.native_revision.get().wrapping_add(1));
        shared.changed();
    }
    control.field_label = field_label;
    control.action_disabled = action_disabled;
    // A caller's authored name takes precedence over automatic native Label targets.
    // Explicit connections retain the existing LabelLink naming policy.
    control.authored_name = authored_name;
    drop(controls);
    owner
        .semantics_handle()
        .set_associated_labels(Index::targets(&index, id));
    Ok(())
}

pub(super) struct Relation {
    entry: Rc<Entry>,
    pub(super) index: Weak<Index>,
}
impl Relation {
    pub(super) fn new(ctx: &mut BuildContext, root: &impl Widget, model: &Rc<Model>) -> Self {
        let index = Index::shared(ctx, root);
        let entry = Rc::new(Entry {
            id: root.id(),
            model: Rc::downgrade(model),
            native_target: Cell::new(None),
            native_implicit: Cell::new(false),
            redraw: Rc::downgrade(&root.get_base().get_redraw_signal()),
            position: RefCell::default(),
        });
        let shared = index
            .upgrade()
            .expect("window owns native label relationships");
        shared
            .entries
            .borrow_mut()
            .insert(root.id(), Rc::downgrade(&entry));
        shared.changed();
        Self { entry, index }
    }
    pub(super) fn bind_native(
        &self,
        target: Option<ElementId>,
        implicit: bool,
    ) -> anyhow::Result<bool> {
        let index = self
            .index
            .upgrade()
            .ok_or_else(|| anyhow::anyhow!("Label relationships have retired"))?;
        let changed_target = self.entry.native_target.replace(target) != target;
        let changed_discovery = self.entry.native_implicit.replace(implicit) != implicit;
        let changed = changed_target || changed_discovery;
        if changed {
            index.changed();
        }
        Ok(changed)
    }
    pub(super) fn connect(
        &self,
        ctx: &mut BuildContext,
        id: ElementId,
        text_input: bool,
    ) -> gfx_ui::errors::Result<SemanticTargets> {
        let index = self
            .index
            .upgrade()
            .ok_or_else(|| anyhow::anyhow!("Label relationships have retired"))?;
        index.register_control(ctx, id)?;
        let entry = Rc::downgrade(&self.entry);
        {
            let mut controls = index.controls.borrow_mut();
            let control = controls.get_mut(&id).unwrap();
            if let Some(connection) = control
                .labels
                .iter_mut()
                .find(|connection| connection.label.ptr_eq(&entry))
            {
                if connection.observe_focus.replace(text_input).is_none() {
                    index.changed();
                }
            } else {
                control.labels.push(Connection {
                    label: entry,
                    observe_focus: Some(text_input),
                });
                index.changed();
            }
            // Observing focus must not make a passive authored root focusable. Scope markers
            // avoid duplicate callbacks and recover when the control retires its own event group.
            if !control.focus.is_alive() {
                let index = self.index.clone();
                control.focus = ctx.observe_focused(id, move |event| {
                    if let Some(index) = index.upgrade() {
                        for (model, text_input) in index.models(id) {
                            if let Some(text_input) = text_input {
                                model.focused(id, event.event.focus_visible, text_input);
                            }
                        }
                    }
                    Ok(())
                })?;
            }
            if !control.blur.is_alive() {
                let index = self.index.clone();
                control.blur = ctx.observe_blurred(id, move |_| {
                    if let Some(index) = index.upgrade() {
                        for (model, observe_focus) in index.models(id) {
                            if observe_focus.is_some() {
                                model.blurred(id);
                            }
                        }
                    }
                    Ok(())
                })?;
            }
        }
        Ok(Index::targets(&self.index, id))
    }
}
impl Drop for Relation {
    fn drop(&mut self) {
        if let Some(index) = self.index.upgrade() {
            index.retire(&self.entry);
        }
    }
}
