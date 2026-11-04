//! Real Checkbox/Switch wrappers participate in Form and retain native input state independently.
#[path = "support/context.rs"]
mod font_context;
#[path = "support/frames.rs"]
mod frames;
use font_context::with_fonts as with_build_context;
use gfx_ui_shadcn::{
    checkable::{CheckableContext, CheckableState},
    checkbox::{Checkbox, CheckboxProps},
    field::{FieldSet, FieldTextProps, GroupKind, LegendVariant},
    form::{FieldProps, Form},
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::Rect,
        macros::component,
        var::StateCell,
    },
    switch::{Switch, SwitchProps},
    theme::Theme,
};
use std::{cell::RefCell, rc::Rc};
#[component(hierarchy:root {form checkbox switch})]
struct Host {
    #[child]
    root: Rect,
    #[child]
    form: Form,
    #[child]
    checkbox: Checkbox,
    #[child]
    switch: Switch,
}
#[component(hierarchy:root {form set})]
struct ScopedHost {
    #[child]
    root: Rect,
    #[child]
    form: Form,
    #[child]
    set: FieldSet,
}
fn configure(
    host: &mut Host,
    ctx: &mut BuildContext,
    first: &CheckableState,
    second: &CheckableState,
) {
    host.form
        .configure(ctx, Default::default(), Default::default())
        .unwrap();
    host.checkbox
        .configure(
            ctx,
            &Theme::default(),
            first,
            CheckboxProps {
                accessible_name: "Agreement",
                ..Default::default()
            },
            Default::default(),
        )
        .unwrap();
    host.switch
        .configure(
            ctx,
            &Theme::default(),
            second,
            SwitchProps {
                accessible_name: "Notifications",
                ..Default::default()
            },
            Default::default(),
        )
        .unwrap();
    let owner = host.form.context();
    owner
        .bind(
            ctx,
            host.checkbox.as_ref(),
            FieldProps {
                name: Some("agreement"),
            },
        )
        .unwrap();
    owner
        .bind(
            ctx,
            host.switch.as_ref(),
            FieldProps {
                name: Some("notifications"),
            },
        )
        .unwrap();
}
#[test]
fn real_wrappers_publish_live_root_semantics_and_native_form_entries() {
    with_build_context(|ctx| {
        let first = CheckableState::new(false);
        first.required.set(true);
        first.unchecked_value.set(Some("no".into()));
        let second = CheckableState::new(true);
        second.value.set("enabled".into());
        let mut host = Host::build(ctx).unwrap();
        configure(&mut host, ctx, &first, &second);
        let snapshot = frames::idle(host.as_mut(), ctx, (400., 240.)).unwrap();
        let checkbox = snapshot
            .nodes
            .iter()
            .find(|n| n.name.as_deref() == Some("Agreement"))
            .unwrap();
        assert_eq!(checkbox.checked, Some(false));
        assert_eq!(checkbox.required, Some(true));
        let owner = host.form.context();
        assert_eq!(
            owner.data(ctx).unwrap().entries,
            [
                ("agreement".into(), "no".into()),
                ("notifications".into(), "enabled".into())
            ]
        );
        assert!(!owner.check_validity(ctx).unwrap());
        first.read_only.set(true);
        assert!(
            !owner.check_validity(ctx).unwrap(),
            "Read-only checkbox does not bar required validation"
        );
        first.checked.set(true);
        assert!(owner.check_validity(ctx).unwrap());
        assert_eq!(
            owner.data(ctx).unwrap().entries,
            [
                ("agreement".into(), "on".into()),
                ("notifications".into(), "enabled".into())
            ]
        );
        first.disabled.set(true);
        assert_eq!(
            owner.data(ctx).unwrap().entries,
            [("notifications".into(), "enabled".into())]
        );
        assert!(host.checkbox.context().snapshot().unwrap().disabled);
    });
}
#[test]
fn actual_form_reader_follows_reconfiguration_and_native_reset_without_changing_root_checked() {
    with_build_context(|ctx| {
        let first = CheckableState::new(true);
        first.unchecked_value.set(Some("off".into()));
        let second = CheckableState::new(false);
        let mut host = Host::build(ctx).unwrap();
        configure(&mut host, ctx, &first, &second);
        let owner = host.form.context();
        first.checked.set(false);
        host.checkbox.context().reset_input().unwrap();
        assert!(!host.checkbox.context().snapshot().unwrap().checked);
        assert_eq!(
            owner.data(ctx).unwrap().entries,
            [
                ("agreement".into(), "off".into()),
                ("agreement".into(), "on".into())
            ]
        );
        let replacement = CheckableState::new(true);
        replacement.value.set("new".into());
        host.checkbox
            .configure(
                ctx,
                &Theme::default(),
                &replacement,
                CheckboxProps {
                    accessible_name: "Rebound",
                    ..Default::default()
                },
                Default::default(),
            )
            .unwrap();
        first.checked.set(true);
        first.value.set("old".into());
        assert_eq!(
            owner.data(ctx).unwrap().entries,
            [("agreement".into(), "new".into())]
        );
        replacement.checked.set(false);
        assert!(owner.data(ctx).unwrap().entries.is_empty());
    });
}
#[test]
fn first_legend_and_body_hidden_inputs_have_independent_native_fieldset_participation() {
    with_build_context(|ctx| {
        let mut host = ScopedHost::build(ctx).unwrap();
        host.form
            .configure(ctx, Default::default(), Default::default())
            .unwrap();
        let owner = host.form.context();
        let disabled = StateCell::new(true);
        let state = CheckableState::new(true);
        let contexts = Rc::new(RefCell::new(Vec::<CheckableContext>::new()));
        let set = host.set.as_mut();
        set.configure(&Theme::default(), Some(&disabled), GroupKind::Default);
        set.legend.configure(
            &Theme::default(),
            FieldTextProps {
                custom: true,
                ..Default::default()
            },
            LegendVariant::Legend,
        );
        let own = owner.clone();
        let input = state.clone();
        let output = contexts.clone();
        set.legend
            .content
            .handle()
            .push_with::<Checkbox, _>(move |widget, ctx| {
                widget.configure(
                    ctx,
                    &Theme::default(),
                    &input,
                    CheckboxProps {
                        accessible_name: "Legend",
                        ..Default::default()
                    },
                    Default::default(),
                )?;
                own.bind(
                    ctx,
                    widget.as_ref(),
                    FieldProps {
                        name: Some("legend"),
                    },
                )?;
                output.borrow_mut().push(widget.context());
                Ok(())
            })
            .unwrap();
        let own = owner.clone();
        let input = state.clone();
        let output = contexts.clone();
        set.content
            .handle()
            .push_with::<Switch, _>(move |widget, ctx| {
                widget.configure(
                    ctx,
                    &Theme::default(),
                    &input,
                    SwitchProps {
                        accessible_name: "Body",
                        ..Default::default()
                    },
                    Default::default(),
                )?;
                own.bind(ctx, widget.as_ref(), FieldProps { name: Some("body") })?;
                output.borrow_mut().push(widget.context());
                Ok(())
            })
            .unwrap();
        frames::idle(host.as_mut(), ctx, (400., 240.)).unwrap();
        assert_eq!(contexts.borrow().len(), 2);
        assert_eq!(
            owner.data(ctx).unwrap().entries,
            [("legend".into(), "on".into())]
        );
        let c = contexts.borrow();
        assert!(!c[0].snapshot().unwrap().input_disabled);
        assert!(c[1].snapshot().unwrap().input_disabled);
        assert!(c.iter().all(|c| !c.snapshot().unwrap().disabled));
        disabled.set(false);
        assert_eq!(owner.data(ctx).unwrap().entries.len(), 2);
        state.required.set(true);
        state.checked.set(false);
        assert!(!owner.check_validity(ctx).unwrap());
        disabled.set(true);
        assert!(
            !owner.check_validity(ctx).unwrap(),
            "Required first legend remains a native participant"
        );
    });
}
#[test]
fn rejected_foreign_or_invalid_reconfiguration_preserves_live_form_and_retired_contexts_fail() {
    let retained = with_build_context(|ctx| {
        let first = CheckableState::new(true);
        let second = CheckableState::new(false);
        let mut host = Host::build(ctx).unwrap();
        configure(&mut host, ctx, &first, &second);
        let owner = host.form.context();
        let before = owner.data(ctx).unwrap();
        with_build_context(|foreign| {
            assert!(
                host.checkbox
                    .configure(
                        foreign,
                        &Theme::default(),
                        &CheckableState::new(false),
                        CheckboxProps {
                            accessible_name: "Foreign",
                            ..Default::default()
                        },
                        Default::default()
                    )
                    .is_err()
            );
            assert!(
                host.switch
                    .configure(
                        foreign,
                        &Theme::default(),
                        &CheckableState::new(true),
                        SwitchProps {
                            accessible_name: "Foreign",
                            ..Default::default()
                        },
                        Default::default()
                    )
                    .is_err()
            );
        });
        assert!(
            host.checkbox
                .configure(
                    ctx,
                    &Theme::default(),
                    &CheckableState::new(false),
                    CheckboxProps::default(),
                    Default::default()
                )
                .is_err()
        );
        assert_eq!(owner.data(ctx).unwrap(), before);
        let context = host.checkbox.context();
        drop(host);
        assert!(context.snapshot().is_err());
        context
    });
    assert!(retained.form_snapshot(Some("risk")).is_err());
}
