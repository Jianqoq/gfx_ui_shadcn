//! Text adapters preserve sanitization, validity and physical window ownership.
use super::*;
use gfx_ui_shadcn::textarea::{Textarea, TextareaEvents, TextareaProps, TextareaState};
#[component(hierarchy:root {form {input textarea}})]
struct TextCase {
    #[child]
    root: DynChildren,
    #[child]
    form: Form,
    #[child]
    input: Input,
    #[child]
    textarea: Textarea,
}
#[test]
fn text_adapters_preserve_distinct_single_and_multiline_values_and_required_rules() {
    with_build_context(|ctx| {
        let mut case = TextCase::build(ctx).unwrap();
        let theme = Theme::default();
        let input = InputState::new("a\r\nb");
        let textarea = TextareaState::new("a\r\nb\rc");
        case.input
            .configure(
                ctx,
                &theme,
                &input,
                InputProps {
                    accessible_name: "Note",
                    ..Default::default()
                },
                InputEvents::default(),
            )
            .unwrap();
        case.textarea
            .configure(
                ctx,
                &theme,
                &textarea,
                TextareaProps {
                    accessible_name: "Details",
                    ..Default::default()
                },
                TextareaEvents::default(),
            )
            .unwrap();
        let owner = case.form.context();
        owner
            .bind(ctx, case.input.as_ref(), FieldProps { name: Some("note") })
            .unwrap();
        owner
            .bind(
                ctx,
                case.textarea.as_ref(),
                FieldProps {
                    name: Some("details"),
                },
            )
            .unwrap();
        assert_eq!(
            owner.data(ctx).unwrap().entries,
            [
                ("note".into(), "ab".into()),
                ("details".into(), "a\nb\nc".into())
            ]
        );
        textarea.required.set(true);
        textarea.value.set(String::new());
        assert!(!owner.check_validity(ctx).unwrap());
        textarea.read_only.set(true);
        assert!(owner.check_validity(ctx).unwrap());
        textarea.read_only.set(false);
        textarea.disabled.set(true);
        assert!(owner.check_validity(ctx).unwrap());
        assert_eq!(
            owner.data(ctx).unwrap().entries,
            [("note".into(), "ab".into())]
        );
    });
}
#[test]
fn unconfigured_inputs_are_rejected_without_stealing_the_old_binding() {
    with_build_context(|ctx| {
        let case = setup(ctx);
        let owner = case.main.context();
        owner
            .bind(
                ctx,
                case.first.as_ref(),
                FieldProps {
                    name: Some("original"),
                },
            )
            .unwrap();
        let input = Input::build(ctx).unwrap();
        assert!(
            owner
                .bind(
                    ctx,
                    input.as_ref(),
                    FieldProps {
                        name: Some("missing")
                    }
                )
                .is_err()
        );
        assert_eq!(
            owner.data(ctx).unwrap().entries,
            [("original".into(), "first".into())]
        );
        // A custom error without a focus target must remain invalid.
        let reader = gfx_ui_shadcn::form::Control::new(ctx, |_| {
            Ok(gfx_ui_shadcn::form::FieldSnapshot {
                error: Some(gfx_ui_shadcn::form::ValidationError::Custom(
                    "Missing details".into(),
                )),
                ..Default::default()
            })
        });
        owner
            .bind_control(ctx, case.second.as_ref(), FieldProps::default(), reader)
            .unwrap();
        assert!(!owner.check_validity(ctx).unwrap());
    });
}
#[test]
fn foreign_reconfiguration_cannot_replace_a_form_controls_retained_editor() {
    with_build_context(|ctx| {
        let mut case = setup(ctx);
        let owner = case.main.context();
        owner
            .bind(ctx, case.first.as_ref(), FieldProps { name: Some("note") })
            .unwrap();
        with_build_context(|foreign| {
            let result = case.first.configure(
                foreign,
                &Theme::default(),
                &InputState::new("foreign"),
                InputProps {
                    accessible_name: "Foreign",
                    ..Default::default()
                },
                InputEvents::default(),
            );
            assert!(
                result.is_err(),
                "foreign reconfiguration must fail before retiring the retained editor"
            );
        });
        assert_eq!(
            owner.data(ctx).unwrap().entries,
            [("note".into(), "first".into())]
        );
    });
}
