//! Native layout order, validation and focus intents shared by Questionnaire parts.
pub(super) mod keyboard;
#[cfg(test)]
mod tests;
use super::{
    QuestionnaireEvents, QuestionnaireProps, QuestionnaireSnapshot, QuestionnaireStatus, item::Item,
};
use crate::{bindings::Bindings, form::FormData, owner::Owner};
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    scene::scene_ctx::SceneCtx,
    var::StateCell,
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Action {
    Previous,
    Skip,
    Next,
    Submit,
    Confirm,
}

#[derive(Clone, Copy)]
enum FocusTarget {
    Step,
    Answer(ElementId),
}
#[derive(Clone)]
struct FocusIntent {
    name: String,
    target: FocusTarget,
    origin: Option<ElementId>,
}

struct Step {
    name: String,
    required: bool,
    item: Option<Rc<Item>>,
}

#[derive(Clone)]
pub struct QuestionnaireContext(Weak<Model>);
impl QuestionnaireContext {
    pub(super) fn model(&self) -> anyhow::Result<Rc<Model>> {
        self.0
            .upgrade()
            .filter(|model| model.alive.get())
            .ok_or_else(|| anyhow::anyhow!("Questionnaire has retired"))
    }
    pub fn snapshot(&self) -> anyhow::Result<QuestionnaireSnapshot> {
        Ok(self.model()?.snapshot.get_val())
    }
    pub fn current_item(&self) -> anyhow::Result<Option<String>> {
        Ok(self.model()?.current_name())
    }
    /// Successful fields in native tree order, including answers to inactive steps.
    pub fn form_data(&self, ctx: &BuildContext) -> anyhow::Result<FormData> {
        let model = self.model()?;
        model.prepare(ctx)?;
        Ok(model.form_data())
    }
    pub fn reset(&self, ctx: &BuildContext) -> anyhow::Result<bool> {
        self.model()?.reset(ctx)
    }
    pub fn submit(&self, ctx: &BuildContext) -> anyhow::Result<bool> {
        self.model()?.act(ctx, Action::Submit)
    }
}

pub(super) struct Model {
    pub owner: Owner,
    root: ElementId,
    alive: Cell<bool>,
    redraw: Rc<Cell<bool>>,
    pub narrow: StateCell<bool>,
    pub snapshot: StateCell<QuestionnaireSnapshot>,
    config: RefCell<(Rc<QuestionnaireProps>, QuestionnaireEvents)>,
    bindings: Bindings,
    items: RefCell<HashMap<ElementId, Weak<Item>>>,
    order: RefCell<Vec<Weak<Item>>>,
    revision: Cell<u64>,
    ordered_revision: Cell<Option<(u64, u64)>>,
    uncontrolled: RefCell<Option<String>>,
    previous_active: RefCell<Option<String>>,
    proposed_fallback: RefCell<Option<(Option<String>, String)>>,
    intent: RefCell<Option<FocusIntent>>,
    refreshing: Cell<bool>,
    refresh_pending: Cell<bool>,
    reset_in_progress: Cell<bool>,
}
impl Model {
    pub fn new(ctx: &mut BuildContext, root: &impl Widget) -> gfx_ui::errors::Result<Rc<Self>> {
        let model = Rc::new(Self {
            owner: Owner::new(ctx, root, "Questionnaire")?,
            root: root.id(),
            alive: Cell::new(true),
            redraw: root.get_base().get_redraw_signal(),
            narrow: StateCell::new(ctx.viewport_size().is_some_and(|size| size.0 < 640.0)),
            snapshot: StateCell::new(QuestionnaireSnapshot::default()),
            config: RefCell::default(),
            bindings: Bindings::default(),
            items: RefCell::default(),
            order: RefCell::default(),
            revision: Cell::new(0),
            ordered_revision: Cell::new(None),
            uncontrolled: RefCell::default(),
            previous_active: RefCell::default(),
            proposed_fallback: RefCell::default(),
            intent: RefCell::default(),
            refreshing: Cell::new(false),
            refresh_pending: Cell::new(false),
            reset_in_progress: Cell::new(false),
        });
        let lease = Lease(Rc::downgrade(&model));
        ctx.on_unmount(root.id(), move |_| {
            drop(lease);
            Ok(())
        })?;
        Ok(model)
    }
    pub fn context(self: &Rc<Self>) -> QuestionnaireContext {
        QuestionnaireContext(Rc::downgrade(self))
    }
    pub fn configure(self: &Rc<Self>, props: QuestionnaireProps, events: QuestionnaireEvents) {
        self.bindings.clear();
        let source = props.item.clone();
        self.config.replace((Rc::new(props), events));
        self.proposed_fallback.take();
        if let Some(source) = source {
            let weak = Rc::downgrade(self);
            let watch = source.watch(move || {
                if let Some(model) = weak.upgrade() {
                    model.refresh();
                    model.redraw.set(true);
                }
            });
            self.bindings.on_retire(move || drop(watch));
        }
        self.refresh();
        self.redraw.set(true);
    }
    pub fn register_item(&self, item: &Rc<Item>) {
        let mut items = self.items.borrow_mut();
        items.retain(|id, other| {
            *id != item.id && other.upgrade().is_some_and(|other| other.name != item.name)
        });
        items.insert(item.id, Rc::downgrade(item));
        drop(items);
        self.invalidate_order();
    }
    pub fn remove_item(&self, item: &Item) {
        let owns = self
            .items
            .borrow()
            .get(&item.id)
            .and_then(Weak::upgrade)
            .is_some_and(|current| std::ptr::eq(current.as_ref(), item));
        if owns {
            self.items.borrow_mut().remove(&item.id);
            self.invalidate_order();
        }
    }
    pub fn invalidate_order(&self) {
        self.revision.set(self.revision.get().wrapping_add(1));
        self.redraw.set(true);
    }
    pub fn prepare(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        self.owner.validate(ctx)?;
        let key = (ctx.tree.structure_generation(), self.revision.get());
        if self.ordered_revision.get() != Some(key) {
            self.read_order(ctx)?;
            self.ordered_revision.set(Some(key));
            self.refresh();
        }
        self.repair_active(ctx)
    }
    fn read_order(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        let registry: HashMap<_, _> = self
            .items
            .borrow()
            .iter()
            .filter_map(|(&id, item)| {
                item.upgrade()
                    .filter(|item| item.live())
                    .map(|item| (id, item))
            })
            .collect();
        let mut order = Vec::new();
        let mut parts: HashMap<ElementId, Vec<ElementId>> = HashMap::new();
        let mut stack = vec![(self.root, None)];
        while let Some((id, mut scope)) = stack.pop() {
            if let Some(item) = registry.get(&id) {
                scope = Some(id);
                order.push(Rc::downgrade(item));
            }
            if let Some(scope) = scope
                && registry[&scope].owns_part(id)
            {
                parts.entry(scope).or_default().push(id);
            }
            stack.extend(
                ctx.tree
                    .children(id)?
                    .into_iter()
                    .rev()
                    .map(|child| (child, scope)),
            );
        }
        // Retained nodes may leave the real tree without losing their original registrations.
        // Clear their old order and publication before exposing the newly committed structure.
        let old = self.order.replace(order);
        for item in old.into_iter().filter_map(|entry| entry.upgrade()) {
            if !self
                .order
                .borrow()
                .iter()
                .any(|entry| entry.ptr_eq(&Rc::downgrade(&item)))
            {
                item.set_order(Vec::new());
                item.publish(false, false, false, |_, _| None);
            }
        }
        for (id, item) in registry {
            item.set_order(parts.remove(&id).unwrap_or_default());
        }
        Ok(())
    }
    fn ordered(&self) -> Vec<Rc<Item>> {
        self.order
            .borrow()
            .iter()
            .filter_map(Weak::upgrade)
            .filter(|item| item.live())
            .collect()
    }
    fn steps(&self) -> Vec<Step> {
        let enabled: Vec<_> = self
            .ordered()
            .into_iter()
            .filter(|item| !item.disabled())
            .collect();
        let config = self.config.borrow();
        if let Some(definitions) = &config.0.items {
            let enabled: HashMap<_, _> = enabled
                .iter()
                .map(|item| (item.name.as_str(), item))
                .collect();
            definitions
                .iter()
                .filter(|step| !step.disabled)
                .map(|step| Step {
                    name: step.name.clone(),
                    required: step.required,
                    item: enabled.get(step.name.as_str()).map(|item| (*item).clone()),
                })
                .collect()
        } else {
            enabled
                .into_iter()
                .map(|item| Step {
                    name: item.name.clone(),
                    required: item.required(),
                    item: Some(item),
                })
                .collect()
        }
    }
    fn active_name(&self) -> Option<String> {
        if let Some(source) = &self.config.borrow().0.item {
            source.get_ref().clone()
        } else {
            self.uncontrolled.borrow().clone()
        }
    }
    fn current_name(&self) -> Option<String> {
        self.previous_active.borrow().clone()
    }
    fn initial<'a>(&self, steps: &'a [Step]) -> Option<&'a str> {
        let config = self.config.borrow();
        steps
            .iter()
            .find(|s| Some(s.name.as_str()) == config.0.default_item.as_deref())
            .or(steps.first())
            .map(|s| s.name.as_str())
    }
    fn repair_active(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        if self.snapshot.get_val().current != 0 {
            self.proposed_fallback.take();
            return Ok(());
        }
        let Some(first) = self.steps().into_iter().next() else {
            return Ok(());
        };
        let key = (self.active_name(), first.name);
        if self.proposed_fallback.borrow().as_ref() != Some(&key) {
            self.proposed_fallback.replace(Some(key.clone()));
            self.go_to(&key.1, FocusTarget::Step, ctx.focused_element())?;
        }
        Ok(())
    }
    pub fn refresh(&self) {
        if !self.alive.get() || self.reset_in_progress.get() {
            return;
        }
        self.refresh_pending.set(true);
        if self.refreshing.replace(true) {
            return;
        }
        while self.refresh_pending.replace(false) {
            self.publish();
        }
        self.refreshing.set(false);
    }
    fn publish(&self) {
        let steps = self.steps();
        let props = self.config.borrow().0.clone();
        let controlled = props.item.is_some();
        let definitions = props.items.as_ref();
        let shortcuts = props.shortcuts;
        if !controlled && self.uncontrolled.borrow().is_none() {
            self.uncontrolled
                .replace(self.initial(&steps).map(str::to_owned));
        }
        let name = self.active_name();
        let index = steps
            .iter()
            .position(|step| Some(step.name.as_str()) == name.as_deref());
        let current = index.map(|index| &steps[index]);
        let first = index == Some(0);
        let last = index.is_some_and(|index| index + 1 == steps.len());
        let previous = self
            .previous_active
            .replace(current.map(|step| step.name.clone()));
        if controlled
            && previous.is_some()
            && previous != name
            && let Some(step) = current
            && self
                .intent
                .borrow()
                .as_ref()
                .is_none_or(|intent| intent.name != step.name)
        {
            self.queue_focus(&step.name, FocusTarget::Step, None);
        }
        self.snapshot.set_if_changed(QuestionnaireSnapshot {
            current: index.map_or(0, |i| i + 1),
            total: steps.len(),
            first,
            last,
            required: current.map(|step| step.required),
            status: current.map(|step| {
                step.item
                    .as_ref()
                    .map_or(QuestionnaireStatus::Unanswered, |item| item.status())
            }),
        });
        let active_id = current
            .and_then(|step| step.item.as_ref())
            .map(|item| item.id);
        for item in self.ordered() {
            let definition = definitions
                .and_then(|definitions| definitions.iter().find(|step| step.name == item.name));
            item.publish(Some(item.id) == active_id, first, last, |answer, index| {
                let shortcuts = shortcuts?;
                if definitions.is_some() {
                    let value = answer.value.choice_value()?;
                    let i = definition?
                        .choices
                        .iter()
                        .filter(|choice| !choice.disabled)
                        .position(|choice| choice.value == value)?;
                    shortcuts.at(i)
                } else {
                    shortcuts.at(index)
                }
            });
        }
    }

    fn queue_focus(&self, name: &str, target: FocusTarget, origin: Option<ElementId>) {
        self.intent.replace(Some(FocusIntent {
            name: name.to_owned(),
            target,
            origin,
        }));
        self.redraw.set(true);
    }
    fn go_to(
        &self,
        name: &str,
        target: FocusTarget,
        origin: Option<ElementId>,
    ) -> anyhow::Result<()> {
        if self.active_name().as_deref() == Some(name) {
            if matches!(target, FocusTarget::Answer(_)) {
                self.queue_focus(name, target, origin);
            }
            return Ok(());
        }
        let (controlled, handler) = {
            let config = self.config.borrow();
            (config.0.item.is_some(), config.1.on_item_change.clone())
        };
        self.queue_focus(name, target, origin);
        if !controlled {
            self.uncontrolled.replace(Some(name.to_owned()));
            self.refresh();
        }
        if let Some(handler) = handler {
            handler(name)?;
        }
        Ok(())
    }
    pub fn flush_focus(&self, ctx: &mut SceneCtx) {
        let intent = self.intent.borrow().clone();
        let Some(intent) =
            intent.filter(|intent| self.current_name().as_deref() == Some(&intent.name))
        else {
            return;
        };
        let current = ctx.focused_element();
        if intent.origin.is_some() && current.is_some() && current != intent.origin {
            self.intent.take();
            return;
        }
        let Some(item) = self
            .ordered()
            .into_iter()
            .find(|item| item.name == intent.name && item.view.get_val().active)
        else {
            return;
        };
        let target = match intent.target {
            FocusTarget::Step => item.id,
            FocusTarget::Answer(target)
                if item.enabled().iter().any(|answer| answer.id == target) =>
            {
                target
            }
            FocusTarget::Answer(_) => item.invalid_target(),
        };
        if current == Some(target) || ctx.request_focus(target, true) {
            self.intent.take();
        }
    }
    pub fn act(&self, ctx: &BuildContext, action: Action) -> anyhow::Result<bool> {
        self.prepare(ctx)?;
        let steps = self.steps();
        let origin = ctx.focused_element();
        if action == Action::Submit {
            return self.submit(&steps, origin);
        }
        let name = self.active_name();
        let Some(index) = steps
            .iter()
            .position(|step| Some(step.name.as_str()) == name.as_deref())
        else {
            return Ok(false);
        };
        let step = &steps[index];
        if action == Action::Previous {
            return if let Some(previous) = index.checked_sub(1) {
                self.go_to(&steps[previous].name, FocusTarget::Step, origin)?;
                Ok(true)
            } else {
                Ok(false)
            };
        }
        let Some(item) = &step.item else {
            return Ok(false);
        };
        let next = steps.get(index + 1);
        if action == Action::Next && next.is_none() {
            return Ok(false);
        }
        if action == Action::Skip {
            if step.required || item.required() {
                return Ok(false);
            }
            item.skip();
        } else if let Err(target) = item.validate(self.native_validation()) {
            self.queue_focus(&step.name, FocusTarget::Answer(target), origin);
            return Ok(false);
        }
        if self.active_name() != name {
            return Ok(false);
        }
        if let Some(next) = next {
            self.go_to(&next.name, FocusTarget::Step, origin)?;
            Ok(true)
        } else {
            self.submit(&steps, origin)
        }
    }
    fn native_validation(&self) -> bool {
        self.config.borrow().0.native_validation
    }
    fn submit(&self, steps: &[Step], origin: Option<ElementId>) -> anyhow::Result<bool> {
        for step in steps {
            if let Some(item) = &step.item
                && let Err(target) = item.validate(self.native_validation())
            {
                self.go_to(&step.name, FocusTarget::Answer(target), origin)?;
                return Ok(false);
            }
        }
        let handler = self.config.borrow().1.on_submit.clone();
        if let Some(handler) = handler {
            handler(&self.form_data())?;
        }
        Ok(true)
    }
    fn form_data(&self) -> FormData {
        let mut entries = Vec::new();
        for item in self.ordered() {
            if item.status() != QuestionnaireStatus::Skipped {
                entries.extend(
                    item.enabled()
                        .into_iter()
                        .filter(|answer| {
                            if answer.value.is_input() {
                                item.selected(answer.id)
                            } else {
                                answer
                                    .value
                                    .controlled()
                                    .unwrap_or_else(|| item.selected(answer.id))
                            }
                        })
                        .map(|answer| (item.name.clone(), answer.value.entry())),
                );
            }
        }
        FormData { entries }
    }
    fn reset(&self, ctx: &BuildContext) -> anyhow::Result<bool> {
        self.prepare(ctx)?;
        let handler = self.config.borrow().1.on_reset.clone();
        if let Some(handler) = handler
            && !handler()?
        {
            return Ok(false);
        }
        self.reset_in_progress.set(true);
        for item in self.ordered() {
            item.reset();
        }
        self.reset_in_progress.set(false);
        self.refresh();
        if let Some(name) = self.initial(&self.steps()) {
            self.go_to(name, FocusTarget::Step, ctx.focused_element())?;
        }
        Ok(true)
    }
}
struct Lease(Weak<Model>);
impl Drop for Lease {
    fn drop(&mut self) {
        if let Some(model) = self.0.upgrade() {
            model.alive.set(false);
            model.bindings.clear();
        }
    }
}
