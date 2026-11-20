use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonSize, ButtonVariant},
    button_group::{
        ButtonGroup, ButtonGroupHandle, ButtonGroupProps, ButtonGroupSeparator, ButtonGroupState,
        ButtonGroupText, ButtonGroupTextProps, Orientation,
    },
    gfx_ui::{
        build::Widget,
        elements::{DynChildId, DynMutationOutcome, Rect},
        layout::StyleExt,
        prelude::*,
        semantics::SemanticRole,
        testing::{semantic_snapshot, with_build_context},
    },
    input::{Input, InputEvents, InputProps, InputState},
    style::Style,
    theme::{FONT_INTER, Theme},
};
use std::{cell::Cell, rc::Rc};
fn button(handle: &ButtonGroupHandle, theme: &Theme, name: &'static str) -> DynChildId {
    let theme = theme.clone();
    handle
        .push_with::<Button, _>(move |button, ctx| {
            button.configure(
                ctx,
                &theme,
                ButtonProps {
                    label: name,
                    variant: ButtonVariant::Outline,
                    ..Default::default()
                },
                ButtonEvents::default(),
            )
        })
        .unwrap()
        .0
}
fn near(actual: f32, expected: f32) {
    assert!((actual - expected).abs() < 0.04, "{actual} != {expected}");
}
#[test]
fn committed_members_join_the_actual_button_geometry_and_reorder_without_rebuilding() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        let state = ButtonGroupState::default();
        let mut group = ButtonGroup::build(ctx).unwrap();
        group.configure(
            &theme,
            &state,
            ButtonGroupProps {
                accessible_name: Some("Pagination"),
            },
        );
        let handle = group.handle();
        let keys = [
            button(&handle, &theme, "Previous"),
            button(&handle, &theme, "Current"),
            button(&handle, &theme, "Next"),
        ];
        assert!(handle.child_ids().is_empty());
        assert!(!handle.item(keys[0]).unwrap().geometry().joined);
        let first = semantic_snapshot(group.as_mut(), ctx, (1040.0, 720.0)).unwrap();
        let ids = first
            .nodes
            .iter()
            .filter(|n| n.role == SemanticRole::Button)
            .map(|n| n.id)
            .collect::<Vec<_>>();
        assert_eq!(handle.child_ids(), keys);
        assert_eq!(
            first
                .nodes
                .iter()
                .find(|n| n.name.as_deref() == Some("Pagination"))
                .unwrap()
                .orientation,
            None
        );
        let expected = [80.078125, 71.84375, 52.328125];
        for (i, name) in ["Previous", "Current", "Next"].into_iter().enumerate() {
            let node = first
                .nodes
                .iter()
                .find(|n| n.name.as_deref() == Some(name))
                .unwrap();
            near(node.bounds.width, expected[i]);
            near(node.bounds.height, 32.0);
            let g = handle.item(keys[i]).unwrap().geometry();
            assert!(g.joined);
            assert_eq!(g.first, i == 0);
            assert_eq!(g.last, i == 2);
        }
        handle.move_child(keys[2], 0).unwrap();
        let second = semantic_snapshot(group.as_mut(), ctx, (1040.0, 720.0)).unwrap();
        assert_eq!(handle.child_ids(), [keys[2], keys[0], keys[1]]);
        let next = second
            .nodes
            .iter()
            .filter(|n| n.role == SemanticRole::Button)
            .map(|n| n.id)
            .collect::<Vec<_>>();
        assert_eq!(next, [ids[2], ids[0], ids[1]]);
        assert!(handle.item(keys[2]).unwrap().geometry().first);
        assert!(handle.item(keys[1]).unwrap().geometry().last);
        let t = theme.clone();
        let inserted = handle
            .insert_with::<Button, _>(1, move |b, c| {
                b.configure(
                    c,
                    &t,
                    ButtonProps {
                        label: "Inserted",
                        ..Default::default()
                    },
                    ButtonEvents::default(),
                )
            })
            .unwrap()
            .0;
        let inserted_snapshot = semantic_snapshot(group.as_mut(), ctx, (1040.0, 720.0)).unwrap();
        assert_eq!(handle.child_ids(), [keys[2], inserted, keys[0], keys[1]]);
        assert!(!handle.item(inserted).unwrap().geometry().first);
        for (name, id) in ["Previous", "Current", "Next"].into_iter().zip(ids) {
            assert_eq!(
                inserted_snapshot
                    .nodes
                    .iter()
                    .find(|n| n.name.as_deref() == Some(name))
                    .unwrap()
                    .id,
                id
            );
        }
        handle.remove(inserted).unwrap();
        semantic_snapshot(group.as_mut(), ctx, (1040.0, 720.0)).unwrap();
        assert_eq!(handle.child_ids(), [keys[2], keys[0], keys[1]]);
        assert!(handle.item(inserted).is_none());
    });
}
#[test]
fn orientation_theme_and_small_button_radii_are_live_without_changing_child_identity() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let state = ButtonGroupState::default();
        let mut group = ButtonGroup::build(ctx).unwrap();
        group.configure(&theme, &state, ButtonGroupProps::default());
        group.width(px(180.0));
        let handle = group.handle();
        let keys = [
            button(&handle, &theme, "First"),
            button(&handle, &theme, "Middle"),
            button(&handle, &theme, "Last"),
        ];
        let before = semantic_snapshot(group.as_mut(), ctx, (1040.0, 720.0)).unwrap();
        let ids = before
            .nodes
            .iter()
            .filter(|n| n.role == SemanticRole::Button)
            .map(|n| n.id)
            .collect::<Vec<_>>();
        state.orientation.set(Orientation::Vertical);
        let after = semantic_snapshot(group.as_mut(), ctx, (1040.0, 720.0)).unwrap();
        near(group.root.get_size().1, 96.0);
        assert_eq!(
            after
                .nodes
                .iter()
                .filter(|n| n.role == SemanticRole::Button)
                .map(|n| n.id)
                .collect::<Vec<_>>(),
            ids
        );
        for n in after
            .nodes
            .iter()
            .filter(|n| n.role == SemanticRole::Button)
        {
            near(n.bounds.width, 180.0);
        }
        let middle = handle.item(keys[1]).unwrap().geometry();
        assert_eq!(middle.borders(1.0).top, 0.0);
        assert_eq!(middle.borders(1.0).left, 1.0);
        theme.style.set(Style::Vega);
        semantic_snapshot(group.as_mut(), ctx, (1040.0, 720.0)).unwrap();
        near(group.root.get_size().1, 108.0);
        assert_eq!(handle.item(keys[2]).unwrap().geometry().end_radius, 8.0);
        let replacement = ButtonGroupState::default();
        group.configure(&theme, &replacement, ButtonGroupProps::default());
        state.orientation.set(Orientation::Vertical);
        semantic_snapshot(group.as_mut(), ctx, (1040.0, 720.0)).unwrap();
        assert_eq!(
            handle.item(keys[0]).unwrap().geometry().orientation,
            Orientation::Horizontal
        );
        let mut small = ButtonGroup::build(ctx).unwrap();
        small.configure(&theme, &replacement, ButtonGroupProps::default());
        let t = theme.clone();
        let (key, _) = small
            .handle()
            .push_with::<Button, _>(move |b, c| {
                b.configure(
                    c,
                    &t,
                    ButtonProps {
                        label: "Single",
                        size: ButtonSize::Xs,
                        ..Default::default()
                    },
                    ButtonEvents::default(),
                )
            })
            .unwrap();
        semantic_snapshot(small.as_mut(), ctx, (1040.0, 720.0)).unwrap();
        let geometry = small.handle().item(key).unwrap().geometry();
        assert_eq!(geometry.corners(3.0, true).top_left, 8.0);
        assert_eq!(geometry.corners(3.0, true).top_right, 8.0);
    });
}
#[test]
fn text_input_and_button_share_the_official_fixed_width_without_a_second_content_copy() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        let mut group = ButtonGroup::build(ctx).unwrap();
        group.configure(
            &theme,
            &ButtonGroupState::default(),
            ButtonGroupProps::default(),
        );
        group.width(px(400.0));
        let handle = group.handle();
        let t = theme.clone();
        let prefix = handle
            .push_with::<ButtonGroupText, _>(move |v, _| {
                v.configure(
                    &t,
                    ButtonGroupTextProps {
                        text: "https://",
                        ..Default::default()
                    },
                )
            })
            .unwrap()
            .0;
        let value = InputState::new("example.com");
        value.read_only.set(true);
        let state = value.clone();
        let t = theme.clone();
        let input = handle
            .push_with::<Input, _>(move |v, c| {
                v.configure(
                    c,
                    &t,
                    &state,
                    InputProps {
                        accessible_name: "URL",
                        ..Default::default()
                    },
                    InputEvents::default(),
                )
            })
            .unwrap()
            .0;
        button(&handle, &theme, "Go");
        let s = semantic_snapshot(group.as_mut(), ctx, (1040.0, 720.0)).unwrap();
        near(group.root.get_size().0, 400.0);
        let input_node = s
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::TextField)
            .unwrap();
        near(input_node.bounds.width, 289.375);
        near(input_node.bounds.height, 32.0);
        assert_eq!(input_node.read_only, Some(true));
        assert!(handle.item(prefix).unwrap().geometry().first);
        assert!(!handle.item(input).unwrap().geometry().first);
        assert!(!handle.item(input).unwrap().geometry().last);
        group.width(px(100.0));
        let narrow = semantic_snapshot(group.as_mut(), ctx, (1040.0, 720.0)).unwrap();
        let input_node = narrow
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::TextField)
            .unwrap();
        near(input_node.bounds.width, 21.0);
        near(input_node.bounds.x, 70.703125);
    });
}
#[test]
fn non_slot_content_does_not_join_and_nested_groups_supply_the_source_gap() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut group = ButtonGroup::build(ctx).unwrap();
        group.configure(
            &theme,
            &ButtonGroupState::default(),
            ButtonGroupProps::default(),
        );
        let handle = group.handle();
        let plain = handle
            .push_plain_with::<Rect, _>(|rect, _| {
                rect.width(px(40.0)).height(px(20.0));
                Ok(())
            })
            .unwrap()
            .0;
        let first = button(&handle, &theme, "First");
        let t = theme.clone();
        let nested = handle
            .push_with::<ButtonGroup, _>(move |nested, _| {
                nested.configure(
                    &t,
                    &ButtonGroupState::default(),
                    ButtonGroupProps {
                        accessible_name: Some("Nested"),
                    },
                );
                button(&nested.handle(), &t, "Inside");
                Ok(())
            })
            .unwrap()
            .0;
        let s = semantic_snapshot(group.as_mut(), ctx, (1040.0, 720.0)).unwrap();
        assert!(!handle.item(plain).unwrap().geometry().joined);
        assert!(handle.item(first).unwrap().geometry().first);
        assert!(handle.item(nested).unwrap().geometry().last);
        let first = s
            .nodes
            .iter()
            .find(|n| n.name.as_deref() == Some("First"))
            .unwrap();
        let nested = s
            .nodes
            .iter()
            .find(|n| n.name.as_deref() == Some("Nested"))
            .unwrap();
        near(nested.bounds.x - first.bounds.x - first.bounds.width, 8.0);
    });
}
#[test]
fn separator_matches_official_state_variants_and_explicit_native_override() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut group = ButtonGroup::build(ctx).unwrap();
        group.configure(
            &theme,
            &ButtonGroupState::default(),
            ButtonGroupProps::default(),
        );
        let handle = group.handle();
        button(&handle, &theme, "A");
        let t = theme.clone();
        handle
            .push_with::<ButtonGroupSeparator, _>(move |s, _| {
                s.configure(&t, Default::default());
                s.automation_id("default");
                Ok(())
            })
            .unwrap();
        let t = theme.clone();
        handle
            .push_with::<ButtonGroupSeparator, _>(move |s, _| {
                s.configure(&t, Default::default());
                s.width(px(1.0)).automation_id("explicit");
                Ok(())
            })
            .unwrap();
        button(&handle, &theme, "B");
        let s = semantic_snapshot(group.as_mut(), ctx, (1040.0, 720.0)).unwrap();
        let parts = s
            .nodes
            .iter()
            .filter(|n| n.role == SemanticRole::Separator)
            .collect::<Vec<_>>();
        assert_eq!(parts.len(), 2);
        assert_eq!(
            parts[0].orientation,
            Some(gfx_ui_shadcn::gfx_ui::semantics::SemanticOrientation::Vertical)
        );
        near(parts[0].bounds.width, 1.0);
        near(parts[1].bounds.width, 1.0);
        near(parts[0].bounds.height, 30.0);
    });
}
#[test]
fn failed_replacements_are_atomic_and_observers_may_enqueue_next_commit_without_borrowing_widgets()
{
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut group = ButtonGroup::build(ctx).unwrap();
        group.configure(
            &theme,
            &ButtonGroupState::default(),
            ButtonGroupProps::default(),
        );
        let handle = group.handle();
        let first = button(&handle, &theme, "A");
        semantic_snapshot(group.as_mut(), ctx, (1040.0, 720.0)).unwrap();
        let (bad, ticket) = handle
            .replace_with::<Button, _>(first, |_, _| Err(anyhow::anyhow!("Rejected setup").into()))
            .unwrap();
        assert!(semantic_snapshot(group.as_mut(), ctx, (1040.0, 720.0)).is_err());
        assert!(matches!(
            ticket.outcome(),
            DynMutationOutcome::Rejected { .. }
        ));
        assert_eq!(handle.child_ids(), [first]);
        assert!(handle.item(bad).is_none());
        assert!(handle.item(first).unwrap().geometry().last);
        let added = Rc::new(Cell::new(false));
        let flag = added.clone();
        let h = handle.clone();
        let t = theme.clone();
        let _watch = handle.item(first).unwrap().watch_geometry(move |geometry| {
            if !geometry.last && !flag.replace(true) {
                button(&h, &t, "C");
            }
        });
        button(&handle, &theme, "B");
        semantic_snapshot(group.as_mut(), ctx, (1040.0, 720.0)).unwrap();
        assert!(added.get());
        semantic_snapshot(group.as_mut(), ctx, (1040.0, 720.0)).unwrap();
        assert_eq!(handle.child_ids().len(), 3);
        handle.clear().unwrap();
        let last = button(&handle, &theme, "After clear");
        semantic_snapshot(group.as_mut(), ctx, (1040.0, 720.0)).unwrap();
        assert_eq!(handle.child_ids(), [last]);
        assert!(handle.item(last).unwrap().geometry().first);
        assert!(handle.item(last).unwrap().geometry().last);
        let t = theme.clone();
        let retired = handle.item(last).unwrap();
        let replacement = handle
            .replace_with::<Button, _>(last, move |b, c| {
                b.configure(
                    c,
                    &t,
                    ButtonProps {
                        label: "Replacement",
                        ..Default::default()
                    },
                    ButtonEvents::default(),
                )
            })
            .unwrap()
            .0;
        semantic_snapshot(group.as_mut(), ctx, (1040.0, 720.0)).unwrap();
        assert_eq!(handle.child_ids(), [replacement]);
        assert!(handle.item(last).is_none());
        assert!(!retired.geometry().joined);
        let geometry = handle.item(replacement).unwrap().geometry();
        assert!(geometry.first && geometry.last);
    });
}
#[test]
fn actual_unmount_retires_group_sources_even_when_application_handles_survive() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let state = ButtonGroupState::default();
        let mut group = ButtonGroup::build(ctx).unwrap();
        group.configure(&theme, &state, ButtonGroupProps::default());
        let handle = group.handle();
        let key = button(&handle, &theme, "A");
        semantic_snapshot(group.as_mut(), ctx, (1040.0, 720.0)).unwrap();
        let item = handle.item(key).unwrap();
        let redraw = group.get_base().get_redraw_signal();
        group.drop_widget(ctx).unwrap();
        assert!(handle.child_ids().is_empty());
        assert!(!item.geometry().joined);
        redraw.set(false);
        state.orientation.set(Orientation::Vertical);
        theme.style.set(Style::Vega);
        assert!(!redraw.get());
        assert!(handle.clear().is_err());
    });
}

#[test]
fn hidden_slotted_children_still_participate_in_css_structural_joining() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut group = ButtonGroup::build(ctx).unwrap();
        group.configure(
            &theme,
            &ButtonGroupState::default(),
            ButtonGroupProps::default(),
        );
        let handle = group.handle();
        let t = theme.clone();
        let first = handle
            .push_with::<Button, _>(move |button, c| {
                button.configure(
                    c,
                    &t,
                    ButtonProps {
                        label: "Hidden",
                        ..Default::default()
                    },
                    ButtonEvents::default(),
                )?;
                button.visible(false);
                Ok(())
            })
            .unwrap()
            .0;
        let second = button(&handle, &theme, "Visible");
        semantic_snapshot(group.as_mut(), ctx, (1040.0, 720.0)).unwrap();
        assert!(handle.item(first).unwrap().geometry().first);
        assert!(!handle.item(second).unwrap().geometry().first);
        assert_eq!(
            handle.item(second).unwrap().geometry().borders(1.0).left,
            0.0
        );
    });
}
#[test]
fn failed_text_icon_replacement_keeps_the_original_content_and_native_nodes() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut text = ButtonGroupText::build(ctx).unwrap();
        text.configure(
            &theme,
            ButtonGroupTextProps {
                text: "Original",
                ..Default::default()
            },
        )
        .unwrap();
        let before = semantic_snapshot(text.as_mut(), ctx, (300.0, 100.0)).unwrap();
        assert!(
            text.configure(
                &theme,
                ButtonGroupTextProps {
                    text: "Replacement",
                    icon: Some("<svg invalid"),
                    ..Default::default()
                }
            )
            .is_err()
        );
        let after = semantic_snapshot(text.as_mut(), ctx, (300.0, 100.0)).unwrap();
        assert_eq!(before.nodes, after.nodes);
    });
}

#[test]
fn group_paint_observation_preserves_the_authored_focus_targets() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut group = ButtonGroup::build(ctx).unwrap();
        group.configure(
            &theme,
            &ButtonGroupState::default(),
            ButtonGroupProps::default(),
        );
        let handle = group.handle();
        let t = theme.clone();
        handle
            .push_with::<ButtonGroupText, _>(move |text, _| {
                text.configure(
                    &t,
                    ButtonGroupTextProps {
                        text: "Filter",
                        ..Default::default()
                    },
                )?;
                text.automation_id("text");
                Ok(())
            })
            .unwrap();
        let t = theme.clone();
        handle
            .push_with::<ButtonGroupSeparator, _>(move |line, _| {
                line.configure(&t, Default::default());
                line.automation_id("separator");
                Ok(())
            })
            .unwrap();
        handle
            .push_plain_with::<Rect, _>(|plain, _| {
                plain.width(px(24.)).height(px(32.)).automation_id("plain");
                Ok(())
            })
            .unwrap();
        handle
            .push_plain_with::<Rect, _>(|action, ctx| {
                action
                    .width(px(32.))
                    .height(px(32.))
                    .automation_id("authored");
                action
                    .semantic_role(SemanticRole::Button)
                    .accessible_name("Authored");
                action.on_focused(ctx, |_| Ok(()));
                action.on_activated(ctx, |_| Ok(()));
                Ok(())
            })
            .unwrap();
        button(&handle, &theme, "Next");
        let snapshot = semantic_snapshot(group.as_mut(), ctx, (480.0, 240.0)).unwrap();
        for (id, expected) in [
            ("text", false),
            ("separator", false),
            ("plain", false),
            ("authored", true),
        ] {
            let node = snapshot
                .nodes
                .iter()
                .find(|node| node.automation_id.as_deref() == Some(id))
                .unwrap();
            assert_eq!(node.focusable, expected, "{id}");
        }
        let next = snapshot
            .nodes
            .iter()
            .find(|node| node.name.as_deref() == Some("Next"))
            .unwrap();
        assert!(next.focusable && next.invokable);
    });
}

// The public recipe applies the same physical corners as the live group in both source variants.
#[test]
fn exported_button_group_recipe_preserves_connected_orientation_and_theme_metrics() {
    use gfx_ui_shadcn::{
        button_group::{ButtonGroupRecipe, button_group_variants},
        gfx_ui::lib::taffy::FlexDirection,
        theme::Tokens,
    };
    assert_eq!(
        ButtonGroupRecipe::default().flex_direction(),
        FlexDirection::Row
    );
    let tokens = Tokens::default();
    for (style, end_radius) in [(Style::Nova, 10.0), (Style::Vega, 8.0)] {
        for orientation in [Orientation::Horizontal, Orientation::Vertical] {
            let recipe = button_group_variants(orientation, style, tokens);
            assert_eq!(recipe.end_radius, end_radius);
            assert_eq!(recipe.member_gap(false), 0.0);
            assert_eq!(recipe.member_gap(true), 8.0);
            assert!(!recipe.member_geometry(None).joined);
            assert!(!recipe.member_geometry(Some((0, 0))).joined);
            assert!(!recipe.member_geometry(Some((usize::MAX, 2))).joined);
            let start = recipe.member_geometry(Some((0, 2)));
            let end = recipe.member_geometry(Some((1, 2)));
            assert_eq!(start.corners(end_radius, false).top_left, end_radius);
            assert_eq!(end.corners(end_radius, false).bottom_right, end_radius);
            assert_eq!(end.corners(end_radius, false).top_left, 0.0);
            let joined_border = end.borders(1.0);
            match orientation {
                Orientation::Horizontal => {
                    assert_eq!(recipe.flex_direction(), FlexDirection::Row);
                    assert_eq!((joined_border.left, joined_border.top), (0.0, 1.0));
                }
                Orientation::Vertical => {
                    assert_eq!(recipe.flex_direction(), FlexDirection::Column);
                    assert_eq!((joined_border.left, joined_border.top), (1.0, 0.0));
                }
            }
        }
    }
}
