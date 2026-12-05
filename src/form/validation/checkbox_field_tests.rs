use crate::{
    checkable::CheckableState,
    checkbox::{Checkbox, CheckboxFieldOptions, CheckboxFieldState, CheckboxValidationPolicy},
    form::{FieldProps, Form, ValidationMode},
    theme::Theme,
};
use gfx_ui::{build::Widget, macros::component, testing::with_build_context};

#[component(hierarchy:form {checkbox})]
struct Scene {
    #[child]
    form: Form,
    #[child]
    checkbox: Checkbox,
}

#[test]
fn a_standalone_field_separates_current_boolean_values_from_native_form_data() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        let theme = Theme::default();
        let checkbox = scene.checkbox.as_mut();
        let input = CheckableState::default();
        input.required.set(true);
        input.value.set("allow".into());
        input.unchecked_value.set(Some("deny".into()));
        let field = CheckboxFieldState::default();
        let form = scene.form.context();
        checkbox
            .configure(ctx, &theme, &input, Default::default(), Default::default())
            .unwrap();
        form.bind(
            ctx,
            checkbox,
            FieldProps {
                name: Some("author"),
            },
        )
        .unwrap();

        checkbox
            .configure_validated(
                ctx,
                &theme,
                &input,
                Default::default(),
                CheckboxFieldOptions {
                    name: Some("consent"),
                    state: &field,
                    mode: ValidationMode::OnSubmit,
                    validate: None,
                },
                Default::default(),
            )
            .unwrap();
        checkbox.before_compute_layout(ctx, true).unwrap();
        let field_context = checkbox.field_context().unwrap();
        assert_eq!(form.field_values(ctx).unwrap().get("consent"), Some(&false));
        assert_eq!(form.field_values(ctx).unwrap().get::<bool>("author"), None);
        assert_eq!(form.data(ctx).unwrap().get("consent"), Some("deny"));
        assert_eq!(form.submit_in(ctx).unwrap(), (false, Some(checkbox.id())));
        assert_eq!(field_context.status.get_val().valid, Some(false));

        input.checked.set(true);
        checkbox.before_compute_layout(ctx, true).unwrap();
        assert_eq!(form.field_values(ctx).unwrap().get("consent"), Some(&true));
        assert_eq!(form.data(ctx).unwrap().get("consent"), Some("allow"));
        assert_eq!(form.submit_in(ctx).unwrap(), (true, None));

        field.disabled.set(true);
        checkbox.before_compute_layout(ctx, true).unwrap();
        assert!(checkbox.context().snapshot().unwrap().disabled);
        assert_eq!(form.field_values(ctx).unwrap().get::<bool>("consent"), None);
        assert!(form.data(ctx).unwrap().entries.is_empty());
        assert_eq!(form.submit_in(ctx).unwrap(), (true, None));
        field.disabled.set(false);

        checkbox
            .configure(ctx, &theme, &input, Default::default(), Default::default())
            .unwrap();
        assert!(field_context.validate(ctx).is_err());
        assert_eq!(form.field_values(ctx).unwrap().get::<bool>("consent"), None);
        assert_eq!(form.data(ctx).unwrap().get("author"), Some("allow"));
    });
}

#[test]
fn a_field_inherits_the_input_name_but_an_unnamed_field_still_validates() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        let form = scene.form.context();
        let theme = Theme::default();
        let checkbox = scene.checkbox.as_mut();
        let input = CheckableState::default();
        let state = CheckboxFieldState::default();
        let calls = std::rc::Rc::new(std::cell::Cell::new(0));
        let seen = calls.clone();
        checkbox
            .configure_validated(
                ctx,
                &theme,
                &input,
                Default::default(),
                CheckboxFieldOptions {
                    name: None,
                    state: &state,
                    mode: ValidationMode::OnSubmit,
                    validate: Some(std::rc::Rc::new(move |value, _| {
                        assert!(!value);
                        seen.set(seen.get() + 1);
                        Some(vec!["Choose this option".into()])
                    })),
                },
                Default::default(),
            )
            .unwrap();
        form.bind(
            ctx,
            checkbox,
            FieldProps {
                name: Some("opt-in"),
            },
        )
        .unwrap();
        assert_eq!(form.field_values(ctx).unwrap().get("opt-in"), Some(&false));

        form.bind(ctx, checkbox, FieldProps::default()).unwrap();
        assert_eq!(form.field_values(ctx).unwrap().get::<bool>("opt-in"), None);
        assert_eq!(form.submit_in(ctx).unwrap(), (false, Some(checkbox.id())));
        assert_eq!(calls.get(), 1);
        assert!(form.data(ctx).unwrap().entries.is_empty());
    });
}

#[test]
fn a_standalone_field_keeps_raw_native_validity_while_a_submit_validator_is_pending() {
    use crate::checkbox::{CheckboxAsyncValidator, CheckboxValidationCompletion};
    use gfx_ui::{lib::tokio, testing::with_message_bus, utils::async_executor::AsyncExecutor};
    use std::time::Duration;

    with_message_bus::<CheckboxValidationCompletion, _>(|sender, receiver| {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let executor = AsyncExecutor::new(runtime.handle().clone(), sender.clone());
        with_build_context(|ctx| {
            let mut scene = Scene::build(ctx).unwrap();
            let form = scene.form.context();
            let theme = Theme::default();
            let input = CheckableState::default();
            input.required.set(true);
            let state = CheckboxFieldState::default();
            let checkbox = scene.checkbox.as_mut();
            checkbox
                .configure_validated(
                    ctx,
                    &theme,
                    &input,
                    Default::default(),
                    CheckboxFieldOptions {
                        name: Some("consent"),
                        state: &state,
                        mode: ValidationMode::OnSubmit,
                        validate: None,
                    }
                    .with_validation(CheckboxValidationPolicy {
                        asynchronous: Some(CheckboxAsyncValidator::new(
                            &executor,
                            |checked, values, _| {
                                assert!(!checked);
                                assert_eq!(values.get("consent"), Some(&false));
                                async { Ok(Some(vec!["Consent required".into()])) }
                            },
                        )),
                        ..Default::default()
                    }),
                    Default::default(),
                )
                .unwrap();
            form.bind(ctx, checkbox, FieldProps::default()).unwrap();
            let field = checkbox.field_context().unwrap();
            assert_eq!(form.submit_in(ctx).unwrap(), (true, None));
            assert!(!form.check_validity(ctx).unwrap());
            let completion = runtime.block_on(async {
                tokio::time::timeout(Duration::from_secs(2), async {
                    loop {
                        if let Ok(value) = receiver.try_recv::<CheckboxValidationCompletion>() {
                            break value;
                        }
                        tokio::time::sleep(Duration::from_millis(1)).await;
                    }
                })
                .await
                .unwrap()
            });
            assert!(field.owns_validation(&completion));
            assert!(field.apply_validation(completion));
            checkbox.before_compute_layout(ctx, true).unwrap();
            assert_eq!(field.status.get_val().valid, Some(false));
            assert_eq!(
                checkbox
                    .context()
                    .form_snapshot(None)
                    .unwrap()
                    .custom_validity
                    .as_deref(),
                Some("Consent required")
            );
            assert_eq!(form.submit_in(ctx).unwrap(), (false, Some(checkbox.id())));
            ctx.remove(checkbox.id()).unwrap();
            assert!(field.validate(ctx).is_err());
        });
    });
}
