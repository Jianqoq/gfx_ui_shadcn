//! Base Field validity for CheckboxGroup. Successful entries remain owned by the individual inputs.
use super::super::field::{self, Configuration, Owner};
use super::{CheckboxGroupContext, model::Model};
use crate::{
    field::{FieldError, FieldErrorState},
    form::{Control, FieldSnapshot, FormContext, ValidationMode},
    theme::Theme,
};
pub use field::{
    CheckboxFieldState as CheckboxGroupFieldState, CheckboxFieldStatus as CheckboxGroupFieldStatus,
    CheckboxValidationCompletion as CheckboxGroupValidationCompletion,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    scene::event_ctx::EventCtx,
    var::StateCell,
};
use std::rc::Rc;

pub type CheckboxGroupAsyncValidator = field::CheckboxFieldAsyncValidator<[String]>;
pub type CheckboxGroupValidationPolicy = field::CheckboxFieldValidationPolicy<[String]>;
pub type CheckboxGroupValidator = field::Validator<[String]>;
pub(in crate::checkbox) type Field = field::Field<Vec<String>, [String]>;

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
            .configuration()
            .ok_or_else(|| anyhow::anyhow!("CheckboxGroup has no Field binding"))?;
        let target = {
            let ctx = event.build_context()?;
            model.validate(&ctx)?;
            // The group may have cleared a previous occurrence without changing the
            // application's source. An equal message from a later response is a new error.
            config.state.errors.set(errors);
            field.prepare(&model, &ctx)?;
            config.form(&model).unwrap().field_error_focus(&ctx)?
        };
        if let Some((target, visible)) = target {
            event.request_focus_with_visibility(target, visible);
        }
        Ok(())
    }

    /// Identify the owning field when routing application messages among several groups.
    pub fn owns_validation(&self, completion: &CheckboxGroupValidationCompletion) -> bool {
        self.group
            .model()
            .is_some_and(|model| model.field().owns(completion))
    }

    /// Accept a current result from AppRunner::on_message. Publication happens during the
    /// next native preparation, after changes to selection or membership are reconciled.
    pub fn apply_validation(&self, completion: CheckboxGroupValidationCompletion) -> bool {
        self.group.model().is_some_and(|model| {
            if model.field().complete(completion) {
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

impl Owner<Vec<String>> for Model {
    fn with_value<R>(&self, read: impl FnOnce(&Vec<String>) -> R) -> R {
        read(&self.snapshot().get_ref().values)
    }

    fn field_disabled(&self) -> bool {
        self.disabled().get_val()
    }

    fn field_inputs(&self, ctx: &BuildContext) -> anyhow::Result<Vec<field::Input>> {
        self.field_inputs(ctx)
    }
}

impl Field {
    pub(super) fn configure_group(
        &self,
        model: &Model,
        values: Vec<String>,
        options: Option<CheckboxGroupFieldConfiguration<'_>>,
    ) {
        let name = options
            .as_ref()
            .map(|options| options.field.name.to_owned());
        let config = options.map(|options| {
            let CheckboxGroupFieldConfiguration { field, policy } = options;
            Configuration {
                form: Some(field.form.clone()),
                state: field.state.clone(),
                mode: field.mode,
                validate: field.validate,
                policy,
            }
        });
        let context = model.context();
        self.configure(&values, name, config, move || {
            if let Some(model) = context.model() {
                model.redraw();
            }
        });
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
            let error = field.error();
            Ok(FieldSnapshot {
                error,
                focus_target: model.field_focus_target(),
                ..Default::default()
            })
        })
        .with_validation(
            move |_| {
                let model = values.model()?;
                let name = model.field().name().get_ref().clone()?;
                if name.is_empty() || model.disabled().get_val() {
                    return None;
                }
                Some((Some(name), Rc::new(values.values().ok()?)))
            },
            move |ctx, values| {
                if let Some(model) = group.model() {
                    model.field().commit(&model, ctx, values, true, false)?;
                }
                Ok(())
            },
            None,
        )
    }
}
