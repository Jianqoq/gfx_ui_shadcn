use gfx_ui_shadcn::{
    checkable::{CheckableEvents, CheckableState},
    checkbox::{Checkbox, CheckboxProps},
    gfx_ui::{
        build::Widget,
        semantics::SemanticRole,
        testing::{semantic_snapshot, with_build_context},
        var::StateCell,
    },
    switch::{Switch, SwitchProps, SwitchSize},
    theme::Theme,
};

#[test]
fn checkbox_keeps_mixed_checked_and_invalid_states_independent_and_live() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let state = CheckableState::new(false);
        let mixed = StateCell::new(true);
        let mut checkbox = Checkbox::build(ctx).unwrap();
        checkbox
            .configure(
                ctx,
                &theme,
                &state,
                CheckboxProps {
                    accessible_name: "Select all",
                    indeterminate: Some(&mixed),
                    field_label_focus: None,
                },
                CheckableEvents::default(),
            )
            .unwrap();
        let id = checkbox.id();
        for checked in [false, true] {
            state.checked.set(checked);
            state.invalid.set(true);
            let snapshot = semantic_snapshot(&mut *checkbox, ctx, (100.0, 50.0)).unwrap();
            let node = snapshot
                .nodes
                .iter()
                .find(|n| n.role == SemanticRole::Checkbox)
                .unwrap();
            assert_eq!(node.name.as_deref(), Some("Select all"));
            assert_eq!(node.checked, Some(checked));
            assert_eq!(node.indeterminate, Some(true));
            assert_eq!(node.invalid, Some(true));
            assert_eq!(checkbox.id(), id);
        }
        mixed.set(false);
        state.invalid.set(false);
        state.disabled.set(true);
        let snapshot = semantic_snapshot(&mut *checkbox, ctx, (100.0, 50.0)).unwrap();
        let node = snapshot
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::Checkbox)
            .unwrap();
        assert_eq!(node.indeterminate, Some(false));
        assert_eq!(node.invalid, Some(false));
        assert!(node.disabled);
        assert!(!node.focusable && !node.invokable);
    });
}

#[test]
fn switch_has_real_role_and_both_official_sizes_without_remounting() {
    with_build_context(|ctx| {
        let mut switch = Switch::build(ctx).unwrap();
        let state = CheckableState::new(true);
        let id = switch.id();
        for (size, expected) in [
            (SwitchSize::Default, (32.0, 18.4)),
            (SwitchSize::Sm, (24.0, 14.0)),
        ] {
            switch
                .configure(
                    ctx,
                    &Theme::default(),
                    &state,
                    SwitchProps {
                        accessible_name: "Airplane mode",
                        size,
                    },
                    CheckableEvents::default(),
                )
                .unwrap();
            let snapshot = semantic_snapshot(&mut *switch, ctx, (100.0, 50.0)).unwrap();
            let node = snapshot
                .nodes
                .iter()
                .find(|n| n.role == SemanticRole::Switch)
                .unwrap();
            assert_eq!(node.checked, Some(true));
            assert_eq!(switch.id(), id);
            let actual = switch.root.get_size();
            assert!((actual.0 - expected.0).abs() < 0.01);
            assert!((actual.1 - expected.1).abs() < 0.01);
        }
    });
}

#[test]
fn rebinding_checkable_retires_old_disabled_and_validation_sources() {
    with_build_context(|ctx| {
        let mut switch = Switch::build(ctx).unwrap();
        let theme = Theme::default();
        let old = CheckableState::new(false);
        let new = CheckableState::new(true);
        for state in [&old, &new] {
            switch
                .configure(
                    ctx,
                    &theme,
                    state,
                    SwitchProps {
                        accessible_name: "Notifications",
                        ..Default::default()
                    },
                    CheckableEvents::default(),
                )
                .unwrap();
        }
        old.disabled.set(true);
        old.invalid.set(true);
        let snapshot = semantic_snapshot(&mut *switch, ctx, (100.0, 50.0)).unwrap();
        let node = snapshot
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::Switch)
            .unwrap();
        assert!(!node.disabled);
        assert_eq!(node.invalid, Some(false));
        assert_eq!(node.checked, Some(true));
    });
}

#[test]
fn checkable_controls_reject_missing_accessible_names() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let state = CheckableState::default();
        let mut checkbox = Checkbox::build(ctx).unwrap();
        let mut switch = Switch::build(ctx).unwrap();
        assert!(
            checkbox
                .configure(
                    ctx,
                    &theme,
                    &state,
                    CheckboxProps::default(),
                    CheckableEvents::default()
                )
                .is_err()
        );
        assert!(
            switch
                .configure(
                    ctx,
                    &theme,
                    &state,
                    SwitchProps::default(),
                    CheckableEvents::default()
                )
                .is_err()
        );
    });
}

#[test]
fn checkable_readonly_metadata_is_live_and_independent_from_disability_and_value() {
    with_build_context(|ctx| {
        let state = CheckableState::new(true);
        let mut checkbox = Checkbox::build(ctx).unwrap();
        checkbox
            .configure(
                ctx,
                &Theme::default(),
                &state,
                CheckboxProps {
                    accessible_name: "Read only",
                    ..Default::default()
                },
                CheckableEvents::default(),
            )
            .unwrap();
        for readonly in [false, true, false] {
            state.read_only.set(readonly);
            let s = semantic_snapshot(&mut *checkbox, ctx, (100.0, 50.0)).unwrap();
            let node = s
                .nodes
                .iter()
                .find(|n| n.role == SemanticRole::Checkbox)
                .unwrap();
            assert_eq!(node.read_only, Some(readonly));
            assert_eq!(node.checked, Some(true));
            assert!(!node.disabled);
            assert!(node.focusable);
        }
    });
}
