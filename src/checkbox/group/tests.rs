//! Select-all and mixed restoration use the pinned Base group's remembered child selection.
use super::selection::{ChildEdit, Cycle};
use super::*;

fn values(keys: &[&str]) -> Vec<String> {
    keys.iter().map(|key| (*key).to_owned()).collect()
}

#[test]
fn checkbox_group_parent_cycles_through_all_valid_none_and_remembered_partial() {
    let all = values(&["alpha", "beta", "gamma", "delta"]);
    let remembered = values(&["beta", "gamma"]);
    let disabled = |key: &str| matches!(key, "gamma" | "delta");
    let (checked, cycle) = Cycle::Mixed.parent(&all, &remembered, &remembered, disabled);
    assert_eq!(checked, values(&["alpha", "beta", "gamma"]));
    let (unchecked, cycle) = cycle.parent(&all, &checked, &remembered, disabled);
    assert_eq!(unchecked, values(&["gamma"]));
    let (restored, cycle) = cycle.parent(&all, &unchecked, &remembered, disabled);
    assert_eq!(restored, remembered);
    assert_eq!(cycle, Cycle::Mixed);

    let (checked, cycle) = Cycle::Mixed.parent(&all, &[], &[], disabled);
    assert_eq!(checked, values(&["alpha", "beta"]));
    let (unchecked, cycle) = cycle.parent(&all, &checked, &[], disabled);
    assert!(unchecked.is_empty());
    assert_eq!(cycle, Cycle::Mixed);
}

#[test]
fn checkbox_group_child_edits_keep_source_order_and_parent_mode_removes_one_match() {
    let current = values(&["beta", "alpha", "beta"]);
    assert_eq!(
        ChildEdit::WithParent.apply(&current, "beta", false),
        values(&["alpha", "beta"])
    );
    assert_eq!(
        ChildEdit::Plain.apply(&current, "beta", false),
        values(&["alpha"])
    );
    assert_eq!(
        ChildEdit::WithParent.apply(&current, "gamma", false),
        values(&["beta", "alpha"])
    );
    assert_eq!(ChildEdit::Plain.apply(&current, "gamma", false), current);
    assert_eq!(
        ChildEdit::WithParent.apply(&current, "beta", true),
        values(&["beta", "alpha", "beta", "beta"])
    );
}

#[test]
fn checkbox_group_links_follow_order_and_retire_live_member_bindings() {
    use gfx_ui::{elements::Rect, testing::with_build_context};
    #[component(hierarchy:group {first second})]
    struct Pair {
        #[child]
        group: CheckboxGroup,
        #[child]
        first: Rect,
        #[child]
        second: Rect,
    }
    with_build_context(|ctx| {
        let mut pair = Pair::build(ctx).unwrap();
        let state = CheckboxGroupState::default();
        state.all_values.set(Some(values(&["b", "missing", "a"])));
        pair.group
            .configure(ctx, &state, "Options", Default::default())
            .unwrap();
        let model = pair.group.context().model().unwrap();
        let first = crate::bindings::Bindings::default();
        let second = crate::bindings::Bindings::default();
        let key = State::new("a".to_owned());
        model.register(&first, pair.first.id(), &key, &StateCell::default(), false);
        model.register(
            &second,
            pair.second.id(),
            &State::new("b".to_owned()),
            &StateCell::default(),
            false,
        );
        model.prepare(ctx);
        assert_eq!(
            *model.controls().get_ref(),
            [pair.second.id(), pair.first.id()]
        );

        key.set("missing".to_owned());
        model.prepare(ctx);
        assert_eq!(
            *model.controls().get_ref(),
            [pair.second.id(), pair.first.id()]
        );
        state.all_values.set(Some(values(&["missing", "b"])));
        model.prepare(ctx);
        assert_eq!(
            *model.controls().get_ref(),
            [pair.first.id(), pair.second.id()]
        );
        first.clear();
        model.prepare(ctx);
        assert_eq!(*model.controls().get_ref(), [pair.second.id()]);
        ctx.remove(pair.second.id()).unwrap();
        model.prepare(ctx);
        assert!(model.controls().get_ref().is_empty());
    });
}

#[test]
fn checkbox_group_rebind_retires_previous_sources_and_context_unmounts() {
    use gfx_ui::testing::with_build_context;
    with_build_context(|ctx| {
        let mut group = CheckboxGroup::build(ctx).unwrap();
        let first = CheckboxGroupState::new(values(&["a"]));
        let second = CheckboxGroupState::new(values(&["b"]));
        group
            .configure(ctx, &first, "", Default::default())
            .unwrap();
        let context = group.context();
        group
            .configure(ctx, &second, "", Default::default())
            .unwrap();
        let model = context.model().unwrap();
        first.values.set(values(&["c"]));
        first.disabled.set(true);
        assert_eq!(context.values().unwrap(), values(&["b"]));
        assert!(model.snapshot().get_ref().selected.contains("b"));
        assert!(!model.disabled().get_val());
        second.values.set(values(&["d", "e"]));
        assert_eq!(context.values().unwrap(), values(&["d", "e"]));
        assert!(model.snapshot().get_ref().selected.contains("e"));
        ctx.remove(group.id()).unwrap();
        assert!(context.values().is_err());
    });
}

#[test]
fn checkbox_field_validates_all_enabled_inputs_and_focuses_the_registered_group_control() {
    use crate::{
        checkable::CheckableState,
        checkbox::{Checkbox, CheckboxRenderProps},
        form::{FieldProps, Form, ValidationMode},
        theme::Theme,
    };
    use gfx_ui::testing::with_build_context;
    #[component(hierarchy:form {group {parent first second}})]
    struct Scene {
        #[child]
        form: Form,
        #[child]
        group: CheckboxGroup,
        #[child]
        parent: Checkbox,
        #[child]
        first: Checkbox,
        #[child]
        second: Checkbox,
    }

    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        let form = scene.form.context();
        let group_state = CheckboxGroupState::new(values(&["a"]));
        group_state.all_values.set(Some(values(&["a", "b"])));
        let field_state = CheckboxGroupFieldState::default();
        scene
            .group
            .configure_validated(
                ctx,
                &group_state,
                "Delivery",
                Default::default(),
                CheckboxGroupFieldOptions {
                    form: &form,
                    name: "delivery",
                    state: &field_state,
                    mode: ValidationMode::OnBlur,
                    validate: None,
                },
            )
            .unwrap();
        let group = scene.group.context();
        let theme = Theme::default();
        for (key, checkbox) in [
            ("all", scene.parent.as_mut()),
            ("a", scene.first.as_mut()),
            ("b", scene.second.as_mut()),
        ] {
            let state = CheckableState::default();
            state.value.set(key.into());
            state.required.set(key != "all");
            checkbox
                .configure_grouped(
                    ctx,
                    &theme,
                    &state,
                    CheckboxRenderProps::default(),
                    if key == "all" {
                        CheckboxGroupMember::Parent(&group)
                    } else {
                        CheckboxGroupMember::Item(&group)
                    },
                    Default::default(),
                )
                .unwrap();
            form.bind(
                ctx,
                checkbox,
                FieldProps {
                    name: Some("ignored"),
                },
            )
            .unwrap();
        }
        let field = scene.group.field_context();
        field.validate(ctx).unwrap();
        let model = group.model().unwrap();
        assert_eq!(model.field_focus_target(), Some(scene.first.id()));
        assert_eq!(field.status.get_val().valid, Some(false));
        assert_eq!(
            form.field_values(ctx)
                .unwrap()
                .get::<Vec<String>>("delivery"),
            Some(&values(&["a"]))
        );
        assert_eq!(
            form.data(ctx).unwrap().entries,
            [("delivery".into(), "a".into())]
        );
        assert_eq!(
            scene
                .parent
                .context()
                .form_snapshot(Some("ignored"))
                .unwrap()
                .name,
            None
        );
        assert!(
            !scene
                .first
                .context()
                .form_snapshot(None)
                .unwrap()
                .value_missing
        );
        assert!(
            scene
                .second
                .context()
                .form_snapshot(None)
                .unwrap()
                .value_missing
        );
        assert!(!form.check_validity(ctx).unwrap());

        group_state.values.set(values(&["a", "b"]));
        model.field().prepare(&model, ctx).unwrap();
        assert_eq!(field.status.get_val().valid, Some(true));
        assert!(field.status.get_val().dirty && field.status.get_val().filled);
        assert!(field.errors.errors.get_ref().is_empty());
        assert!(form.check_validity(ctx).unwrap());

        field_state.disabled.set(true);
        model.field().prepare(&model, ctx).unwrap();
        assert_eq!(field.status.get_val().valid, None);
        assert!(
            form.field_values(ctx)
                .unwrap()
                .get::<Vec<String>>("delivery")
                .is_none()
        );
        assert!(form.data(ctx).unwrap().entries.is_empty());
    });
}

#[test]
fn checkbox_synchronous_validation_uses_the_same_debounced_change_deadline() {
    use crate::{
        checkable::CheckableState,
        checkbox::{Checkbox, CheckboxGroupValidationPolicy},
        form::{Form, ValidationMode},
        theme::Theme,
    };
    use gfx_ui::testing::with_build_context;
    use std::{cell::Cell, time::Duration};

    #[component(hierarchy:form {group {item}})]
    struct Scene {
        #[child]
        form: Form,
        #[child]
        group: CheckboxGroup,
        #[child]
        item: Checkbox,
    }

    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        let form = scene.form.context();
        let group_state = CheckboxGroupState::default();
        let calls = Rc::new(Cell::new(0));
        let received = calls.clone();
        scene
            .group
            .configure_validated(
                ctx,
                &group_state,
                "Alerts",
                Default::default(),
                CheckboxGroupFieldOptions {
                    form: &form,
                    name: "alerts",
                    state: &CheckboxGroupFieldState::default(),
                    mode: ValidationMode::OnChange,
                    validate: Some(Rc::new(move |values, _| {
                        assert_eq!(values, ["last"]);
                        received.set(received.get() + 1);
                        None
                    })),
                }
                .with_validation(CheckboxGroupValidationPolicy {
                    debounce: Duration::from_millis(100),
                    ..Default::default()
                }),
            )
            .unwrap();
        let group = scene.group.context();
        scene
            .item
            .configure_grouped(
                ctx,
                &Theme::default(),
                &CheckableState::default(),
                Default::default(),
                CheckboxGroupMember::Item(&group),
                Default::default(),
            )
            .unwrap();
        let model = group.model().unwrap();
        let field = model.field();
        group_state.values.set(values(&["first"]));
        field.prepare(&model, ctx).unwrap();
        group_state.values.set(values(&["last"]));
        field.prepare(&model, ctx).unwrap();
        assert_eq!(calls.get(), 0);
        field.deadline_reached();
        field.prepare(&model, ctx).unwrap();
        field.prepare(&model, ctx).unwrap();
        assert_eq!(calls.get(), 1);
        assert_eq!(
            scene.group.field_context().status.get_val().valid,
            Some(true)
        );
    });
}
