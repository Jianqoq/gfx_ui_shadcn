use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        elements::DynMutationOutcome,
        motion::MotionPolicy,
        semantics::SemanticRole,
        testing::{semantic_snapshot, with_build_context},
        var::StateCell,
    },
    theme::{FONT_INTER, Theme},
    toggle::{ToggleEvents, ToggleProps, ToggleSize, ToggleState, ToggleVariant},
    toggle_group::{
        Orientation, ToggleGroup, ToggleGroupEvents, ToggleGroupHandle, ToggleGroupProps,
        ToggleGroupState,
    },
};
fn add(
    handle: &ToggleGroupHandle,
    theme: &Theme,
    name: &'static str,
    state: &ToggleState,
) -> gfx_ui_shadcn::gfx_ui::elements::DynChildId {
    let theme = theme.clone();
    let state = state.clone();
    handle
        .push_with(name, move |item, ctx| {
            item.configure(
                ctx,
                &theme,
                &state,
                ToggleProps {
                    label: name,
                    size: ToggleSize::Lg,
                    ..Default::default()
                },
                ToggleEvents::default(),
            )
        })
        .unwrap()
        .0
}
fn near(a: f32, b: f32) {
    assert!((a - b).abs() < 0.04, "{a} != {b}")
}
#[test]
fn group_value_controls_real_pressed_buttons_and_overrides_child_size_without_rebuilding() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let mut group = ToggleGroup::build(ctx).unwrap();
        let state = ToggleGroupState::default();
        state.value.set(vec!["B".into()]);
        group
            .configure(
                &theme,
                &state,
                ToggleGroupProps {
                    accessible_name: Some("Text styles"),
                    variant: Some(ToggleVariant::Outline),
                    size: Some(ToggleSize::Sm),
                    spacing: 0.0,
                },
                ToggleGroupEvents::default(),
            )
            .unwrap();
        let handle = group.handle();
        let own = ToggleState::new(true);
        for name in ["A", "B", "C"] {
            add(&handle, &theme, name, &own);
        }
        let first = semantic_snapshot(group.as_mut(), ctx, (400.0, 240.0)).unwrap();
        let buttons = first
            .nodes
            .iter()
            .filter(|n| n.role == SemanticRole::Button)
            .collect::<Vec<_>>();
        assert_eq!(
            buttons.iter().map(|b| b.pressed).collect::<Vec<_>>(),
            [Some(false), Some(true), Some(false)]
        );
        assert!(
            buttons
                .iter()
                .all(|b| b.checked.is_none() && b.selected.is_none() && b.focusable)
        );
        for (i, b) in buttons.iter().enumerate() {
            near(b.bounds.width, 28.0);
            near(b.bounds.height, 28.0);
            near(b.bounds.x, i as f32 * 28.0);
        }
        let ids = buttons.iter().map(|b| b.id).collect::<Vec<_>>();
        assert_eq!(
            first
                .nodes
                .iter()
                .find(|n| n.name.as_deref() == Some("Text styles"))
                .unwrap()
                .orientation,
            None
        );
        state.value.set(vec!["A".into(), "C".into()]);
        state.orientation.set(Orientation::Vertical);
        let next = semantic_snapshot(group.as_mut(), ctx, (400.0, 240.0)).unwrap();
        let buttons = next
            .nodes
            .iter()
            .filter(|n| n.role == SemanticRole::Button)
            .collect::<Vec<_>>();
        assert_eq!(buttons.iter().map(|b| b.id).collect::<Vec<_>>(), ids);
        assert_eq!(
            buttons.iter().map(|b| b.pressed).collect::<Vec<_>>(),
            [Some(true), Some(false), Some(true)]
        );
        for (i, b) in buttons.iter().enumerate() {
            near(b.bounds.x, 0.0);
            near(b.bounds.y, i as f32 * 28.0);
        }
    });
}
#[test]
fn replacing_group_sources_retires_old_values_and_availability_and_keeps_member_identity() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let mut group = ToggleGroup::build(ctx).unwrap();
        let old = ToggleGroupState::default();
        group
            .configure(
                &theme,
                &old,
                ToggleGroupProps::default(),
                ToggleGroupEvents::default(),
            )
            .unwrap();
        let handle = group.handle();
        for name in ["A", "B", "C"] {
            add(&handle, &theme, name, &ToggleState::default());
        }
        let first = semantic_snapshot(group.as_mut(), ctx, (400.0, 240.0)).unwrap();
        let ids = first
            .nodes
            .iter()
            .filter(|n| n.role == SemanticRole::Button)
            .map(|n| n.id)
            .collect::<Vec<_>>();
        let new = ToggleGroupState::default();
        new.value.set(vec!["C".into()]);
        group
            .configure(
                &theme,
                &new,
                ToggleGroupProps {
                    size: Some(ToggleSize::Default),
                    ..Default::default()
                },
                ToggleGroupEvents::default(),
            )
            .unwrap();
        old.value.set(vec!["A".into()]);
        old.disabled.set(true);
        old.orientation.set(Orientation::Vertical);
        let next = semantic_snapshot(group.as_mut(), ctx, (400.0, 240.0)).unwrap();
        let buttons = next
            .nodes
            .iter()
            .filter(|n| n.role == SemanticRole::Button)
            .collect::<Vec<_>>();
        assert_eq!(buttons.iter().map(|n| n.id).collect::<Vec<_>>(), ids);
        assert!(
            buttons
                .iter()
                .all(|n| !n.disabled && n.bounds.height == 32.0)
        );
        assert_eq!(
            buttons.iter().map(|n| n.pressed).collect::<Vec<_>>(),
            [Some(false), Some(false), Some(true)]
        );
        new.disabled.set(true);
        assert!(
            semantic_snapshot(group.as_mut(), ctx, (400.0, 240.0))
                .unwrap()
                .nodes
                .iter()
                .filter(|n| n.role == SemanticRole::Button)
                .all(|n| n.disabled)
        );
    });
}
#[test]
fn disabling_the_highlighted_member_leaves_its_tab_stop_unreachable_until_reenabled() {
    use std::{cell::RefCell, rc::Rc};
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut group = ToggleGroup::build(ctx).unwrap();
        let state = ToggleGroupState::default();
        state.value.set(vec!["B".into()]);
        group
            .configure(
                &theme,
                &state,
                ToggleGroupProps::default(),
                ToggleGroupEvents::default(),
            )
            .unwrap();
        let handles = Rc::new(RefCell::new(Vec::new()));
        let disabled = StateCell::new(false);
        for name in ["A", "B", "C"] {
            let t = theme.clone();
            let handles = handles.clone();
            let d = if name == "A" {
                disabled.clone()
            } else {
                StateCell::new(false)
            };
            group
                .handle()
                .push_with(name, move |item, ctx| {
                    item.configure(
                        ctx,
                        &t,
                        &ToggleState {
                            disabled: d,
                            ..Default::default()
                        },
                        ToggleProps {
                            label: name,
                            ..Default::default()
                        },
                        ToggleEvents::default(),
                    )?;
                    handles.borrow_mut().push(item.root.interaction_handle());
                    Ok(())
                })
                .unwrap();
        }
        semantic_snapshot(group.as_mut(), ctx, (400.0, 240.0)).unwrap();
        assert_eq!(
            handles
                .borrow()
                .iter()
                .map(|h| h.is_tab_stop())
                .collect::<Vec<_>>(),
            [true, false, false]
        );
        disabled.set(true);
        assert_eq!(
            handles
                .borrow()
                .iter()
                .map(|h| h.is_tab_stop())
                .collect::<Vec<_>>(),
            [true, false, false]
        );
        assert!(!handles.borrow()[0].is_enabled());
        assert!(handles.borrow()[2].is_enabled());
        state.disabled.set(true);
        assert!(handles.borrow().iter().all(|h| !h.is_enabled()));
        state.disabled.set(false);
        assert!(handles.borrow()[0].is_tab_stop());
        assert!(!handles.borrow()[0].is_enabled());
        disabled.set(false);
        assert!(handles.borrow()[0].is_tab_stop());
        assert!(handles.borrow()[0].is_enabled());
    });
}
#[test]
fn rejected_candidate_and_committed_reorder_preserve_selection_and_surviving_nodes() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut group = ToggleGroup::build(ctx).unwrap();
        let state = ToggleGroupState::default();
        state.value.set(vec!["B".into()]);
        group
            .configure(
                &theme,
                &state,
                ToggleGroupProps {
                    spacing: 0.0,
                    ..Default::default()
                },
                ToggleGroupEvents::default(),
            )
            .unwrap();
        let h = group.handle();
        let a = add(&h, &theme, "A", &ToggleState::default());
        let b = add(&h, &theme, "B", &ToggleState::default());
        let before = semantic_snapshot(group.as_mut(), ctx, (400.0, 240.0)).unwrap();
        let ids = before
            .nodes
            .iter()
            .filter(|n| n.role == SemanticRole::Button)
            .map(|n| n.id)
            .collect::<Vec<_>>();
        let (_, ticket) = h
            .push_with("broken", |_, _| {
                Err(anyhow::anyhow!("reject candidate").into())
            })
            .unwrap();
        assert!(semantic_snapshot(group.as_mut(), ctx, (400.0, 240.0)).is_err());
        assert!(matches!(
            ticket.outcome(),
            DynMutationOutcome::Rejected { .. }
        ));
        assert_eq!(h.child_ids(), [a, b]);
        assert_eq!(*state.value.get_ref(), vec!["B"]);
        h.move_child(b, 0).unwrap();
        let after = semantic_snapshot(group.as_mut(), ctx, (400.0, 240.0)).unwrap();
        assert_eq!(
            after
                .nodes
                .iter()
                .filter(|n| n.role == SemanticRole::Button)
                .map(|n| n.id)
                .collect::<Vec<_>>(),
            [ids[1], ids[0]]
        );
        h.remove(b).unwrap();
        semantic_snapshot(group.as_mut(), ctx, (400.0, 240.0)).unwrap();
        assert_eq!(*state.value.get_ref(), vec!["B"]);
    });
}
#[test]
fn invalid_spacing_replacement_is_atomic() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut group = ToggleGroup::build(ctx).unwrap();
        let state = ToggleGroupState::default();
        group
            .configure(
                &theme,
                &state,
                ToggleGroupProps::default(),
                ToggleGroupEvents::default(),
            )
            .unwrap();
        add(&group.handle(), &theme, "A", &ToggleState::default());
        semantic_snapshot(group.as_mut(), ctx, (400.0, 240.0)).unwrap();
        for spacing in [-1.0, f32::NAN, f32::INFINITY, f32::MAX] {
            assert!(
                group
                    .configure(
                        &theme,
                        &ToggleGroupState::default(),
                        ToggleGroupProps {
                            spacing,
                            ..Default::default()
                        },
                        ToggleGroupEvents::default()
                    )
                    .is_err()
            );
        }
        state.value.set(vec!["A".into()]);
        assert_eq!(
            semantic_snapshot(group.as_mut(), ctx, (400.0, 240.0))
                .unwrap()
                .nodes
                .iter()
                .find(|n| n.role == SemanticRole::Button)
                .unwrap()
                .pressed,
            Some(true)
        );
    });
}

#[test]
fn official_vertical_style_stretches_members_to_the_longest_content() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        let mut group = ToggleGroup::build(ctx).unwrap();
        let state = ToggleGroupState::default();
        state.orientation.set(Orientation::Vertical);
        group
            .configure(
                &theme,
                &state,
                ToggleGroupProps {
                    variant: Some(ToggleVariant::Outline),
                    size: Some(ToggleSize::Sm),
                    spacing: 0.0,
                    ..Default::default()
                },
                ToggleGroupEvents::default(),
            )
            .unwrap();
        for name in ["Buy", "Sell", "Longer label"] {
            add(&group.handle(), &theme, name, &ToggleState::default());
        }
        let snap = semantic_snapshot(group.as_mut(), ctx, (400.0, 240.0)).unwrap();
        let buttons = snap
            .nodes
            .iter()
            .filter(|n| n.role == SemanticRole::Button)
            .collect::<Vec<_>>();
        for (index, b) in buttons.iter().enumerate() {
            near(b.bounds.width, 93.640625);
            near(b.bounds.x, 0.0);
            near(b.bounds.y, index as f32 * 28.0);
            near(b.bounds.height, 28.0);
        }
    });
}

#[test]
fn joined_outline_uses_one_shared_edge_in_both_styles() {
    use gfx_ui_shadcn::style::Style;
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        for style in [Style::Nova, Style::Vega] {
            let theme = Theme::default();
            theme.style.set(style);
            let mut group = ToggleGroup::build(ctx).unwrap();
            group
                .configure(
                    &theme,
                    &ToggleGroupState::default(),
                    ToggleGroupProps {
                        variant: Some(ToggleVariant::Outline),
                        spacing: 0.0,
                        ..Default::default()
                    },
                    ToggleGroupEvents::default(),
                )
                .unwrap();
            for name in ["A", "B", "Disabled", "C"] {
                let t = theme.clone();
                group
                    .handle()
                    .push_with(name, move |item, c| {
                        item.configure(
                            c,
                            &t,
                            &ToggleState::default(),
                            ToggleProps {
                                label: name,
                                ..Default::default()
                            },
                            ToggleEvents::default(),
                        )
                    })
                    .unwrap();
            }
            let snap = semantic_snapshot(group.as_mut(), ctx, (400.0, 200.0)).unwrap();
            let buttons = snap
                .nodes
                .iter()
                .filter(|n| n.role == SemanticRole::Button)
                .collect::<Vec<_>>();
            let height = if style == Style::Nova { 32.0 } else { 36.0 };
            for b in &buttons {
                near(b.bounds.height, height);
            }
            near(buttons[2].bounds.width, 75.1875);
            near(
                buttons[3].bounds.x,
                if style == Style::Nova {
                    139.1875
                } else {
                    147.1875
                },
            );
        }
    });
}
