use super::*;

#[test]
fn controlled_final_focus_uses_the_dispatched_close_until_a_new_opening() {
    use crate::select::SelectFocusInteraction;
    use gfx_ui::interaction::PointerDevice;

    with_build_context(|ctx| {
        let host = Host::build(ctx).unwrap();
        let m = Model::new(ctx, host.root.as_ref()).unwrap();
        let open = StateCell::new(true);
        let state = SelectState::new(Some("banana".to_owned())).with_controlled_open(open.clone());
        m.configure(ctx, &state, SelectEvents::default()).unwrap();
        let interaction = Some(SelectFocusInteraction::Pointer(PointerDevice::Touch));
        assert!(
            m.request_open_with_focus(
                false,
                SelectChangeReason::OutsidePress,
                None,
                Some(CloseFocus::new(interaction)),
            )
            .unwrap()
        );
        assert!(m.view().open.get_val());
        open.set(false);
        assert_eq!(m.close_focus().interaction, interaction);

        open.set(true);
        assert!(
            m.request_open(false, SelectChangeReason::ItemPress, None)
                .unwrap()
        );
        open.set(false);
        assert_eq!(m.close_focus().interaction, None);
    });
}

#[test]
fn controlled_touch_opening_keeps_its_placement_until_the_committed_close() {
    use gfx_ui::input::MouseButton;

    with_build_context(|ctx| {
        let host = Host::build(ctx).unwrap();
        let m = Model::new(ctx, host.root.as_ref()).unwrap();
        let open = StateCell::new(false);
        let state = SelectState::new(Some("banana".to_owned())).with_controlled_open(open.clone());
        m.configure(ctx, &state, SelectEvents::default()).unwrap();
        let pointer = ActivationSource::Pointer {
            x: 10.,
            y: 20.,
            button: MouseButton::Left,
            modifiers: Default::default(),
        };

        assert!(m.toggle_touch_trigger(pointer).unwrap());
        assert!(!m.view().open.get_val());
        state.required.set(true);
        open.set(true);
        let bindings = Bindings::default();
        m.register_popup(host.b.id(), host.b.id(), true, &bindings);
        assert!(m.opened_by_touch());
        assert!(!m.popup_aligned());
        assert!(m.toggle_touch_trigger(pointer).unwrap());
        assert!(
            m.opened_by_touch(),
            "controlled close has not been published"
        );

        open.set(false);
        assert!(!m.opened_by_touch());
        assert!(m.toggle_trigger(Some(ActivationSource::Keyboard)).unwrap());
        open.set(true);
        m.register_popup(host.c.id(), host.c.id(), true, &bindings);
        assert!(m.popup_aligned());
    });
}
#[test]
fn focus_opening_starts_a_new_search_before_space_or_the_next_character() {
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        let m = Model::new(ctx, host.root.as_ref()).unwrap();
        let state = SelectState::new(Some("banana".to_owned()));
        m.configure(ctx, &state, SelectEvents::default()).unwrap();
        let nodes = members(ctx, &mut host, &m);
        m.prepare(ctx).unwrap();
        let now = Instant::now();
        m.typeahead_at('b', now).unwrap();
        assert!(state.selected(&"blueberry".into()));
        state.open.set(true);
        m.prepare(ctx).unwrap();
        assert_eq!(
            m.character(
                &gfx_ui::input::Key::Named(NamedKey::Space),
                gfx_ui::input::ModifiersState::empty()
            ),
            None,
            "opening must reset before deciding whether Space continues typing"
        );
        m.typeahead_at('a', now + Duration::from_millis(16))
            .unwrap();
        assert_eq!(m.active().get_val(), Some(nodes[0].id()));
    });
}
#[test]
fn focus_only_the_open_highlighted_item_joins_the_tab_order_including_disabled_navigation() {
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        let m = Model::new(ctx, host.root.as_ref()).unwrap();
        let state = SelectState::new(Some("banana".to_owned()));
        state.open.set(true);
        m.configure(ctx, &state, SelectEvents::default()).unwrap();
        let nodes = members(ctx, &mut host, &m);
        m.prepare(ctx).unwrap();
        m.finish_initial_layout(ctx.tree, false);
        m.prepare(ctx).unwrap();
        assert!(host.c.interaction_handle().is_tab_stop());
        assert!(!host.a.interaction_handle().is_tab_stop());
        m.highlight(&nodes[1]);
        m.prepare(ctx).unwrap();
        assert!(host.b.interaction_handle().is_tab_stop());
        assert!(!host.c.interaction_handle().is_tab_stop());
        state.open.set(false);
        m.prepare(ctx).unwrap();
        assert!(!host.b.interaction_handle().is_tab_stop());
    });
}

#[test]
fn focus_closed_retained_content_withdraws_alignment_before_the_next_trigger_press() {
    with_build_context(|ctx| {
        let host = Host::build(ctx).unwrap();
        let m = Model::new(ctx, host.root.as_ref()).unwrap();
        let state = SelectState::new(Some("banana".to_owned()));
        m.configure(ctx, &state, SelectEvents::default()).unwrap();
        let bindings = Bindings::default();
        m.register_popup(host.b.id(), host.b.id(), true, &bindings);
        assert!(
            !m.popup_aligned(),
            "a force-mounted closed portal is not actively aligned"
        );
        state.open.set(true);
        m.set_popup_aligned(true);
        state.open.set(false);
        assert!(
            !m.popup_aligned(),
            "closed retained geometry cannot close a fresh pointer opening on focus"
        );
    });
}

#[test]
fn focus_origin_drives_reverse_portal_exit_without_changing_scripted_or_modality_only_focus() {
    use gfx_ui::interaction::component_event::{FocusOrigin, Focused};
    for (origin, aligned, modality, expected) in [
        (
            FocusOrigin::KeyboardNavigation { reverse: true },
            true,
            false,
            vec![SelectChangeReason::FocusOut, SelectChangeReason::None],
        ),
        (
            FocusOrigin::KeyboardNavigation { reverse: true },
            false,
            false,
            vec![SelectChangeReason::FocusOut],
        ),
        (
            FocusOrigin::Programmatic,
            true,
            false,
            vec![SelectChangeReason::None],
        ),
        (FocusOrigin::Programmatic, false, false, vec![]),
        (
            FocusOrigin::Pointer,
            true,
            false,
            vec![SelectChangeReason::None],
        ),
        (FocusOrigin::Programmatic, true, true, vec![]),
    ] {
        with_build_context(|ctx| {
            let host = Host::build(ctx).unwrap();
            let m = Model::new(ctx, host.root.as_ref()).unwrap();
            let state = SelectState::new(Some("banana".to_owned()));
            state.open.set(true);
            let log = Rc::new(RefCell::new(Vec::new()));
            let out = log.clone();
            m.configure(
                ctx,
                &state,
                SelectEvents {
                    on_open_change: Some(Rc::new(move |_, e| {
                        out.borrow_mut().push(e.reason);
                        Ok(())
                    })),
                    ..Default::default()
                },
            )
            .unwrap();
            m.0.trigger.set(Some(host.a.id()));
            m.register_popup(host.c.id(), host.c.id(), aligned, &Bindings::default());
            m.trigger_focused(
                ctx,
                Focused {
                    id: host.a.id(),
                    related_target: Some(if modality { host.a.id() } else { host.c.id() }),
                    origin,
                    focus_visible: true,
                },
            )
            .unwrap();
            assert_eq!(*log.borrow(), expected);
        });
    }
}

#[test]
fn focus_reverse_exit_preserves_controlled_open_and_independent_cancellation() {
    use gfx_ui::interaction::component_event::{FocusOrigin, Focused};
    for (controlled, cancel_focus_out, cancel_none, open) in [
        (true, false, false, true),
        (false, true, false, false),
        (false, false, true, false),
        (false, true, true, true),
    ] {
        with_build_context(|ctx| {
            let host = Host::build(ctx).unwrap();
            let m = Model::new(ctx, host.root.as_ref()).unwrap();
            let mut state = SelectState::new(Some("banana".to_owned()));
            state.controlled_open = controlled;
            state.open.set(true);
            let log = Rc::new(RefCell::new(Vec::new()));
            let out = log.clone();
            m.configure(
                ctx,
                &state,
                SelectEvents {
                    on_open_change: Some(Rc::new(move |_, e| {
                        out.borrow_mut().push(e.reason);
                        if (e.reason == SelectChangeReason::FocusOut && cancel_focus_out)
                            || (e.reason == SelectChangeReason::None && cancel_none)
                        {
                            e.cancel();
                        }
                        Ok(())
                    })),
                    ..Default::default()
                },
            )
            .unwrap();
            m.0.trigger.set(Some(host.a.id()));
            m.register_popup(host.c.id(), host.c.id(), true, &Bindings::default());
            m.trigger_focused(
                ctx,
                Focused {
                    id: host.a.id(),
                    related_target: Some(host.c.id()),
                    origin: FocusOrigin::KeyboardNavigation { reverse: true },
                    focus_visible: true,
                },
            )
            .unwrap();
            assert_eq!(
                *log.borrow(),
                vec![SelectChangeReason::FocusOut, SelectChangeReason::None]
            );
            assert_eq!(state.open.get_val(), open);
        });
    }
}
#[test]
fn focus_retirement_during_a_reverse_exit_suppresses_followup_callbacks_and_mount_requests() {
    use gfx_ui::interaction::component_event::{FocusOrigin, Focused};
    with_build_context(|ctx| {
        let host = Host::build(ctx).unwrap();
        let m = Model::new(ctx, host.root.as_ref()).unwrap();
        let state = SelectState::new(Some("banana".to_owned()));
        state.open.set(true);
        let context = m.context();
        let log = Rc::new(RefCell::new(Vec::new()));
        let out = log.clone();
        m.configure(
            ctx,
            &state,
            SelectEvents {
                on_open_change: Some(Rc::new(move |_, e| {
                    out.borrow_mut().push(e.reason);
                    context.model()?.retire();
                    Ok(())
                })),
                ..Default::default()
            },
        )
        .unwrap();
        m.0.trigger.set(Some(host.a.id()));
        m.register_popup(host.c.id(), host.c.id(), true, &Bindings::default());
        m.trigger_focused(
            ctx,
            Focused {
                id: host.a.id(),
                related_target: Some(host.c.id()),
                origin: FocusOrigin::KeyboardNavigation { reverse: true },
                focus_visible: true,
            },
        )
        .unwrap();
        assert_eq!(*log.borrow(), vec![SelectChangeReason::FocusOut]);
        assert!(!m.0.force_mount.get_val());
        assert!(m.state().is_err());
    });
}

#[test]
fn reveal_requests_are_one_shot_and_retire_with_focus_close_and_configuration() {
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        let m = Model::new(ctx, host.root.as_ref()).unwrap();
        let state = SelectState::new(Some("banana".to_owned()));
        state.open.set(true);
        m.configure(ctx, &state, SelectEvents::default()).unwrap();
        let nodes = members(ctx, &mut host, &m);
        m.prepare(ctx).unwrap();
        m.highlight(&nodes[2]);
        m.focus_received(&nodes[2], true);
        assert_eq!(m.take_reveal(), Some(nodes[2].id()));
        assert_eq!(m.take_reveal(), None);
        m.focus_received(&nodes[2], true);
        m.clear_highlight();
        assert_eq!(m.take_reveal(), None);
        m.highlight(&nodes[2]);
        m.focus_received(&nodes[2], true);
        state.open.set(false);
        assert_eq!(m.take_reveal(), None);
        state.open.set(true);
        m.highlight(&nodes[2]);
        m.focus_received(&nodes[2], true);
        m.configure(ctx, &state, SelectEvents::default()).unwrap();
        assert_eq!(m.take_reveal(), None);
    });
}

#[test]
fn keyboard_navigation_reveals_even_when_the_dom_focus_owner_would_not_change() {
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        let m = Model::new(ctx, host.root.as_ref()).unwrap();
        let state = SelectState::new(Some("apple".to_owned()));
        state.open.set(true);
        m.configure(ctx, &state, SelectEvents::default()).unwrap();
        let nodes = members(ctx, &mut host, &m);
        m.prepare(ctx).unwrap();
        m.clear_highlight();
        assert_eq!(
            m.navigate(ctx.tree, Some(nodes[0].id()), NamedKey::Home),
            Some(nodes[0].id())
        );
        assert_eq!(m.active().get_val(), Some(nodes[0].id()));
        assert_eq!(m.take_reveal(), Some(nodes[0].id()));
    });
}

#[test]
fn changing_the_selected_items_registered_index_retargets_open_focus_and_reveal() {
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        let model = Model::new(ctx, host.root.as_ref()).unwrap();
        let state = SelectState::new(Some("banana".to_owned()));
        state.open.set(true);
        model
            .configure(ctx, &state, SelectEvents::default())
            .unwrap();
        let nodes = members(ctx, &mut host, &model);
        model.prepare(ctx).unwrap();
        model.clear_highlight();
        ctx.tree
            .set_children(
                host.root.id(),
                &[host.c.id(), host.a.id(), host.b.id(), host.d.id()],
            )
            .unwrap();
        model.prepare(ctx).unwrap();
        assert_eq!(model.active().get_val(), Some(nodes[2].id()));
        assert_eq!(model.take_reveal(), Some(nodes[2].id()));
        assert_eq!(model.take_focus(), Some(nodes[2].id()));
        assert_eq!(model.take_focus(), None);
    });
}

#[test]
fn unrelated_reorders_and_closed_index_changes_do_not_steal_focus() {
    for open in [false, true] {
        with_build_context(|ctx| {
            let mut host = Host::build(ctx).unwrap();
            let model = Model::new(ctx, host.root.as_ref()).unwrap();
            let state = SelectState::new(Some("banana".to_owned()));
            state.open.set(open);
            model
                .configure(ctx, &state, SelectEvents::default())
                .unwrap();
            let nodes = members(ctx, &mut host, &model);
            model.prepare(ctx).unwrap();
            if open {
                model.highlight(&nodes[0]);
                nodes[0].focused().set(true);
            }
            let order = if open {
                [host.b.id(), host.a.id(), host.c.id(), host.d.id()]
            } else {
                [host.c.id(), host.a.id(), host.b.id(), host.d.id()]
            };
            ctx.tree.set_children(host.root.id(), &order).unwrap();
            model.prepare(ctx).unwrap();
            assert_eq!(model.take_focus(), None);
            assert_eq!(model.take_reveal(), None);
            if open {
                assert_eq!(model.active().get_val(), Some(nodes[1].id()));
                assert!(
                    nodes[0].focused().get_val(),
                    "a remapped tab stop must not move actual focus"
                );
            }
        });
    }
}

#[test]
fn registered_index_survives_configuration_and_closed_value_changes() {
    for closed_change in [false, true] {
        with_build_context(|ctx| {
            let mut host = Host::build(ctx).unwrap();
            let model = Model::new(ctx, host.root.as_ref()).unwrap();
            let state = SelectState::new(Some(
                if closed_change { "apple" } else { "banana" }.to_owned(),
            ));
            state.open.set(!closed_change);
            model
                .configure(ctx, &state, SelectEvents::default())
                .unwrap();
            let nodes = members(ctx, &mut host, &model);
            model.prepare(ctx).unwrap();
            if closed_change {
                state
                    .value
                    .set(SelectSelection::Single(Some("banana".to_owned())));
                model.prepare(ctx).unwrap();
                state.open.set(true);
                model.prepare(ctx).unwrap();
            } else {
                model
                    .configure(ctx, &state, SelectEvents::default())
                    .unwrap();
                model.prepare(ctx).unwrap();
            }
            model.highlight(&nodes[0]);
            ctx.tree
                .set_children(
                    host.root.id(),
                    &[host.b.id(), host.a.id(), host.c.id(), host.d.id()],
                )
                .unwrap();
            model.prepare(ctx).unwrap();
            assert_eq!(
                model.active().get_val(),
                Some(nodes[1].id()),
                "the unchanged active numeric slot remaps without a new focus request"
            );
            assert_eq!(model.take_focus(), None);
            assert_eq!(model.take_reveal(), None);
        });
    }
}
