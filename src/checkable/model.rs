//! Retained native input checkedness/tracking, independently of the rendered Base root state.
use super::{ChangeDecision, CheckableEvents, CheckableState};
use crate::bindings::Bindings;
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    interaction::component_event::Activated,
    layout::LayoutTreeScope,
    scene::event_ctx::EventCtx,
    var::{State, StateCell},
};
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CheckableSnapshot {
    pub checked: bool,
    pub indeterminate: bool,
    pub disabled: bool,
    pub input_disabled: bool,
    pub read_only: bool,
    pub required: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckableFormSnapshot {
    pub checked: bool,
    pub indeterminate: bool,
    pub disabled: bool,
    pub input_disabled: bool,
    pub value: String,
    pub name: Option<String>,
    pub required: bool,
    pub will_validate: bool,
    pub value_missing: bool,
    pub custom_validity: Option<String>,
    pub valid: bool,
    pub entries: Vec<(String, String)>,
}
#[derive(Clone)]
pub(crate) enum FormName {
    Author,
    Field(State<Option<String>>),
    Group {
        owner: ElementId,
        name: State<Option<String>>,
        parent: bool,
    },
}

#[derive(Clone)]
struct Configuration {
    state: CheckableState,
    mixed: StateCell<bool>,
    events: CheckableEvents,
    name: FormName,
}
#[derive(Clone, Copy, PartialEq, Eq)]
struct Stamp {
    checked: bool,
    mixed: bool,
    disabled: bool,
    required: bool,
    read_only: bool,
    invalid: bool,
    value: u64,
    unchecked: u64,
}
impl Configuration {
    fn stamp(&self) -> Stamp {
        Stamp {
            checked: self.state.checked.get_val(),
            mixed: self.mixed.get_val(),
            disabled: self.state.disabled.get_val(),
            required: self.state.required.get_val(),
            read_only: self.state.read_only.get_val(),
            invalid: self.state.invalid.get_val(),
            value: self.state.value.revision(),
            unchecked: self.state.unchecked_value.revision(),
        }
    }
}
struct Inner {
    owner: ElementId,
    scope: LayoutTreeScope,
    alive: Cell<bool>,
    generation: Cell<u64>,
    configuration: RefCell<Option<Configuration>>,
    bindings: Bindings,
    fieldset: crate::fieldset::Reading,
    stamp: Cell<Option<Stamp>>,
    default_checked: Cell<Option<bool>>,
    input_checked: Cell<bool>,
    input_mixed: Cell<bool>,
    tracked_checked: Cell<bool>,
    custom_validity: RefCell<Option<String>>,
}
#[derive(Clone)]
pub(crate) struct Model(Rc<Inner>);
#[derive(Clone)]
pub struct CheckableContext(Weak<Inner>);
struct Lease(Model);
impl Drop for Lease {
    fn drop(&mut self) {
        self.0.retire();
    }
}
impl CheckableContext {
    pub(super) fn model(&self) -> anyhow::Result<Model> {
        self.0
            .upgrade()
            .filter(|m| m.alive.get())
            .map(Model)
            .ok_or_else(|| anyhow::anyhow!("Checkable has retired"))
    }
    pub(crate) fn activate(&self, event: &mut EventCtx<Activated>) -> anyhow::Result<()> {
        self.model()?.activate(event)?;
        Ok(())
    }
    pub(crate) fn activate_click(
        &self,
        event: &mut EventCtx<Activated>,
        disabled: bool,
        read_only: bool,
    ) -> anyhow::Result<()> {
        if disabled {
            event.prevent_default();
        } else if !read_only {
            // A writable checkbox or switch consumes the host action even if its change is vetoed.
            event.prevent_default();
            self.activate(event)?;
        }
        Ok(())
    }
    pub fn state(&self) -> anyhow::Result<CheckableState> {
        Ok(self.model()?.configuration()?.state)
    }
    pub fn snapshot(&self) -> anyhow::Result<CheckableSnapshot> {
        self.model()?.snapshot()
    }
    pub fn form_snapshot(&self, name: Option<&str>) -> anyhow::Result<CheckableFormSnapshot> {
        self.model()?.form_snapshot(name)
    }
    pub(crate) fn logical_validation_owner(&self) -> Option<ElementId> {
        let configuration = self.model().ok()?.configuration().ok()?;
        match configuration.name {
            FormName::Group { owner, name, .. }
                if name.get_ref().as_ref().is_some_and(|name| !name.is_empty()) =>
            {
                Some(owner)
            }
            _ => None,
        }
    }

    pub(crate) fn configuration_revision(&self) -> anyhow::Result<u64> {
        Ok(self.model()?.0.generation.get())
    }

    /// Set the retained input's custom constraint independently of its checked state and entries.
    /// An empty message clears the constraint, including on a currently disabled input.
    pub fn set_custom_validity(&self, message: &str) -> anyhow::Result<()> {
        let model = self.model()?;
        model.configuration()?;
        model
            .0
            .custom_validity
            .replace((!message.is_empty()).then(|| message.to_owned()));
        Ok(())
    }
    /// HTML reset changes the hidden input, not the rendered Base checked state or its tracker.
    pub fn reset_input(&self) -> anyhow::Result<()> {
        self.model()?.reset_input()
    }
}
impl Model {
    pub fn new(ctx: &mut BuildContext, owner: &impl Widget) -> gfx_ui::errors::Result<Self> {
        let model = Self(Rc::new(Inner {
            owner: owner.id(),
            scope: ctx.tree.scope().clone(),
            alive: Cell::new(true),
            generation: Cell::new(0),
            configuration: RefCell::new(None),
            bindings: Bindings::default(),
            fieldset: crate::fieldset::Reading::new(ctx, owner)?,
            stamp: Cell::new(None),
            default_checked: Cell::new(None),
            input_checked: Cell::new(false),
            input_mixed: Cell::new(false),
            tracked_checked: Cell::new(false),
            custom_validity: RefCell::default(),
        }));
        let lease = Lease(model.clone());
        ctx.on_unmount(owner.id(), move |_| {
            drop(lease);
            Ok(())
        })?;
        Ok(model)
    }
    pub fn context(&self) -> CheckableContext {
        CheckableContext(Rc::downgrade(&self.0))
    }
    pub(crate) fn fieldset(&self) -> &crate::fieldset::Reading {
        &self.0.fieldset
    }
    pub fn owner(&self) -> ElementId {
        self.0.owner
    }
    pub fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.0.scope == *ctx.tree.scope(),
            "Checkable belongs to another window"
        );
        anyhow::ensure!(
            self.0.alive.get() && ctx.tree.has_node(self.0.owner),
            "Checkable has retired"
        );
        Ok(())
    }
    fn configuration(&self) -> anyhow::Result<Configuration> {
        anyhow::ensure!(self.0.alive.get(), "Checkable has retired");
        self.0
            .configuration
            .borrow()
            .clone()
            .ok_or_else(|| anyhow::anyhow!("Checkable is not configured"))
    }
    pub fn configure(
        &self,
        ctx: &BuildContext,
        state: &CheckableState,
        mixed: StateCell<bool>,
        events: CheckableEvents,
    ) -> anyhow::Result<()> {
        self.configure_with_form_name(ctx, state, mixed, events, FormName::Author)
    }

    pub(crate) fn configure_with_form_name(
        &self,
        ctx: &BuildContext,
        state: &CheckableState,
        mixed: StateCell<bool>,
        events: CheckableEvents,
        name: FormName,
    ) -> anyhow::Result<()> {
        self.validate(ctx)?;
        ctx.validate_owner(self.0.owner)?;
        self.0.bindings.clear();
        self.0
            .generation
            .set(self.0.generation.get().wrapping_add(1));
        self.0.configuration.replace(Some(Configuration {
            state: state.clone(),
            mixed: mixed.clone(),
            events,
            name,
        }));
        self.reconcile();
        self.0
            .fieldset
            .bind_control_disabled(&self.0.bindings, &state.disabled);
        for source in [
            &state.checked,
            &state.disabled,
            &state.read_only,
            &state.required,
            &state.invalid,
            &mixed,
        ] {
            let weak = self.context();
            self.0.bindings.watch(source, move |_| {
                if let Ok(model) = weak.model() {
                    model.reconcile();
                }
            });
        }
        let weak = self.context();
        let watch = state.value.watch(move || {
            if let Ok(model) = weak.model() {
                model.reconcile();
            }
        });
        self.0.bindings.on_retire(move || drop(watch));
        let weak = self.context();
        let watch = state.unchecked_value.watch(move || {
            if let Ok(model) = weak.model() {
                model.reconcile();
            }
        });
        self.0.bindings.on_retire(move || drop(watch));
        Ok(())
    }
    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.0.fieldset.prepare(ctx)
    }
    fn reconcile(&self) {
        let Ok(c) = self.configuration() else { return };
        let stamp = c.stamp();
        let previous = self.0.stamp.replace(Some(stamp));
        if self.0.default_checked.get().is_none() {
            self.0.default_checked.set(Some(stamp.checked));
        }
        self.0.input_checked.set(stamp.checked);
        self.0.tracked_checked.set(stamp.checked);
        // The Base layout effect depends on checked/mixed, not every parent prop render.
        if previous.is_none_or(|p| p.checked != stamp.checked || p.mixed != stamp.mixed) {
            self.0.input_mixed.set(stamp.mixed);
        }
    }
    fn current(&self) -> anyhow::Result<Configuration> {
        let c = self.configuration()?;
        // An earlier user observer can read before our copied source watcher. Read current props
        // without erasing reset-only native checkedness when root props did not actually change.
        if self.0.stamp.get() != Some(c.stamp()) {
            self.reconcile();
        }
        Ok(c)
    }
    pub fn snapshot(&self) -> anyhow::Result<CheckableSnapshot> {
        let c = self.current()?;
        let s = c.state;
        Ok(CheckableSnapshot {
            checked: s.checked.get_val(),
            indeterminate: c.mixed.get_val(),
            disabled: s.disabled.get_val(),
            input_disabled: s.disabled.get_val() || self.0.fieldset.is_disabled(),
            read_only: s.read_only.get_val(),
            required: s.required.get_val(),
        })
    }
    pub fn form_snapshot(&self, name: Option<&str>) -> anyhow::Result<CheckableFormSnapshot> {
        let c = self.current()?;
        let disabled = c.state.disabled.get_val();
        let input_disabled = disabled || self.0.fieldset.is_disabled();
        let checked = self.0.input_checked.get();
        let value = c.state.value.get_ref().clone();
        let required = c.state.required.get_val();
        let missing = required && !checked;
        let custom_validity = self.0.custom_validity.borrow().clone();
        let mut entries = Vec::new();
        let field_name = match &c.name {
            FormName::Field(name) | FormName::Group { name, .. } => Some(name.get_ref()),
            _ => None,
        };
        let name = match &c.name {
            FormName::Group { parent: true, .. } => None,
            _ => field_name.as_deref().and_then(Option::as_deref).or(name),
        };
        if let Some(name) = name.filter(|n| !n.is_empty() && !input_disabled) {
            // The separate unchecked hidden input follows rendered ROOT checkedness. A native
            // reset may therefore temporarily leave both entries, or neither, just like HTML.
            if !c.state.checked.get_val()
                && let Some(v) = c.state.unchecked_value.get_ref().as_ref()
            {
                entries.push((name.to_owned(), v.clone()));
            }
            if checked {
                entries.push((name.to_owned(), value.clone()));
            }
        }
        Ok(CheckableFormSnapshot {
            checked,
            indeterminate: self.0.input_mixed.get(),
            disabled,
            input_disabled,
            value,
            name: name.map(str::to_owned),
            required,
            will_validate: !input_disabled,
            value_missing: missing,
            valid: !missing && custom_validity.is_none(),
            custom_validity,
            entries,
        })
    }
    pub fn reset_input(&self) -> anyhow::Result<()> {
        self.current()?;
        self.0
            .input_checked
            .set(self.0.default_checked.get().unwrap());
        Ok(())
    }
    pub(super) fn request(
        &self,
        accept: impl FnOnce(bool) -> anyhow::Result<ChangeDecision>,
    ) -> anyhow::Result<bool> {
        let c = self.current()?;
        if !c.state.can_change() {
            return Ok(false);
        }
        let generation = self.0.generation.get();
        let next = !self.0.input_checked.get();
        self.0.input_checked.set(next);
        self.0.input_mixed.set(false);
        // HTML reset does not update React's native checkbox tracker. A subsequent click that
        // merely returns to its tracked value dispatches no Base checked-change callback.
        if self.0.tracked_checked.replace(next) == next {
            return Ok(false);
        }
        let decision = accept(next);
        let active = || self.0.alive.get() && self.0.generation.get() == generation;
        if active() {
            // Disabling/read-only during the accepted callback is not cancellation in Base UI.
            if matches!(decision, Ok(ChangeDecision::Accept)) && !c.state.controlled {
                c.state.checked.set_if_changed(next);
            }
            if active() {
                self.reconcile();
            }
        }
        decision.map(|d| d == ChangeDecision::Accept)
    }
    pub fn activate(&self, event: &mut EventCtx<Activated>) -> anyhow::Result<bool> {
        let handler = self.configuration()?.events.on_checked_change;
        self.request(|value| {
            handler.map_or(Ok(ChangeDecision::Accept), |handler| handler(value, event))
        })
    }
    pub fn retire(&self) {
        if self.0.alive.replace(false) {
            self.0.bindings.clear();
            self.0.configuration.take();
        }
    }
}
#[cfg(test)]
mod tests;
