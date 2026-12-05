//! Field.Root validity, state attributes and validation timing for checkbox controls.
mod task;

use crate::{
    bindings::Bindings,
    checkable::{CheckableContext, CheckableFormSnapshot},
    field::FieldErrorState,
    form::{FormContext, FormFieldValues, ValidationError, ValidationMode},
};
use gfx_ui::{
    build::BuildContext,
    ids::ElementId,
    var::{State, StateCell, batch},
};
use std::{borrow::Borrow, cell::RefCell, rc::Rc};

pub use task::{
    CheckboxFieldAsyncValidator, CheckboxFieldValidationPolicy, CheckboxValidationCompletion,
};
use task::{Commit, Task};

#[derive(Clone, Default)]
pub struct CheckboxFieldState {
    pub disabled: StateCell<bool>,
    pub invalid: StateCell<bool>,
    /// Form errors for this field, replaced by each external update and cleared on value changes.
    pub errors: State<Vec<String>>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CheckboxFieldStatus {
    pub disabled: bool,
    pub valid: Option<bool>,
    pub dirty: bool,
    pub touched: bool,
    pub filled: bool,
    pub focused: bool,
}

pub(super) trait Value: Clone + Default + PartialEq {
    fn filled(&self) -> bool;
}

impl Value for bool {
    fn filled(&self) -> bool {
        *self
    }
}

impl Value for Vec<String> {
    fn filled(&self) -> bool {
        !self.is_empty()
    }
}

pub(super) trait Owner<V> {
    fn with_value<R>(&self, read: impl FnOnce(&V) -> R) -> R;
    fn field_disabled(&self) -> bool;
    fn field_inputs(&self, ctx: &BuildContext) -> anyhow::Result<Vec<Input>>;
    fn bound_form(&self) -> Option<FormContext> {
        None
    }
    fn blur_value(&self) -> anyhow::Result<Option<V>> {
        Ok(None)
    }
}

pub(super) type Validator<T> = Rc<dyn Fn(&T, &FormFieldValues) -> Option<Vec<String>>>;

pub(super) struct Configuration<T: ?Sized> {
    pub form: Option<FormContext>,
    pub state: CheckboxFieldState,
    pub mode: ValidationMode,
    pub validate: Option<Validator<T>>,
    pub policy: CheckboxFieldValidationPolicy<T>,
}

impl<T: ?Sized> Configuration<T> {
    pub fn form<V>(&self, owner: &impl Owner<V>) -> Option<FormContext> {
        self.form.clone().or_else(|| owner.bound_form())
    }

    fn values<V>(
        &self,
        owner: &impl Owner<V>,
        ctx: &BuildContext,
    ) -> anyhow::Result<FormFieldValues> {
        self.form(owner).map_or_else(
            || Ok(FormFieldValues::default()),
            |form| form.field_values(ctx),
        )
    }

    fn validate_on_change<V>(&self, owner: &impl Owner<V>) -> bool {
        self.mode == ValidationMode::OnChange
            || self.mode == ValidationMode::OnSubmit
                && self.form(owner).is_some_and(|form| form.submit_attempted())
    }
}

#[derive(Default)]
struct Lifecycle<V> {
    initial: Option<V>,
    value: V,
    validity: Option<bool>,
    messages: Vec<String>,
    dirty: bool,
    marked_dirty: bool,
    touched: bool,
    focused: Option<ElementId>,
    external_revision: Option<u64>,
    external_errors: Vec<String>,
}

pub(super) struct Field<V, T: ?Sized> {
    configuration: RefCell<Option<Rc<Configuration<T>>>>,
    lifecycle: RefCell<Lifecycle<V>>,
    task: Task,
    name: State<Option<String>>,
    bindings: Bindings,
    invalid: StateCell<bool>,
    pub status: StateCell<CheckboxFieldStatus>,
    pub errors: FieldErrorState,
    pub error_target: StateCell<Option<ElementId>>,
}

impl<V: Default, T: ?Sized> Default for Field<V, T> {
    fn default() -> Self {
        Self {
            configuration: RefCell::default(),
            lifecycle: RefCell::default(),
            task: Task::default(),
            name: State::default(),
            bindings: Bindings::default(),
            invalid: StateCell::default(),
            status: StateCell::default(),
            errors: FieldErrorState::default(),
            error_target: StateCell::default(),
        }
    }
}

pub(super) struct Input {
    pub owner: ElementId,
    pub context: CheckableContext,
    pub snapshot: CheckableFormSnapshot,
}

impl<V: Value + Borrow<T> + 'static, T: ?Sized + 'static> Field<V, T> {
    pub fn configure(
        &self,
        values: &V,
        name: Option<String>,
        config: Option<Configuration<T>>,
        redraw: impl Fn() + Clone + 'static,
    ) {
        self.task.cancel();
        self.bindings.clear();
        let config = config.map(Rc::new);
        self.configuration.replace(config.clone());
        {
            let mut lifecycle = self.lifecycle.borrow_mut();
            if let Some(config) = config.as_ref() {
                lifecycle.initial.get_or_insert_with(|| values.clone());
                lifecycle.value.clone_from(values);
                lifecycle.external_revision = Some(config.state.errors.revision());
                lifecycle.external_errors = config.state.errors.get_ref().clone();
            } else {
                *lifecycle = Lifecycle::default();
            }
        }
        if config.is_none() {
            batch(|| {
                self.status.set_if_changed(Default::default());
                self.errors.errors.set_if_changed(Vec::new());
                self.invalid.set_if_changed(false);
            });
        }
        self.name.set_if_changed(name);
        if let Some(config) = config {
            let invalidate = redraw.clone();
            self.bindings
                .watch(&config.state.invalid, move |_| invalidate());
            let watch = config.state.errors.watch(redraw);
            self.bindings.on_retire(move || drop(watch));
        }
    }

    pub fn configuration(&self) -> Option<Rc<Configuration<T>>> {
        self.configuration.borrow().clone()
    }

    pub fn error(&self) -> Option<ValidationError> {
        (self.status.get_val().valid == Some(false)).then(|| {
            ValidationError::Custom(
                self.errors
                    .errors
                    .get_ref()
                    .iter()
                    .filter_map(Option::as_deref)
                    .collect::<Vec<_>>()
                    .join("\n"),
            )
        })
    }

    pub fn owns(&self, completion: &CheckboxValidationCompletion) -> bool {
        self.task.owns(completion)
    }

    pub fn complete(&self, completion: CheckboxValidationCompletion) -> bool {
        self.task.apply(completion)
    }

    pub fn retire(&self) {
        self.task.cancel();
        self.bindings.clear();
        self.configuration.take();
    }

    pub fn prepare_configuration(
        &self,
        ctx: &mut BuildContext,
        owner: ElementId,
        policy: &CheckboxFieldValidationPolicy<T>,
        on_deadline: impl Fn() + 'static,
    ) -> anyhow::Result<()> {
        policy.check()?;
        if !policy.debounce.is_zero() {
            self.task.install_timer(ctx, owner, on_deadline)?;
        }
        Ok(())
    }

    pub fn deadline_reached(&self) {
        self.task.deadline_reached();
    }

    pub fn invalid(&self) -> &StateCell<bool> {
        &self.invalid
    }

    pub fn description(&self) -> Option<ElementId> {
        (!self.errors.errors.get_ref().is_empty())
            .then(|| self.error_target.get_val())
            .flatten()
    }

    pub fn name(&self) -> &State<Option<String>> {
        &self.name
    }

    pub fn prepare(&self, model: &impl Owner<V>, ctx: &BuildContext) -> anyhow::Result<()> {
        let Some(config) = self.configuration.borrow().clone() else {
            return Ok(());
        };
        let changed = model.with_value(|active| {
            let mut lifecycle = self.lifecycle.borrow_mut();
            let revision = config.state.errors.revision();
            if lifecycle.external_revision != Some(revision) {
                lifecycle.external_revision = Some(revision);
                lifecycle.external_errors = config.state.errors.get_ref().clone();
            }
            if *active == lifecycle.value {
                false
            } else {
                lifecycle.value.clone_from(active);
                lifecycle.external_errors.clear();
                lifecycle.dirty = lifecycle.initial.as_ref() != Some(active);
                lifecycle.marked_dirty |= lifecycle.dirty;
                true
            }
        });
        if changed && config.validate_on_change(model) && !config.policy.debounce.is_zero() {
            self.task.defer(config.policy.debounce)?;
            self.publish(model);
        } else if changed || self.task.due() {
            let values = config.values(model, ctx)?;
            self.commit(model, ctx, &values, false, true)?;
        } else if let Some((commit, outcome)) = self.task.take_result()? {
            let inputs = model.field_inputs(ctx)?;
            if let Some(input) = inputs.iter().find(|input| input.owner == commit.target)
                && input.context.configuration_revision()? == commit.revision
            {
                self.resolve(
                    model,
                    &inputs,
                    input,
                    commit.valid,
                    commit.on_change,
                    outcome.0.as_deref(),
                )?;
            } else {
                self.publish(model);
            }
        } else {
            self.publish(model);
        }

        Ok(())
    }

    pub fn focus(&self, model: &impl Owner<V>, id: ElementId) {
        if self.configuration.borrow().is_some() {
            self.lifecycle.borrow_mut().focused = Some(id);
            self.publish(model);
        }
    }

    pub fn blur(
        &self,
        model: &impl Owner<V>,
        ctx: &BuildContext,
        id: ElementId,
    ) -> anyhow::Result<()> {
        let Some(config) = self.configuration.borrow().clone() else {
            return Ok(());
        };
        {
            let mut lifecycle = self.lifecycle.borrow_mut();
            if lifecycle.focused == Some(id) {
                lifecycle.focused = None;
            }
            lifecycle.touched = true;
        }
        if config.mode == ValidationMode::OnBlur {
            self.commit_as(
                model,
                ctx,
                &config.values(model, ctx)?,
                false,
                false,
                model.blur_value()?,
            )?;
        } else {
            self.publish(model);
        }
        Ok(())
    }

    pub fn validate(&self, model: &impl Owner<V>, ctx: &BuildContext) -> anyhow::Result<()> {
        let Some(config) = self.configuration.borrow().clone() else {
            return Ok(());
        };
        self.commit(model, ctx, &config.values(model, ctx)?, true, false)
    }

    pub fn commit(
        &self,
        model: &impl Owner<V>,
        ctx: &BuildContext,
        values: &FormFieldValues,
        force: bool,
        change: bool,
    ) -> anyhow::Result<()> {
        self.commit_as(model, ctx, values, force, change, None)
    }

    fn commit_as(
        &self,
        model: &impl Owner<V>,
        ctx: &BuildContext,
        values: &FormFieldValues,
        force: bool,
        change: bool,
        value: Option<V>,
    ) -> anyhow::Result<()> {
        let Some(config) = self.configuration.borrow().clone() else {
            return Ok(());
        };
        self.task.cancel();
        let inputs = model.field_inputs(ctx)?;
        let Some(input) = representative(&inputs) else {
            self.publish(model);
            return Ok(());
        };
        let on_change = config.validate_on_change(model);
        let (marked_dirty, was_invalid) = {
            let mut lifecycle = self.lifecycle.borrow_mut();
            lifecycle.marked_dirty |= force;
            (
                lifecycle.marked_dirty,
                self.status.get_val().valid == Some(false),
            )
        };
        let current = &input.snapshot;
        if change && !on_change {
            if !was_invalid {
                self.publish(model);
                return Ok(());
            }
            if !current.value_missing {
                clear_custom(&inputs)?;
                self.finish(model, true, Vec::new());
                return Ok(());
            }
            // A missing checkbox still follows native validation when it also carries custom validity.
            // The browser exposes the native message as one string in this pass.
        }

        let valid = current.custom_validity.is_none() && (!current.value_missing || !marked_dirty);
        let message = native_message(current);
        if message.is_some() && !on_change {
            self.finish(model, valid, message.into_iter().collect());
            return Ok(());
        }

        let selection = value.unwrap_or_else(|| model.with_value(Clone::clone));
        if let Some(validator) = &config.policy.asynchronous {
            let commit = Commit {
                target: input.owner,
                revision: input.context.configuration_revision()?,
                valid,
                on_change,
            };
            self.task
                .start(validator, selection, values.clone(), commit)?;
            self.publish(model);
            return Ok(());
        }

        let result = config
            .validate
            .as_ref()
            .and_then(|validate| validate(selection.borrow(), values));
        // A validator may replace the field while preparing the result.
        if self
            .configuration
            .borrow()
            .as_ref()
            .is_some_and(|active| Rc::ptr_eq(active, &config))
        {
            self.resolve(model, &inputs, input, valid, on_change, result.as_deref())?;
        }
        Ok(())
    }

    fn resolve(
        &self,
        model: &impl Owner<V>,
        inputs: &[Input],
        input: &Input,
        mut valid: bool,
        on_change: bool,
        result: Option<&[String]>,
    ) -> anyhow::Result<()> {
        let messages = if let Some(errors) = result {
            valid = false;
            input.context.set_custom_validity(&errors.join("\n"))?;
            errors.to_vec()
        } else if on_change {
            clear_custom(inputs)?;
            let current = input.context.form_snapshot(None)?;
            valid |= current.valid;
            native_message(&current).into_iter().collect()
        } else {
            Vec::new()
        };
        self.finish(model, valid, messages);
        Ok(())
    }

    fn finish(&self, model: &impl Owner<V>, valid: bool, messages: Vec<String>) {
        {
            let mut lifecycle = self.lifecycle.borrow_mut();
            lifecycle.validity = Some(valid);
            lifecycle.messages = messages;
        }
        self.publish(model);
    }

    fn publish(&self, model: &impl Owner<V>) {
        let focused = self.lifecycle.borrow().focused;
        let disabled = model.field_disabled();
        let filled = model.with_value(Value::filled);
        let config = self.configuration.borrow();
        let lifecycle = self.lifecycle.borrow();
        let external = !lifecycle.external_errors.is_empty();
        let valid = match config.as_ref() {
            None => None,
            Some(_) if disabled => None,
            Some(config) if config.state.invalid.get_val() || external => Some(false),
            Some(_) => lifecycle.validity,
        };
        let status = CheckboxFieldStatus {
            disabled,
            valid,
            dirty: lifecycle.dirty,
            touched: lifecycle.touched,
            filled,
            focused: focused.is_some(),
        };
        let messages = if valid == Some(false) {
            let shown = if external {
                &lifecycle.external_errors
            } else {
                &lifecycle.messages
            };
            shown.iter().cloned().map(Some).collect()
        } else {
            Vec::new()
        };
        drop(lifecycle);
        drop(config);
        batch(|| {
            self.status.set_if_changed(status);
            self.invalid.set_if_changed(status.valid == Some(false));
            self.errors.errors.set_if_changed(messages);
        });
    }
}

fn representative(inputs: &[Input]) -> Option<&Input> {
    let mut enabled = inputs.iter().filter(|input| input.snapshot.will_validate);
    let first = enabled.next();
    first
        .filter(|input| !input.snapshot.valid)
        .or_else(|| enabled.find(|input| !input.snapshot.valid))
        .or(first)
        .or_else(|| inputs.last())
}

fn native_message(input: &CheckableFormSnapshot) -> Option<String> {
    if !input.will_validate {
        return None;
    }
    input.custom_validity.clone().or_else(|| {
        input
            .value_missing
            .then(|| "Please check this box if you want to proceed.".to_owned())
    })
}

fn clear_custom(inputs: &[Input]) -> anyhow::Result<()> {
    for input in inputs {
        input.context.set_custom_validity("")?;
    }
    Ok(())
}
