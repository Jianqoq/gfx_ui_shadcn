//! Failed form candidates must not introduce unconfigured native input readers.
use gfx_ui_shadcn::{
    checkable::CheckableState,
    checkbox::{Checkbox, CheckboxProps},
    form::{FieldProps, Form},
    gfx_ui::{build::Widget, testing::with_build_context},
    switch::Switch,
    theme::Theme,
};
#[test]
fn unconfigured_checkables_are_rejected_without_changing_existing_form_data() {
    with_build_context(|ctx| {
        let form = Form::build(ctx).unwrap();
        form.configure(ctx, Default::default(), Default::default())
            .unwrap();
        let owner = form.context();
        let mut live = Checkbox::build(ctx).unwrap();
        live.configure(
            ctx,
            &Theme::default(),
            &CheckableState::new(true),
            CheckboxProps {
                accessible_name: "Live",
                ..Default::default()
            },
            Default::default(),
        )
        .unwrap();
        owner
            .bind(
                ctx,
                live.as_ref(),
                FieldProps {
                    name: Some("original"),
                },
            )
            .unwrap();
        let before = owner.data(ctx).unwrap();
        let checkbox = Checkbox::build(ctx).unwrap();
        assert!(
            owner
                .bind(
                    ctx,
                    checkbox.as_ref(),
                    FieldProps {
                        name: Some("missing-checkbox")
                    }
                )
                .is_err(),
            "An unconfigured Checkbox cannot provide a committed native form reader"
        );
        let switch = Switch::build(ctx).unwrap();
        assert!(
            owner
                .bind(
                    ctx,
                    switch.as_ref(),
                    FieldProps {
                        name: Some("missing-switch")
                    }
                )
                .is_err(),
            "An unconfigured Switch cannot provide a committed native form reader"
        );
        assert_eq!(owner.data(ctx).unwrap(), before);
    });
}
