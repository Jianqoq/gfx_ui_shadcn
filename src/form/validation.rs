//! Logical field values and validation use one registration per field, independently of FormData.
use super::ValidationError;
use gfx_ui::build::BuildContext;
use std::{any::Any, collections::BTreeMap, rc::Rc};

/// Timing of validation driven by a native Base field.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ValidationMode {
    #[default]
    OnSubmit,
    OnBlur,
    OnChange,
}

/// Named logical values such as a standalone checkbox bool or an ordered group selection.
#[derive(Clone, Default)]
pub struct FormFieldValues(BTreeMap<String, Rc<dyn Any>>);

impl FormFieldValues {
    pub fn get<T: 'static>(&self, name: &str) -> Option<&T> {
        self.0.get(name)?.downcast_ref()
    }

    pub(super) fn insert(&mut self, name: String, value: Rc<dyn Any>) {
        self.0.insert(name, value);
    }
}

pub(super) type Value = Option<(Option<String>, Rc<dyn Any>)>;
type Read = Rc<dyn Fn(Option<&str>) -> Value>;
/// Outer absence delegates to native input constraints. Inner absence is a valid logical field.
pub(super) type SubmitValidity = Rc<dyn Fn() -> Option<Option<ValidationError>>>;
type Commit = Rc<dyn Fn(&BuildContext, &FormFieldValues) -> anyhow::Result<()>>;

#[derive(Clone)]
pub(super) struct Registration {
    pub(super) value: Read,
    pub(super) commit: Commit,
    pub(super) submission: Option<SubmitValidity>,
}

impl Registration {
    pub fn new(
        value: impl Fn(Option<&str>) -> Value + 'static,
        commit: impl Fn(&BuildContext, &FormFieldValues) -> anyhow::Result<()> + 'static,
        submission: Option<SubmitValidity>,
    ) -> Self {
        Self {
            value: Rc::new(value),
            commit: Rc::new(commit),
            submission,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        checkable::CheckableState,
        checkbox::{
            Checkbox, CheckboxGroup, CheckboxGroupAsyncValidator, CheckboxGroupFieldOptions,
            CheckboxGroupFieldState, CheckboxGroupMember, CheckboxGroupState,
            CheckboxGroupValidationCompletion, CheckboxGroupValidationPolicy,
        },
        form::{FieldProps, Form},
        theme::Theme,
    };
    use gfx_ui::{
        build::Widget,
        lib::tokio,
        macros::component,
        testing::{with_build_context, with_message_bus},
        utils::async_executor::AsyncExecutor,
    };
    use std::future::pending;

    #[component(hierarchy:form {group {member} outside})]
    struct Scene {
        #[child]
        form: Form,
        #[child]
        group: CheckboxGroup,
        #[child]
        member: Checkbox,
        #[child]
        outside: Checkbox,
    }

    #[test]
    fn pending_logical_validation_owns_submission_only_for_its_registered_inputs() {
        with_message_bus::<CheckboxGroupValidationCompletion, _>(|sender, _| {
            let runtime = tokio::runtime::Runtime::new().unwrap();
            let executor = AsyncExecutor::new(runtime.handle().clone(), sender.clone());
            with_build_context(|ctx| {
                let mut scene = Scene::build(ctx).unwrap();
                let form = scene.form.context();
                let latest = Rc::new(std::cell::RefCell::new(None));
                let token = latest.clone();
                let validator = CheckboxGroupAsyncValidator::new(&executor, move |_, _, cancel| {
                    token.replace(Some(cancel));
                    pending()
                });
                scene
                    .group
                    .configure_validated(
                        ctx,
                        &CheckboxGroupState::default(),
                        "Alerts",
                        Default::default(),
                        CheckboxGroupFieldOptions {
                            form: &form,
                            name: "alerts",
                            state: &CheckboxGroupFieldState::default(),
                            mode: ValidationMode::OnSubmit,
                            validate: None,
                        }
                        .with_validation(CheckboxGroupValidationPolicy {
                            asynchronous: Some(validator),
                            ..Default::default()
                        }),
                    )
                    .unwrap();
                let group = scene.group.context();
                let grouped = CheckableState::default();
                grouped.value.set("enabled".into());
                grouped.required.set(true);
                let theme = Theme::default();
                scene
                    .member
                    .configure_grouped(
                        ctx,
                        &theme,
                        &grouped,
                        Default::default(),
                        CheckboxGroupMember::Item(&group),
                        Default::default(),
                    )
                    .unwrap();
                form.bind(ctx, scene.member.as_ref(), FieldProps::default())
                    .unwrap();

                assert!(
                    !form.check_validity(ctx).unwrap(),
                    "raw validity still sees the required input"
                );
                assert_eq!(form.submit_in(ctx).unwrap(), (true, None));

                let outside = CheckableState::default();
                outside.required.set(true);
                scene
                    .outside
                    .configure(
                        ctx,
                        &theme,
                        &outside,
                        Default::default(),
                        Default::default(),
                    )
                    .unwrap();
                form.bind(ctx, scene.outside.as_ref(), FieldProps::default())
                    .unwrap();
                assert_eq!(
                    form.submit_in(ctx).unwrap(),
                    (false, Some(scene.outside.id()))
                );
                let token = latest.borrow().clone().unwrap();
                assert!(!token.is_cancelled());
                ctx.remove(scene.group.id()).unwrap();
                assert!(
                    token.is_cancelled(),
                    "removing the native view cancels its current validation"
                );
            });
        });
    }
}

#[cfg(test)]
mod checkbox_field_tests;
