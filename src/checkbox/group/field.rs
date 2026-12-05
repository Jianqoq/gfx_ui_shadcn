//! Base Field validity for CheckboxGroup. Successful entries remain owned by the individual inputs.
mod task;
use super::{CheckboxGroupContext, model::Model};
use crate::{
    bindings::Bindings,
    checkable::{CheckableContext, CheckableFormSnapshot},
    field::{FieldError, FieldErrorState},
    form::{Control, FieldSnapshot, FormContext, FormFieldValues, ValidationError, ValidationMode},
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    scene::event_ctx::EventCtx,
    var::{State, StateCell, batch},
};
use std::{cell::RefCell, rc::Rc};
pub use task::{
    CheckboxGroupAsyncValidator, CheckboxGroupValidationCompletion, CheckboxGroupValidationPolicy,
};
use task::{Commit, Task};

#[derive(Clone, Default)]
pub struct CheckboxGroupFieldState {
    pub disabled: StateCell<bool>,
    pub invalid: StateCell<bool>,
    /// Form errors for this field, replaced by each external update and cleared on value changes.
    pub errors: State<Vec<String>>,
}

pub type CheckboxGroupValidator = Rc<dyn Fn(&[String], &FormFieldValues) -> Option<Vec<String>>>;

pub struct CheckboxGroupFieldOptions<'a> {
    pub form: &'a FormContext,
    pub name: &'a str,
    pub state: &'a CheckboxGroupFieldState,
    pub mode: ValidationMode,
    pub validate: Option<CheckboxGroupValidator>,
}

pub struct CheckboxGroupFieldConfiguration<'a> {
    pub(super) field: CheckboxGroupFieldOptions<'a>,
    pub(super) policy: CheckboxGroupValidationPolicy,
}

impl<'a> CheckboxGroupFieldOptions<'a> {
    pub fn with_validation(
        self,
        policy: CheckboxGroupValidationPolicy,
    ) -> CheckboxGroupFieldConfiguration<'a> {
        CheckboxGroupFieldConfiguration {
            field: self,
            policy,
        }
    }
}

impl<'a> From<CheckboxGroupFieldOptions<'a>> for CheckboxGroupFieldConfiguration<'a> {
    fn from(field: CheckboxGroupFieldOptions<'a>) -> Self {
        field.with_validation(Default::default())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CheckboxGroupFieldStatus {
    pub disabled: bool,
    pub valid: Option<bool>,
    pub dirty: bool,
    pub touched: bool,
    pub filled: bool,
    pub focused: bool,
}

#[derive(Clone)]
pub struct CheckboxGroupFieldContext {
    pub status: StateCell<CheckboxGroupFieldStatus>,
    pub errors: FieldErrorState,
    group: CheckboxGroupContext,
}

impl CheckboxGroupFieldContext {
    /// Render Base-generated validation messages as authored children of the visual FieldError.
    pub fn configure_error(
        &self,
        ctx: &mut BuildContext,
        theme: &Theme,
        error: &mut FieldError,
    ) -> gfx_ui::errors::Result<()> {
        error.configure_messages(ctx, theme, &self.errors)?;
        Ok(self.set_error_target(Some(error.id()))?)
    }

    /// Use the root of the visual FieldError for the active descriptions on the checkboxes.
    pub fn set_error_target(&self, target: Option<ElementId>) -> anyhow::Result<()> {
        self.group
            .model()
            .ok_or_else(|| anyhow::anyhow!("CheckboxGroup has retired"))?
            .field()
            .error_target
            .set_if_changed(target);
        Ok(())
    }

    /// Report application form errors in the current UI event, with first-invalid focus
    /// after successful submission. The error source can also be bound directly for paint.
    pub fn apply_errors<E>(
        &self,
        event: &mut EventCtx<E>,
        errors: Vec<String>,
    ) -> anyhow::Result<()> {
        let model = self
            .group
            .model()
            .ok_or_else(|| anyhow::anyhow!("CheckboxGroup has retired"))?;
        let field = model.field();
        let config = field
            .configuration
            .borrow()
            .clone()
            .ok_or_else(|| anyhow::anyhow!("CheckboxGroup has no Field binding"))?;
        let target = {
            let ctx = event.build_context()?;
            model.validate(&ctx)?;
            // The group may have cleared a previous occurrence without changing the
            // application's source. An equal message from a later response is a new error.
            config.state.errors.set(errors);
            field.prepare(&model, &ctx)?;
            config.form.field_error_focus(&ctx)?
        };
        if let Some(target) = target {
            event.request_focus_with_visibility(target, true);
        }
        Ok(())
    }

    /// Identify the owning field when routing application messages among several groups.
    pub fn owns_validation(&self, completion: &CheckboxGroupValidationCompletion) -> bool {
        self.group
            .model()
            .is_some_and(|model| model.field().task.owns(completion))
    }

    /// Accept a current result from AppRunner::on_message. Publication happens during the
    /// next native preparation, after changes to selection or membership are reconciled.
    pub fn apply_validation(&self, completion: CheckboxGroupValidationCompletion) -> bool {
        self.group.model().is_some_and(|model| {
            if model.field().task.apply(completion) {
                model.redraw();
                true
            } else {
                false
            }
        })
    }

    pub fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        let model = self
            .group
            .model()
            .ok_or_else(|| anyhow::anyhow!("CheckboxGroup has retired"))?;
        model.validate(ctx)?;
        model.field().validate(&model, ctx)
    }
}

#[derive(Clone)]
struct Configuration {
    form: FormContext,
    state: CheckboxGroupFieldState,
    mode: ValidationMode,
    validate: Option<CheckboxGroupValidator>,
    policy: CheckboxGroupValidationPolicy,
}

impl Configuration {
    fn validate_on_change(&self) -> bool {
        self.mode == ValidationMode::OnChange
            || self.mode == ValidationMode::OnSubmit && self.form.submit_attempted()
    }
}

#[derive(Default)]
struct Lifecycle {
    initial: Option<Vec<String>>,
    value: Vec<String>,
    validity: Option<bool>,
    messages: Vec<String>,
    dirty: bool,
    marked_dirty: bool,
    touched: bool,
    focused: Option<ElementId>,
    external_revision: Option<u64>,
    external_errors: Vec<String>,
}

#[derive(Default)]
pub(in crate::checkbox) struct Field {
    configuration: RefCell<Option<Rc<Configuration>>>,
    lifecycle: RefCell<Lifecycle>,
    task: Task,
    name: State<Option<String>>,
    bindings: Bindings,
    invalid: StateCell<bool>,
    status: StateCell<CheckboxGroupFieldStatus>,
    errors: FieldErrorState,
    pub error_target: StateCell<Option<ElementId>>,
}

pub(super) struct Input {
    pub owner: ElementId,
    pub parent: bool,
    pub context: CheckableContext,
    pub snapshot: CheckableFormSnapshot,
}

impl Field {
    pub(super) fn configure(
        &self,
        model: &Model,
        values: &[String],
        options: Option<CheckboxGroupFieldConfiguration<'_>>,
    ) {
        self.task.cancel();
        self.bindings.clear();
        let name = options
            .as_ref()
            .map(|options| options.field.name.to_owned());
        let config = options.map(|options| {
            let CheckboxGroupFieldConfiguration { field, policy } = options;
            Rc::new(Configuration {
                form: field.form.clone(),
                state: field.state.clone(),
                mode: field.mode,
                validate: field.validate,
                policy,
            })
        });
        self.configuration.replace(config.clone());
        {
            let mut lifecycle = self.lifecycle.borrow_mut();
            if let Some(config) = config.as_ref() {
                lifecycle.initial.get_or_insert_with(|| values.to_vec());
                lifecycle.value = values.to_vec();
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
            let context = model.context();
            self.bindings.watch(&config.state.invalid, move |_| {
                if let Some(model) = context.model() {
                    model.redraw();
                }
            });
            let context = model.context();
            let watch = config.state.errors.watch(move || {
                if let Some(model) = context.model() {
                    model.redraw();
                }
            });
            self.bindings.on_retire(move || drop(watch));
        }
    }

    pub fn retire(&self) {
        self.task.cancel();
        self.bindings.clear();
        self.configuration.take();
    }

    pub(super) fn prepare_configuration(
        &self,
        ctx: &mut BuildContext,
        owner: ElementId,
        model: &Model,
        policy: &CheckboxGroupValidationPolicy,
    ) -> anyhow::Result<()> {
        policy.check()?;
        if !policy.debounce.is_zero() {
            self.task.install_timer(ctx, owner, model.context())?;
        }
        Ok(())
    }

    pub(super) fn deadline_reached(&self) {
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

    pub fn context(&self, group: CheckboxGroupContext) -> CheckboxGroupFieldContext {
        CheckboxGroupFieldContext {
            status: self.status.clone(),
            errors: self.errors.clone(),
            group,
        }
    }

    pub fn control(&self, ctx: &BuildContext, group: CheckboxGroupContext) -> Control {
        let read = group.clone();
        let values = group.clone();
        Control::new(ctx, move |_| {
            let Some(model) = read.model() else {
                return Ok(FieldSnapshot::default());
            };
            let field = model.field();
            let error = (field.status.get_val().valid == Some(false)).then(|| {
                ValidationError::Custom(
                    field
                        .errors
                        .errors
                        .get_ref()
                        .iter()
                        .filter_map(Option::as_deref)
                        .collect::<Vec<_>>()
                        .join("\n"),
                )
            });
            Ok(FieldSnapshot {
                error,
                focus_target: model.field_focus_target(),
                ..Default::default()
            })
        })
        .with_validation(
            move || {
                let model = values.model()?;
                let name = model.field().name.get_ref().clone()?;
                if name.is_empty() || model.disabled().get_val() {
                    return None;
                }
                Some((name, Rc::new(values.values().ok()?)))
            },
            move |ctx, values| {
                if let Some(model) = group.model() {
                    model.field().commit(&model, ctx, values, true, false)?;
                }
                Ok(())
            },
        )
    }

    pub(super) fn prepare(&self, model: &Model, ctx: &BuildContext) -> anyhow::Result<()> {
        let Some(config) = self.configuration.borrow().clone() else {
            return Ok(());
        };
        let changed = {
            let active = model.snapshot().get_ref();
            let mut lifecycle = self.lifecycle.borrow_mut();
            let revision = config.state.errors.revision();
            if lifecycle.external_revision != Some(revision) {
                lifecycle.external_revision = Some(revision);
                lifecycle.external_errors = config.state.errors.get_ref().clone();
            }
            if active.values == lifecycle.value {
                false
            } else {
                lifecycle.value.clone_from(&active.values);
                lifecycle.external_errors.clear();
                lifecycle.dirty = lifecycle.initial.as_ref() != Some(&active.values);
                lifecycle.marked_dirty |= lifecycle.dirty;
                true
            }
        };
        if changed && config.validate_on_change() && !config.policy.debounce.is_zero() {
            self.task.defer(config.policy.debounce)?;
            self.publish(model);
        } else if changed || self.task.due() {
            let values = config.form.field_values(ctx)?;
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

    pub fn focus(&self, model: &Model, id: ElementId) {
        if self.configuration.borrow().is_some() {
            self.lifecycle.borrow_mut().focused = Some(id);
            self.publish(model);
        }
    }

    pub fn blur(&self, model: &Model, ctx: &BuildContext, id: ElementId) -> anyhow::Result<()> {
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
            self.commit(model, ctx, &config.form.field_values(ctx)?, false, false)?;
        } else {
            self.publish(model);
        }
        Ok(())
    }

    fn validate(&self, model: &Model, ctx: &BuildContext) -> anyhow::Result<()> {
        let Some(config) = self.configuration.borrow().clone() else {
            return Ok(());
        };
        self.commit(model, ctx, &config.form.field_values(ctx)?, true, false)
    }

    fn commit(
        &self,
        model: &Model,
        ctx: &BuildContext,
        values: &FormFieldValues,
        force: bool,
        change: bool,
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
        let on_change = config.validate_on_change();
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
            if current.custom_validity.is_some() {
                self.publish(model);
                return Ok(());
            }
        }

        let valid = current.custom_validity.is_none() && (!current.value_missing || !marked_dirty);
        let message = native_message(current);
        if message.is_some() && !on_change {
            self.finish(model, valid, message.into_iter().collect());
            return Ok(());
        }

        let selection = model.snapshot().get_ref().values.clone();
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
            .and_then(|validate| validate(&selection, values));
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
        model: &Model,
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

    fn finish(&self, model: &Model, valid: bool, messages: Vec<String>) {
        {
            let mut lifecycle = self.lifecycle.borrow_mut();
            lifecycle.validity = Some(valid);
            lifecycle.messages = messages;
        }
        self.publish(model);
    }

    fn publish(&self, model: &Model) {
        let focused = self.lifecycle.borrow().focused;
        let all = model.snapshot().get_ref();
        let config = self.configuration.borrow();
        let lifecycle = self.lifecycle.borrow();
        let external = !lifecycle.external_errors.is_empty();
        let valid = match config.as_ref() {
            None => None,
            Some(_) if all.disabled => None,
            Some(config) if config.state.invalid.get_val() || external => Some(false),
            Some(_) => lifecycle.validity,
        };
        let status = CheckboxGroupFieldStatus {
            disabled: all.disabled,
            valid,
            dirty: lifecycle.dirty,
            touched: lifecycle.touched,
            filled: !all.values.is_empty(),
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
        drop(all);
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
