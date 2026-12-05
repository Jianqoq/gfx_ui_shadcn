use super::{
    CheckboxGroupEvents, CheckboxGroupState,
    field::Field,
    selection::{ChildEdit, Cycle},
};
use crate::{
    bindings::Bindings,
    checkable::{ChangeDecision, CheckableContext},
};
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    interaction::component_event::Activated,
    layout::LayoutTreeScope,
    scene::event_ctx::EventCtx,
    var::{State, StateCell, batch},
};
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    rc::{Rc, Weak},
};

#[derive(Clone, Default, PartialEq)]
pub(super) struct Snapshot {
    pub values: Vec<String>,
    pub selected: HashSet<String>,
    pub all: Option<Vec<String>>,
    pub disabled: bool,
}

#[derive(Clone)]
struct Configuration {
    state: CheckboxGroupState,
    events: CheckboxGroupEvents,
}

pub(super) struct Member {
    pub key: State<String>,
    pub disabled: StateCell<bool>,
    pub parent: bool,
    owner: ElementId,
    live: Cell<bool>,
    input: RefCell<Option<CheckableContext>>,
}

struct Inner {
    owner: ElementId,
    scope: LayoutTreeScope,
    alive: Cell<bool>,
    generation: Cell<u64>,
    bindings: Bindings,
    configuration: RefCell<Option<Configuration>>,
    snapshot: State<Snapshot>,
    disabled: StateCell<bool>,
    remembered: RefCell<Option<Vec<String>>>,
    cycle: Cell<Cycle>,
    members: RefCell<Vec<Weak<Member>>>,
    membership: Cell<u64>,
    prepared: Cell<Option<(u64, u64)>>,
    controls: State<Vec<ElementId>>,
    field: Field,
    field_focus: Cell<Option<ElementId>>,
    redraw: Weak<Cell<bool>>,
}

#[derive(Clone)]
pub(in crate::checkbox) struct Model(Rc<Inner>);

#[derive(Clone)]
pub struct CheckboxGroupContext(Weak<Inner>);

struct Lease(Model);

impl Drop for Lease {
    fn drop(&mut self) {
        self.0.retire();
    }
}

impl CheckboxGroupContext {
    pub(in crate::checkbox) fn model(&self) -> Option<Model> {
        self.0.upgrade().filter(|m| m.alive.get()).map(Model)
    }

    pub fn values(&self) -> anyhow::Result<Vec<String>> {
        let model = self
            .model()
            .ok_or_else(|| anyhow::anyhow!("CheckboxGroup has retired"))?;
        let configuration = model.configuration()?;
        Ok(configuration.state.values.get_ref().clone())
    }
}

impl Model {
    pub fn new(ctx: &mut BuildContext, root: &impl Widget) -> gfx_ui::errors::Result<Self> {
        let model = Self(Rc::new(Inner {
            owner: root.id(),
            scope: ctx.tree.scope().clone(),
            alive: Cell::new(true),
            generation: Cell::default(),
            bindings: Bindings::default(),
            configuration: RefCell::default(),
            snapshot: State::default(),
            disabled: StateCell::default(),
            remembered: RefCell::default(),
            cycle: Cell::default(),
            members: RefCell::default(),
            membership: Cell::default(),
            prepared: Cell::default(),
            controls: State::default(),
            field: Field::default(),
            field_focus: Cell::default(),
            redraw: Rc::downgrade(&root.get_base().get_redraw_signal()),
        }));
        let lease = Lease(model.clone());
        ctx.on_unmount(root.id(), move |_| {
            drop(lease);
            Ok(())
        })?;
        Ok(model)
    }

    pub fn context(&self) -> CheckboxGroupContext {
        CheckboxGroupContext(Rc::downgrade(&self.0))
    }

    pub fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.0.scope == *ctx.tree.scope(),
            "CheckboxGroup belongs to another window"
        );
        anyhow::ensure!(
            self.0.alive.get() && ctx.tree.has_node(self.0.owner),
            "CheckboxGroup has retired"
        );
        Ok(())
    }

    fn configuration(&self) -> anyhow::Result<Configuration> {
        self.0
            .configuration
            .borrow()
            .clone()
            .ok_or_else(|| anyhow::anyhow!("CheckboxGroup is not configured"))
    }

    pub fn configure_with_field(
        &self,
        state: &CheckboxGroupState,
        events: CheckboxGroupEvents,
        field_disabled: StateCell<bool>,
    ) {
        self.0
            .generation
            .set(self.0.generation.get().wrapping_add(1));
        self.0.bindings.clear();
        self.0.configuration.replace(Some(Configuration {
            state: state.clone(),
            events,
        }));
        if self.0.remembered.borrow().is_none() {
            self.0
                .remembered
                .replace(Some(state.values.get_ref().clone()));
        }
        let model = self.context();
        let source = state.clone();
        let snapshot = self.0.bindings.value(
            [
                state.values.dependency(),
                state.all_values.dependency(),
                state.disabled.dependency(),
                field_disabled.dependency(),
            ],
            move || {
                let values = source.values.get_ref();
                Snapshot {
                    selected: values.iter().cloned().collect(),
                    values: values.clone(),
                    all: source.all_values.get_ref().clone(),
                    disabled: source.disabled.get_val() || field_disabled.get_val(),
                }
            },
        );
        let live = Rc::new(Cell::new(true));
        let active = live.clone();
        let published = snapshot.as_state().clone();
        let watch = snapshot.as_state().watch(move || {
            if active.get()
                && let Some(model) = model.model()
            {
                model.publish(published.get_ref().clone());
            }
        });
        self.0.bindings.on_retire(move || {
            live.set(false);
            drop(watch);
        });
        self.publish(snapshot.as_state().get_ref().clone());
    }

    fn publish(&self, snapshot: Snapshot) {
        if self.0.snapshot.get_ref().all != snapshot.all {
            self.changed();
        }
        batch(|| {
            self.0.disabled.set_if_changed(snapshot.disabled);
            self.0.snapshot.set_if_changed(snapshot);
        });
    }

    pub(super) fn snapshot(&self) -> &State<Snapshot> {
        &self.0.snapshot
    }

    pub fn disabled(&self) -> &StateCell<bool> {
        &self.0.disabled
    }

    pub fn controls(&self) -> &State<Vec<ElementId>> {
        &self.0.controls
    }

    pub(in crate::checkbox) fn field(&self) -> &Field {
        &self.0.field
    }

    pub fn owner(&self) -> ElementId {
        self.0.owner
    }

    pub fn field_name(&self) -> &State<Option<String>> {
        self.0.field.name()
    }

    pub(super) fn field_inputs(
        &self,
        ctx: &BuildContext,
    ) -> anyhow::Result<Vec<crate::checkbox::field::Input>> {
        let mut inputs = Vec::new();
        let mut focus = None;
        self.each_attached(ctx, |member| {
            if let Some(context) = member.input.borrow().clone() {
                if !member.parent && focus.is_none() {
                    focus = Some(member.owner);
                }
                inputs.push(context.form_snapshot(None).map(|snapshot| {
                    crate::checkbox::field::Input {
                        owner: member.owner,
                        context,
                        snapshot,
                    }
                }));
            }
        });
        let inputs = inputs.into_iter().collect::<anyhow::Result<_>>()?;
        self.0.field_focus.set(focus);
        Ok(inputs)
    }

    pub(super) fn field_focus_target(&self) -> Option<ElementId> {
        self.0.field_focus.get()
    }

    pub(super) fn redraw(&self) {
        if let Some(signal) = self.0.redraw.upgrade() {
            signal.set(true);
        }
    }

    fn changed(&self) {
        self.0
            .membership
            .set(self.0.membership.get().wrapping_add(1));
        self.redraw();
    }

    pub(super) fn register(
        &self,
        bindings: &Bindings,
        owner: ElementId,
        key: &State<String>,
        disabled: &StateCell<bool>,
        parent: bool,
    ) -> Rc<Member> {
        let member = Rc::new(Member {
            owner,
            key: key.clone(),
            disabled: disabled.clone(),
            parent,
            live: Cell::new(true),
            input: RefCell::default(),
        });
        self.0.members.borrow_mut().push(Rc::downgrade(&member));
        self.changed();
        let group = self.context();
        let watch = key.watch(move || {
            if let Some(model) = group.model() {
                model.changed();
            }
        });
        let group = self.context();
        let lease = member.clone();
        bindings.on_retire(move || {
            drop(watch);
            lease.live.set(false);
            if let Some(model) = group.model() {
                model
                    .0
                    .members
                    .borrow_mut()
                    .retain(|entry| entry.upgrade().is_some_and(|member| member.live.get()));
                model.changed();
            }
        });
        member
    }

    fn attached(&self, ctx: &BuildContext, member: &Member) -> bool {
        member.live.get()
            && ctx.tree.node(member.owner).is_ok_and(|node| {
                node.ancestors()
                    .skip(1)
                    .any(|ancestor| ancestor.id() == self.0.owner)
            })
    }

    fn each_attached(&self, ctx: &BuildContext, mut visit: impl FnMut(&Member)) {
        for member in self.0.members.borrow().iter().filter_map(Weak::upgrade) {
            if self.attached(ctx, &member) {
                visit(&member);
            }
        }
    }

    pub fn prepare(&self, ctx: &BuildContext) {
        let stamp = (ctx.tree.structure_generation(), self.0.membership.get());
        if self.0.prepared.replace(Some(stamp)) == Some(stamp) {
            return;
        }
        let snapshot = self.0.snapshot.get_ref();
        let controls = snapshot.all.as_ref().map_or_else(Vec::new, |all| {
            let mut targets = HashMap::new();
            self.each_attached(ctx, |member| {
                if !member.parent {
                    targets
                        .entry(member.key.get_ref().clone())
                        .or_insert(member.owner);
                }
            });
            all.iter()
                .filter_map(|key| targets.get(key).copied())
                .collect()
        });
        drop(snapshot);
        self.0.controls.set_if_changed(controls);
        let mut focus = None;
        self.each_attached(ctx, |member| {
            if focus.is_none() && !member.parent && member.input.borrow().is_some() {
                focus = Some(member.owner);
            }
        });
        self.0.field_focus.set(focus);
    }

    pub(super) fn generation(&self) -> u64 {
        self.0.generation.get()
    }

    pub(super) fn request(
        &self,
        event: &mut EventCtx<Activated>,
        member: &Member,
        generation: u64,
        next: bool,
        change_local: impl FnOnce(),
    ) -> anyhow::Result<ChangeDecision> {
        let active = |ctx: &BuildContext| {
            self.0.alive.get() && self.generation() == generation && self.attached(ctx, member)
        };
        let ctx = event.build_context()?;
        if !active(&ctx) {
            return Ok(ChangeDecision::Cancel);
        }
        let config = self.configuration()?;
        let snapshot = self.0.snapshot.get_ref();
        let key = member.key.get_ref();
        let with_parent = snapshot.all.is_some();
        let mut cycle = self.0.cycle.get();
        let proposal = if member.parent {
            snapshot.all.as_ref().map(|all| {
                let mut disabled = HashMap::new();
                self.each_attached(&ctx, |item| {
                    disabled.insert(
                        item.key.get_ref().clone(),
                        snapshot.disabled || item.disabled.get_val(),
                    );
                });
                let remembered = self.0.remembered.borrow();
                let (values, phase) = cycle.parent(
                    all,
                    &snapshot.values,
                    remembered.as_deref().unwrap_or_default(),
                    |key| disabled.get(key) == Some(&true),
                );
                cycle = phase;
                values
            })
        } else if key.is_empty() {
            None
        } else {
            let edit = if with_parent {
                ChildEdit::WithParent
            } else {
                ChildEdit::Plain
            };
            Some(edit.apply(&snapshot.values, &key, next))
        };
        drop(key);
        drop(snapshot);
        let Some(proposal) = proposal else {
            change_local();
            return Ok(ChangeDecision::Accept);
        };
        if let Some(handler) = config.events.on_values_change
            && handler(&proposal, event)? == ChangeDecision::Cancel
        {
            return Ok(ChangeDecision::Cancel);
        }
        if !active(&event.build_context()?) {
            return Ok(ChangeDecision::Cancel);
        }
        if member.parent {
            self.0.cycle.set(cycle);
        } else if with_parent {
            self.0.cycle.set(Cycle::Mixed);
            self.0.remembered.replace(Some(proposal.clone()));
        }
        if !config.state.controlled {
            config.state.values.set_if_changed(proposal);
        }
        Ok(ChangeDecision::Accept)
    }

    pub fn retire(&self) {
        if self.0.alive.replace(false) {
            self.0.bindings.clear();
            self.0.configuration.take();
            self.0.members.borrow_mut().clear();
            self.0.field.retire();
            self.0.controls.set_if_changed(Vec::new());
        }
    }
}

impl Member {
    pub(super) fn bind_input(&self, input: CheckableContext) {
        self.input.replace(Some(input));
    }
}
