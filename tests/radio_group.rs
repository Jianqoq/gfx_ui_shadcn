use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        layout::StyleExt,
        prelude::*,
        semantics::{AutomationNode, SemanticRole},
        testing::{semantic_snapshot, with_build_context},
    },
    radio_group::{
        RadioGroup, RadioGroupEvents, RadioGroupItem, RadioGroupItemProps, RadioGroupItemState,
        RadioGroupProps, RadioGroupState,
    },
    theme::Theme,
};
#[derive(Clone, PartialEq, Debug)]
enum Account {
    Cash,
    Margin,
}
fn checked(nodes: &[AutomationNode], name: &str) -> bool {
    nodes
        .iter()
        .find(|n| n.name.as_deref() == Some(name))
        .unwrap()
        .checked
        .unwrap()
}
#[test]
fn typed_group_publishes_one_selection_and_named_native_submission() {
    with_build_context(|ctx| {
        let mut group = RadioGroup::<Account>::build(ctx).unwrap();
        let theme = Theme::default();
        let state = RadioGroupState::new(Some(Account::Margin));
        group
            .configure(
                ctx,
                &theme,
                &state,
                RadioGroupProps {
                    name: Some("account"),
                    form: Some("order"),
                    ..Default::default()
                },
                RadioGroupEvents::default(),
            )
            .unwrap();
        group.root.width(px(200.0));
        let context = group.context();
        for (value, name) in [(Account::Cash, "Cash"), (Account::Margin, "Margin")] {
            let context = context.clone();
            let theme = theme.clone();
            group
                .handle()
                .push_with::<RadioGroupItem<Account>, _>(move |item, ctx| {
                    item.configure(
                        ctx,
                        &theme,
                        &RadioGroupItemState::default(),
                        RadioGroupItemProps {
                            group: Some(&context),
                            accessible_name: Some(name),
                            ..RadioGroupItemProps::new(value)
                        },
                    )
                })
                .unwrap();
        }
        let snap = semantic_snapshot(group.as_mut(), ctx, (300.0, 200.0)).unwrap();
        assert_eq!(snap.nodes[0].role, SemanticRole::RadioGroup);
        assert!(!checked(&snap.nodes, "Cash"));
        assert!(checked(&snap.nodes, "Margin"));
        let packet = context.submission().unwrap();
        assert_eq!(packet.name, "account");
        assert_eq!(packet.form.as_deref(), Some("order"));
        assert_eq!(packet.value, Account::Margin);
        state.value.set(Some(Account::Cash));
        let next = semantic_snapshot(group.as_mut(), ctx, (300.0, 200.0)).unwrap();
        assert!(checked(&next.nodes, "Cash"));
        assert!(!checked(&next.nodes, "Margin"));
        assert_eq!(context.submission().unwrap().value, Account::Cash);
    });
}
#[test]
fn standalone_empty_string_matches_the_actual_source_without_a_fake_group() {
    with_build_context(|ctx| {
        let mut radio = RadioGroupItem::<String>::build(ctx).unwrap();
        radio
            .configure(
                ctx,
                &Theme::default(),
                &RadioGroupItemState::default(),
                RadioGroupItemProps::new(String::new()),
            )
            .unwrap();
        let snap = semantic_snapshot(radio.as_mut(), ctx, (200.0, 100.0)).unwrap();
        assert_eq!(snap.nodes[0].role, SemanticRole::RadioButton);
        assert_eq!(snap.nodes[0].checked, Some(true));
        let id = snap.nodes[0].id;
        radio
            .configure(
                ctx,
                &Theme::default(),
                &RadioGroupItemState::default(),
                RadioGroupItemProps::new("other".into()),
            )
            .unwrap();
        let next = semantic_snapshot(radio.as_mut(), ctx, (200.0, 100.0)).unwrap();
        assert_eq!(next.nodes[0].id, id);
        assert_eq!(next.nodes[0].checked, Some(false));
    });
}
#[test]
fn group_context_rejects_other_windows_before_mutating_an_existing_item() {
    with_build_context(|a| {
        let mut group = RadioGroup::<String>::build(a).unwrap();
        let context = group.context();
        with_build_context(|b| {
            assert!(
                group
                    .configure(
                        b,
                        &Theme::default(),
                        &RadioGroupState::default(),
                        RadioGroupProps::default(),
                        RadioGroupEvents::default()
                    )
                    .is_err()
            );
            let mut item = RadioGroupItem::<String>::build(b).unwrap();
            item.configure(
                b,
                &Theme::default(),
                &RadioGroupItemState::default(),
                RadioGroupItemProps::new("".into()),
            )
            .unwrap();
            assert!(
                item.configure(
                    b,
                    &Theme::default(),
                    &RadioGroupItemState::default(),
                    RadioGroupItemProps {
                        group: Some(&context),
                        ..RadioGroupItemProps::new("new".into())
                    }
                )
                .is_err()
            );
            assert_eq!(
                semantic_snapshot(item.as_mut(), b, (100.0, 100.0))
                    .unwrap()
                    .nodes[0]
                    .checked,
                Some(true)
            );
        });
    });
}

fn add_string(
    group: &RadioGroup,
    theme: &Theme,
    state: &RadioGroupItemState,
    value: &'static str,
) -> gfx_ui_shadcn::gfx_ui::elements::DynChildId {
    let context = group.context();
    let theme = theme.clone();
    let own = state.clone();
    group
        .handle()
        .push_with::<RadioGroupItem, _>(move |item, ctx| {
            item.configure(
                ctx,
                &theme,
                &own,
                RadioGroupItemProps {
                    group: Some(&context),
                    accessible_name: Some(value),
                    ..RadioGroupItemProps::new(value.to_owned())
                },
            )
        })
        .unwrap()
        .0
}
#[test]
fn replacing_group_sources_retires_old_selection_and_flags_without_remounting_items() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut group = RadioGroup::build(ctx).unwrap();
        let old = RadioGroupState::new(Some("a".to_owned()));
        let new = RadioGroupState::new(Some("b".to_owned()));
        group
            .configure(
                ctx,
                &theme,
                &old,
                RadioGroupProps::default(),
                RadioGroupEvents::default(),
            )
            .unwrap();
        let own = RadioGroupItemState::default();
        add_string(&group, &theme, &own, "a");
        add_string(&group, &theme, &own, "b");
        let before = semantic_snapshot(group.as_mut(), ctx, (300.0, 200.0)).unwrap();
        group
            .configure(
                ctx,
                &theme,
                &new,
                RadioGroupProps::default(),
                RadioGroupEvents::default(),
            )
            .unwrap();
        old.disabled.set(true);
        old.required.set(true);
        old.invalid.set(true);
        old.value.set(None);
        new.read_only.set(true);
        let after = semantic_snapshot(group.as_mut(), ctx, (300.0, 200.0)).unwrap();
        assert_eq!(
            before.nodes.iter().map(|n| n.id).collect::<Vec<_>>(),
            after.nodes.iter().map(|n| n.id).collect::<Vec<_>>()
        );
        assert!(!checked(&after.nodes, "a"));
        assert!(checked(&after.nodes, "b"));
        for node in &after.nodes {
            assert!(!node.disabled);
            assert_eq!(node.required, Some(false));
            assert_eq!(node.read_only, Some(true));
        }
    });
}
#[test]
fn submission_excludes_disabled_or_removed_options_and_remains_typed_under_reordering() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut group = RadioGroup::build(ctx).unwrap();
        let state = RadioGroupState::new(Some("b".to_owned()));
        group
            .configure(
                ctx,
                &theme,
                &state,
                RadioGroupProps {
                    name: Some("choice"),
                    ..Default::default()
                },
                RadioGroupEvents::default(),
            )
            .unwrap();
        let a = add_string(&group, &theme, &RadioGroupItemState::default(), "a");
        let own = RadioGroupItemState::default();
        let b = add_string(&group, &theme, &own, "b");
        semantic_snapshot(group.as_mut(), ctx, (300.0, 200.0)).unwrap();
        let context = group.context();
        assert_eq!(context.submission().unwrap().value, "b");
        own.disabled.set(true);
        assert!(context.submission().is_none());
        own.disabled.set(false);
        assert!(context.submission().is_some());
        group.handle().move_child(b, 0).unwrap();
        let moved = semantic_snapshot(group.as_mut(), ctx, (300.0, 200.0)).unwrap();
        assert_eq!(moved.nodes[1].name.as_deref(), Some("b"));
        assert!(checked(&moved.nodes, "b"));
        assert_eq!(context.submission().unwrap().value, "b");
        group.handle().remove(b).unwrap();
        semantic_snapshot(group.as_mut(), ctx, (300.0, 200.0)).unwrap();
        assert!(context.submission().is_none());
        state.value.set(Some("a".into()));
        assert_eq!(context.submission().unwrap().value, "a");
        group.handle().remove(a).unwrap();
        semantic_snapshot(group.as_mut(), ctx, (300.0, 200.0)).unwrap();
        assert!(context.submission().is_none());
    });
}
#[test]
fn semantic_disabled_spans_retain_focus_capability_while_native_buttons_do_not() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut item = RadioGroupItem::<String>::build(ctx).unwrap();
        let own = RadioGroupItemState::default();
        own.disabled.set(true);
        item.configure(ctx, &theme, &own, RadioGroupItemProps::new("".to_owned()))
            .unwrap();
        let span = semantic_snapshot(item.as_mut(), ctx, (200.0, 100.0)).unwrap();
        assert!(span.nodes[0].disabled);
        assert!(span.nodes[0].focusable);
        assert!(!span.nodes[0].invokable);
        item.configure(
            ctx,
            &theme,
            &own,
            RadioGroupItemProps {
                native_button: true,
                ..RadioGroupItemProps::new("".to_owned())
            },
        )
        .unwrap();
        let button = semantic_snapshot(item.as_mut(), ctx, (200.0, 100.0)).unwrap();
        assert!(button.nodes[0].disabled);
        assert!(!button.nodes[0].focusable);
        assert!(!button.nodes[0].invokable);
        own.disabled.set(false);
        let enabled = semantic_snapshot(item.as_mut(), ctx, (200.0, 100.0)).unwrap();
        assert!(enabled.nodes[0].focusable);
        assert!(enabled.nodes[0].invokable);
    });
}

#[test]
fn absent_values_and_empty_field_names_are_not_successful_native_form_controls() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut group = RadioGroup::build(ctx).unwrap();
        let state = RadioGroupState::new(Some("a".to_owned()));
        group
            .configure(
                ctx,
                &theme,
                &state,
                RadioGroupProps {
                    name: Some(""),
                    ..Default::default()
                },
                RadioGroupEvents::default(),
            )
            .unwrap();
        add_string(&group, &theme, &RadioGroupItemState::default(), "a");
        semantic_snapshot(group.as_mut(), ctx, (300.0, 200.0)).unwrap();
        assert!(group.context().submission().is_none());
        group
            .configure(
                ctx,
                &theme,
                &state,
                RadioGroupProps {
                    name: Some("choice"),
                    ..Default::default()
                },
                RadioGroupEvents::default(),
            )
            .unwrap();
        assert_eq!(group.context().submission().unwrap().value, "a");
        state.value.set(None);
        assert!(group.context().submission().is_none());
        state.value.set(Some("missing".into()));
        assert!(group.context().submission().is_none());
    });
}
