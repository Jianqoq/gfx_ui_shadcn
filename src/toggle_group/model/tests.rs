use super::*;
use crate::toggle_group::Orientation;
#[test]
fn single_and_multiple_selection_preserve_source_order_and_deselect() {
    let current = vec!["a".into(), "b".into(), "a".into()];
    assert_eq!(selection(&current, "c", true, false), vec!["c"]);
    assert!(selection(&current, "a", false, false).is_empty());
    assert_eq!(
        selection(&current, "c", true, true),
        vec!["a", "b", "a", "c"]
    );
    assert_eq!(selection(&current, "a", false, true), vec!["b", "a"]);
    assert_eq!(selection(&[], "a", false, true), Vec::<String>::new());
}
fn fixture(
    ctx: &mut gfx_ui::build::BuildContext,
) -> (
    Box<super::super::ToggleGroup>,
    ToggleGroupState,
    ToggleState,
    Member,
) {
    use crate::{
        theme::Theme,
        toggle::{ToggleEvents, ToggleProps},
        toggle_group::{ToggleGroup, ToggleGroupProps},
    };
    use gfx_ui::build::Widget;
    let theme = Theme::default();
    let mut group = ToggleGroup::build(ctx).unwrap();
    let state = ToggleGroupState {
        direction: Some(StateCell::new(crate::direction::Direction::Ltr)),
        ..Default::default()
    };
    group
        .configure(
            &theme,
            &state,
            ToggleGroupProps::default(),
            ToggleGroupEvents::default(),
        )
        .unwrap();
    let own = ToggleState::default();
    for name in ["a", "b"] {
        let state = if name == "a" {
            own.clone()
        } else {
            ToggleState::default()
        };
        let theme = theme.clone();
        group
            .handle()
            .push_with(name, move |item, c| {
                item.configure(
                    c,
                    &theme,
                    &state,
                    ToggleProps {
                        label: name,
                        ..Default::default()
                    },
                    ToggleEvents::default(),
                )
            })
            .unwrap();
    }
    gfx_ui::testing::semantic_snapshot(group.as_mut(), ctx, (400.0, 200.0)).unwrap();
    let item = group.model.items()[0].1.clone();
    (group, state, own, item)
}
#[test]
fn cancellation_and_callback_errors_preserve_shared_selection_in_both_phases() {
    gfx_ui::testing::with_build_context(|ctx| {
        let (group, state, own, item) = fixture(ctx);
        let model = &group.model;
        for veto_item in [true, false] {
            let count = Cell::new(0);
            assert!(
                !model
                    .propose(
                        &item,
                        &own,
                        || true,
                        |change| {
                            count.set(count.get() + 1);
                            Ok(if matches!(change, Proposed::Item(_)) == veto_item {
                                ChangeDecision::Cancel
                            } else {
                                ChangeDecision::Accept
                            })
                        }
                    )
                    .unwrap()
            );
            assert_eq!(count.get(), if veto_item { 1 } else { 2 });
            assert!(state.value.get_ref().is_empty());
            assert!(!item.pressed());
            assert!(
                model
                    .propose(
                        &item,
                        &own,
                        || true,
                        |change| {
                            if matches!(change, Proposed::Item(_)) == veto_item {
                                Err(anyhow::anyhow!("callback failed"))
                            } else {
                                Ok(ChangeDecision::Accept)
                            }
                        }
                    )
                    .is_err()
            );
            assert!(state.value.get_ref().is_empty());
        }
    });
}
#[test]
fn item_callback_precedes_group_and_explicit_controlled_values_supersede_the_proposal() {
    gfx_ui::testing::with_build_context(|ctx| {
        let (group, state, own, item) = fixture(ctx);
        let phases = RefCell::new(Vec::<String>::new());
        assert!(
            group
                .model
                .propose(
                    &item,
                    &own,
                    || true,
                    |change| {
                        match change {
                            Proposed::Item(pressed) => {
                                assert!(pressed);
                                phases.borrow_mut().push("item".into());
                                state.value.set(vec!["b".into()]);
                            }
                            Proposed::Group(value) => {
                                assert_eq!(value, ["a"]);
                                phases.borrow_mut().push("group".into());
                            }
                        }
                        Ok(ChangeDecision::Accept)
                    }
                )
                .unwrap()
        );
        assert_eq!(*phases.borrow(), ["item", "group"]);
        assert_eq!(*state.value.get_ref(), ["b"]);
        assert!(!item.pressed());
    });
}
#[test]
fn accepted_group_callbacks_keep_the_proposal_when_they_disable_item_or_root() {
    gfx_ui::testing::with_build_context(|ctx| {
        for in_item in [true, false] {
            for disable_root in [true, false] {
                let (group, state, own, item) = fixture(ctx);
                let phases = RefCell::new(Vec::new());
                assert!(
                    group
                        .model
                        .propose(
                            &item,
                            &own,
                            || true,
                            |change| {
                                let item_phase = matches!(change, Proposed::Item(_));
                                phases.borrow_mut().push(item_phase);
                                if item_phase == in_item {
                                    if disable_root {
                                        state.disabled.set(true);
                                    } else {
                                        own.disabled.set(true);
                                    }
                                }
                                Ok(ChangeDecision::Accept)
                            }
                        )
                        .unwrap()
                );
                assert_eq!(*phases.borrow(), [true, false]);
                assert_eq!(*state.value.get_ref(), ["a"]);
            }
        }
    });
}
#[test]
fn retiring_or_replacing_an_owner_cancels_inflight_group_commits() {
    gfx_ui::testing::with_build_context(|ctx| {
        let (group, state, own, item) = fixture(ctx);
        let model = &group.model;
        let live = Cell::new(true);
        assert!(
            !model
                .propose(
                    &item,
                    &own,
                    || live.get(),
                    |change| {
                        assert!(matches!(change, Proposed::Item(_)));
                        live.set(false);
                        Ok(ChangeDecision::Accept)
                    }
                )
                .unwrap()
        );
        let next = ToggleGroupState::default();
        next.value.set(vec!["b".into()]);
        assert!(
            !model
                .propose(
                    &item,
                    &own,
                    || true,
                    |change| {
                        assert!(matches!(change, Proposed::Item(_)));
                        model.configure(
                            &next,
                            ToggleGroupProps::default(),
                            ToggleGroupEvents::default(),
                        );
                        model.refresh();
                        Ok(ChangeDecision::Accept)
                    }
                )
                .unwrap()
        );
        assert!(state.value.get_ref().is_empty());
        assert_eq!(*next.value.get_ref(), ["b"]);
        assert!(
            !model
                .propose(
                    &item,
                    &own,
                    || true,
                    |change| {
                        assert!(matches!(change, Proposed::Item(_)));
                        model.retire();
                        Ok(ChangeDecision::Accept)
                    }
                )
                .unwrap()
        );
        assert_eq!(*next.value.get_ref(), ["b"]);
    });
}
#[test]
fn native_navigation_preserves_pinned_axis_rtl_loop_and_disabled_skipping() {
    use gfx_ui::input::NamedKey::*;
    gfx_ui::testing::with_build_context(|ctx| {
        let (group, state, own, a) = fixture(ctx);
        let model = &group.model;
        let b = model.items()[1].1.clone();
        assert_eq!(model.target(ArrowLeft), b.element());
        state.loop_focus.set(false);
        assert_eq!(model.target(ArrowLeft), None);
        assert_eq!(model.target(End), b.element());
        model.focus(b.key().unwrap(), true);
        assert_eq!(model.target(Home), a.element());
        model.focus(a.key().unwrap(), true);
        state.orientation.set(Orientation::Vertical);
        assert_eq!(model.target(ArrowDown), None);
        assert_eq!(model.target(ArrowRight), b.element());
        state
            .direction
            .as_ref()
            .unwrap()
            .set(crate::direction::Direction::Rtl);
        assert_eq!(model.target(ArrowLeft), b.element());
        own.disabled.set(true);
        assert_eq!(model.target(Home), b.element());
        model.focus(b.key().unwrap(), true);
        assert_eq!(model.target(Home), None);
    });
}

#[test]
fn retired_group_releases_change_handler_captures_even_if_the_group_is_retained() {
    let captured = Rc::new(());
    let weak = Rc::downgrade(&captured);
    let model = Model::default();
    model.configure(
        &ToggleGroupState::default(),
        ToggleGroupProps::default(),
        ToggleGroupEvents::new(move |_, _| {
            let _ = captured.as_ref();
            Ok(ChangeDecision::Accept)
        }),
    );
    assert!(weak.upgrade().is_some());
    model.retire();
    assert!(weak.upgrade().is_none());
}

#[test]
fn empty_values_resolve_to_distinct_member_values_and_deselect_independently() {
    use crate::theme::Theme;
    use crate::toggle::ToggleProps;
    use gfx_ui::{build::Widget, testing::semantic_snapshot};
    gfx_ui::testing::with_build_context(|ctx| {
        let theme = Theme::default();
        let mut group = super::super::ToggleGroup::build(ctx).unwrap();
        let state = ToggleGroupState::default();
        state.multiple.set(true);
        state.value.set(vec![String::new()]);
        group
            .configure(
                &theme,
                &state,
                ToggleGroupProps::default(),
                ToggleGroupEvents::default(),
            )
            .unwrap();
        let own = ToggleState::default();
        let handle = group.handle();
        for name in ["First", "Second"] {
            let theme = theme.clone();
            let own = own.clone();
            handle
                .push_with("", move |item, c| {
                    item.configure(
                        c,
                        &theme,
                        &own,
                        ToggleProps {
                            label: name,
                            ..Default::default()
                        },
                        ToggleEvents::default(),
                    )
                })
                .unwrap();
        }
        semantic_snapshot(group.as_mut(), ctx, (400.0, 200.0)).unwrap();
        let [(first_id, first), (_, second)] = group.model.items().try_into().ok().unwrap();
        assert!(!first.value().is_empty());
        assert!(!second.value().is_empty());
        assert_ne!(first.value(), second.value());
        assert!(!first.pressed() && !second.pressed());
        state.value.set(Vec::new());

        assert!(
            group
                .model
                .propose(&first, &own, || true, |_| Ok(ChangeDecision::Accept))
                .unwrap()
        );
        assert!(first.pressed());
        assert!(!second.pressed());
        assert!(
            group
                .model
                .propose(&second, &own, || true, |_| Ok(ChangeDecision::Accept))
                .unwrap()
        );
        assert_eq!(*state.value.get_ref(), [first.value(), second.value()]);

        handle.move_child(first_id, 1).unwrap();
        semantic_snapshot(group.as_mut(), ctx, (400.0, 200.0)).unwrap();
        assert_eq!(*state.value.get_ref(), [first.value(), second.value()]);
        assert!(
            group
                .model
                .propose(&first, &own, || true, |_| Ok(ChangeDecision::Accept))
                .unwrap()
        );
        assert_eq!(*state.value.get_ref(), [second.value()]);
        assert!(!first.pressed());
        assert!(second.pressed());
    });
}
