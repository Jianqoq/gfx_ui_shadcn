//! Form adapters read actual registered checked radios and survive serializer reentrancy.
use gfx_ui_shadcn::{
    form::{FieldProps, Form, FormEvents, FormProps},
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::DynChildren,
        macros::component,
        testing::{semantic_snapshot, with_build_context},
    },
    radio_group::*,
    theme::Theme,
};
#[component(hierarchy:root {form {group {cash margin}}})]
struct Case {
    #[child]
    root: DynChildren,
    #[child]
    form: Form,
    #[child]
    group: RadioGroup,
    #[child]
    cash: RadioGroupItem,
    #[child]
    margin: RadioGroupItem,
}
fn setup(
    ctx: &mut BuildContext,
    state: &RadioGroupState<String>,
    cash: &RadioGroupItemState,
) -> Box<Case> {
    let mut case = Case::build(ctx).unwrap();
    let theme = Theme::default();
    case.form
        .configure(ctx, FormProps::default(), FormEvents::default())
        .unwrap();
    case.group
        .configure(
            ctx,
            &theme,
            state,
            RadioGroupProps::default(),
            RadioGroupEvents::default(),
        )
        .unwrap();
    let owner = case.group.context();
    case.cash
        .configure(
            ctx,
            &theme,
            cash,
            RadioGroupItemProps {
                group: Some(&owner),
                ..RadioGroupItemProps::new("cash".into())
            },
        )
        .unwrap();
    case.margin
        .configure(
            ctx,
            &theme,
            &RadioGroupItemState::default(),
            RadioGroupItemProps {
                group: Some(&owner),
                ..RadioGroupItemProps::new("margin".into())
            },
        )
        .unwrap();
    semantic_snapshot(case.as_mut(), ctx, (300., 300.)).unwrap();
    case
}
#[test]
fn readonly_radios_are_barred_from_validation_and_disabled_checked_items_are_not_submitted() {
    with_build_context(|ctx| {
        let state = RadioGroupState::new(None);
        state.required.set(true);
        state.read_only.set(true);
        let own = RadioGroupItemState::default();
        let case = setup(ctx, &state, &own);
        let owner = case.form.context();
        owner
            .bind(
                ctx,
                case.group.as_ref(),
                FieldProps {
                    name: Some("account"),
                },
            )
            .unwrap();
        assert!(owner.check_validity(ctx).unwrap());
        state.read_only.set(false);
        assert!(!owner.check_validity(ctx).unwrap());
        state.value.set(Some("unregistered".into()));
        assert!(owner.data(ctx).unwrap().entries.is_empty());
        assert!(!owner.check_validity(ctx).unwrap());
        state.value.set(Some("cash".into()));
        assert_eq!(
            owner.data(ctx).unwrap().entries,
            [("account".into(), "cash".into())]
        );
        assert!(owner.check_validity(ctx).unwrap());
        own.disabled.set(true);
        assert!(owner.data(ctx).unwrap().entries.is_empty());
        assert!(owner.check_validity(ctx).unwrap());
        state.value.set(None);
        assert!(!owner.check_validity(ctx).unwrap());
        state.disabled.set(true);
        assert!(owner.check_validity(ctx).unwrap());
    });
}
#[test]
fn a_serializer_cannot_return_an_entry_after_disabling_its_group() {
    with_build_context(|ctx| {
        let state = RadioGroupState::new(Some("cash".into()));
        let case = setup(ctx, &state, &RadioGroupItemState::default());
        let disabled = state.disabled.clone();
        let control = case
            .group
            .form_control_with(ctx, move |value| {
                disabled.set(true);
                value.clone()
            })
            .unwrap();
        let owner = case.form.context();
        owner
            .bind_control(
                ctx,
                case.group.as_ref(),
                FieldProps {
                    name: Some("account"),
                },
                control,
            )
            .unwrap();
        // Root cause: entries were built from disabled flags read before the user serializer.
        assert!(owner.data(ctx).unwrap().entries.is_empty());
    });
}
