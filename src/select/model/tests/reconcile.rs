//! Collection-size reconciliation is a source-driven value proposal, not an item activation.
use super::*;
// The Rect fixture does not own SelectItem wrappers; retain the returned nodes for its mounted registrations.
fn setup(
    ctx: &mut BuildContext,
    state: &SelectState<String>,
    events: SelectEvents<String>,
) -> (Box<Host>, Model<String>, Vec<Node<String>>) {
    let mut host = Host::build(ctx).unwrap();
    let model = Model::new(ctx, host.root.as_ref()).unwrap();
    model.configure(ctx, state, events).unwrap();
    let nodes = members(ctx, &mut host, &model);
    model.prepare(ctx).unwrap();
    (host, model, nodes)
}
#[test]
fn removing_current_single_value_proposes_the_roots_initial_value_then_null() {
    with_build_context(|ctx| {
        let state = SelectState::new(Some("apple".to_owned()));
        let events = Rc::new(RefCell::new(Vec::new()));
        let output = events.clone();
        let (host, model, _nodes) = setup(
            ctx,
            &state,
            SelectEvents {
                on_value_change: Some(Rc::new(move |value, event| {
                    output.borrow_mut().push((value.clone(), event.reason));
                    Ok(())
                })),
                ..Default::default()
            },
        );
        state
            .value
            .set(SelectSelection::Single(Some("blueberry".into())));
        model.prepare(ctx).unwrap();
        ctx.tree.remove_child(host.root.id(), host.d.id()).unwrap();
        model.prepare(ctx).unwrap();
        assert_eq!(
            *state.value.get_ref(),
            SelectSelection::Single(Some("apple".into()))
        );
        ctx.tree.remove_child(host.root.id(), host.a.id()).unwrap();
        model.prepare(ctx).unwrap();
        assert_eq!(*state.value.get_ref(), SelectSelection::Single(None));
        assert_eq!(
            *events.borrow(),
            vec![
                (
                    SelectSelection::Single(Some("apple".into())),
                    SelectChangeReason::None
                ),
                (SelectSelection::Single(None), SelectChangeReason::None),
            ]
        );
    });
}
#[test]
fn multiple_reconciliation_filters_missing_values_and_clears_the_last_values() {
    with_build_context(|ctx| {
        let state =
            SelectState::multiple(vec!["apple".into(), "banana".into(), "blueberry".into()]);
        let (host, model, _nodes) = setup(ctx, &state, SelectEvents::default());
        ctx.tree.remove_child(host.root.id(), host.c.id()).unwrap();
        model.prepare(ctx).unwrap();
        assert_eq!(
            *state.value.get_ref(),
            SelectSelection::Multiple(vec!["apple".into(), "blueberry".into()])
        );
        ctx.tree.set_children(host.root.id(), &[]).unwrap();
        model.prepare(ctx).unwrap();
        assert_eq!(*state.value.get_ref(), SelectSelection::Multiple(vec![]));
    });
}
#[test]
fn directional_comparison_proposes_retained_projections_once_after_a_registry_size_change() {
    with_build_context(|ctx| {
        let selection = SelectSelection::<String>::Multiple(vec![
            "stored-apple".into(),
            "stored-banana".into(),
        ]);
        let state = SelectState::controlled(State::new(selection.clone())).with_comparison(
            |item, selected| selected.strip_prefix("stored-") == Some(item.as_str()),
        );
        let events = Rc::new(RefCell::new(Vec::new()));
        let output = events.clone();
        let (host, model, _nodes) = setup(
            ctx,
            &state,
            SelectEvents {
                on_value_change: Some(Rc::new(move |value, event| {
                    output.borrow_mut().push((value.clone(), event.reason));
                    Ok(())
                })),
                ..Default::default()
            },
        );
        assert!(events.borrow().is_empty());
        ctx.tree.remove_child(host.root.id(), host.d.id()).unwrap();
        model.prepare(ctx).unwrap();
        model.prepare(ctx).unwrap();
        assert_eq!(*state.value.get_ref(), selection);
        assert_eq!(
            *events.borrow(),
            vec![(selection, SelectChangeReason::None)]
        );
    });
}

#[test]
fn controlled_and_canceled_reconciliation_propose_once_per_size_change_without_forcing_values() {
    for controlled in [false, true] {
        with_build_context(|ctx| {
            let state = if controlled {
                SelectState::controlled(State::new(SelectSelection::Single(Some(
                    "apple".to_owned(),
                ))))
            } else {
                SelectState::new(Some("apple".to_owned()))
            };
            let events = Rc::new(RefCell::new(Vec::new()));
            let output = events.clone();
            let (host, model, _nodes) = setup(
                ctx,
                &state,
                SelectEvents {
                    on_value_change: Some(Rc::new(move |value, event| {
                        output.borrow_mut().push(value.clone());
                        if !controlled {
                            event.cancel();
                        }
                        Ok(())
                    })),
                    ..Default::default()
                },
            );
            state
                .value
                .set(SelectSelection::Single(Some("blueberry".into())));
            model.prepare(ctx).unwrap();
            ctx.tree.remove_child(host.root.id(), host.d.id()).unwrap();
            model.prepare(ctx).unwrap();
            model.prepare(ctx).unwrap();
            assert_eq!(
                *state.value.get_ref(),
                SelectSelection::Single(Some("blueberry".into()))
            );
            assert_eq!(
                *events.borrow(),
                vec![SelectSelection::Single(Some("apple".into()))]
            );
            ctx.tree.remove_child(host.root.id(), host.a.id()).unwrap();
            model.prepare(ctx).unwrap();
            assert_eq!(events.borrow().last(), Some(&SelectSelection::Single(None)));
            assert_eq!(events.borrow().len(), 2);
        });
    }
}
#[test]
fn disabled_and_readonly_roots_still_reconcile_removed_values() {
    for readonly in [false, true] {
        with_build_context(|ctx| {
            let state = SelectState::new(Some("apple".to_owned()));
            let (host, model, _nodes) = setup(ctx, &state, SelectEvents::default());
            state
                .value
                .set(SelectSelection::Single(Some("blueberry".into())));
            state.disabled.set(!readonly);
            state.read_only.set(readonly);
            model.prepare(ctx).unwrap();
            ctx.tree.remove_child(host.root.id(), host.d.id()).unwrap();
            model.prepare(ctx).unwrap();
            assert_eq!(
                *state.value.get_ref(),
                SelectSelection::Single(Some("apple".into()))
            );
        });
    }
}

#[test]
fn a_missing_controlled_selection_keeps_its_registered_numeric_slot_for_opening() {
    with_build_context(|ctx| {
        let state = SelectState::controlled(State::new(SelectSelection::Single(Some(
            "apple".to_owned(),
        ))));
        let (host, model, _nodes) = setup(ctx, &state, SelectEvents::default());
        state
            .value
            .set(SelectSelection::Single(Some("banana".to_owned())));
        model.prepare(ctx).unwrap();
        ctx.tree.remove_child(host.root.id(), host.c.id()).unwrap();
        model.prepare(ctx).unwrap();
        state.open.set(true);
        model.prepare(ctx).unwrap();
        model.finish_initial_layout(ctx.tree, false);
        model.prepare(ctx).unwrap();
        assert_eq!(
            model.active().get_val(),
            Some(host.d.id()),
            "the official controlled list retains slot 2, now occupied by the next item"
        );
        assert!(host.d.interaction_handle().is_tab_stop());
    });
}
#[test]
fn the_active_numeric_slot_survives_an_empty_collection_without_requesting_new_focus() {
    with_build_context(|ctx| {
        let state = SelectState::new(None::<String>);
        state.open.set(true);
        let (host, model, nodes) = setup(ctx, &state, SelectEvents::default());
        model.highlight(&nodes[2]);
        ctx.tree.set_children(host.root.id(), &[]).unwrap();
        model.prepare(ctx).unwrap();
        ctx.tree
            .set_children(host.root.id(), &[host.a.id(), host.b.id(), host.d.id()])
            .unwrap();
        model.prepare(ctx).unwrap();
        assert_eq!(model.active().get_val(), Some(host.d.id()));
        assert!(host.d.interaction_handle().is_tab_stop());
        assert_eq!(
            model.take_focus(),
            None,
            "mapping a retained numeric slot must not move actual focus"
        );
    });
}

#[test]
fn an_equal_size_replacement_does_not_propose_value_maintenance() {
    with_build_context(|ctx| {
        let state = SelectState::new(Some("blueberry".to_owned()));
        let called = Rc::new(Cell::new(false));
        let callback = called.clone();
        let (host, model, _nodes) = setup(
            ctx,
            &state,
            SelectEvents {
                on_value_change: Some(Rc::new(move |_, _| {
                    callback.set(true);
                    Ok(())
                })),
                ..Default::default()
            },
        );
        let mut replacement = Rect::build(ctx).unwrap();
        let _node = Node::new(
            ctx,
            replacement.as_mut(),
            &model,
            "dragonfruit".into(),
            "Dragonfruit".into(),
            StateCell::new(false),
        )
        .unwrap();
        ctx.tree
            .set_children(
                host.root.id(),
                &[host.a.id(), host.b.id(), host.c.id(), replacement.id()],
            )
            .unwrap();
        model.prepare(ctx).unwrap();
        assert!(!called.get());
        assert!(
            state.selected(&"blueberry".into()),
            "the source only reconciles on a registry size change"
        );
    });
}
#[test]
fn callback_reconfiguration_keeps_the_original_fallback_and_explicit_publications_win() {
    for external in [false, true] {
        with_build_context(|ctx| {
            let state = SelectState::new(Some("apple".to_owned()));
            let (host, model, _nodes) = setup(ctx, &state, SelectEvents::default());
            state
                .value
                .set(SelectSelection::Single(Some("blueberry".into())));
            model.prepare(ctx).unwrap();
            let parent = state.clone();
            model
                .configure(
                    ctx,
                    &state,
                    SelectEvents {
                        on_value_change: Some(Rc::new(move |next, _| {
                            assert_eq!(next, &SelectSelection::Single(Some("apple".to_owned())));
                            if external {
                                parent
                                    .value
                                    .set(SelectSelection::Single(Some("banana".into())));
                            }
                            Ok(())
                        })),
                        ..Default::default()
                    },
                )
                .unwrap();
            ctx.tree.remove_child(host.root.id(), host.d.id()).unwrap();
            model.prepare(ctx).unwrap();
            assert!(state.selected(&if external { "banana" } else { "apple" }.to_owned()));
        });
    }
}
#[test]
fn custom_comparison_falls_back_to_the_owned_initial_value_not_the_registered_object() {
    #[derive(Clone, Debug, PartialEq)]
    struct Value {
        id: usize,
        label: &'static str,
    }
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        let model = Model::new(ctx, host.root.as_ref()).unwrap();
        let initial = Value {
            id: 1,
            label: "original",
        };
        let state = SelectState::with_serializers(
            SelectSelection::Single(Some(initial.clone())),
            |v: &Value| v.label.to_owned(),
            |v| v.id.to_string(),
        )
        .with_comparison(|a, b| a.id == b.id);
        model
            .configure(ctx, &state, SelectEvents::default())
            .unwrap();
        let _a = Node::new(
            ctx,
            host.a.as_mut(),
            &model,
            Value {
                id: 1,
                label: "registered",
            },
            "A".into(),
            StateCell::new(false),
        )
        .unwrap();
        let _b = Node::new(
            ctx,
            host.b.as_mut(),
            &model,
            Value {
                id: 2,
                label: "second",
            },
            "B".into(),
            StateCell::new(false),
        )
        .unwrap();
        model.prepare(ctx).unwrap();
        state.value.set(SelectSelection::Single(Some(Value {
            id: 2,
            label: "external",
        })));
        model.prepare(ctx).unwrap();
        ctx.tree.remove_child(host.root.id(), host.b.id()).unwrap();
        model.prepare(ctx).unwrap();
        assert_eq!(
            *state.value.get_ref(),
            SelectSelection::Single(Some(initial))
        );
    });
}

#[test]
fn forced_open_disabled_and_readonly_items_never_commit_or_close() {
    for readonly in [false, true] {
        with_build_context(|ctx| {
            let state = SelectState::new(Some("apple".to_owned()));
            state.open.set(true);
            let called = Rc::new(Cell::new(false));
            let callback = called.clone();
            let (_host, model, nodes) = setup(
                ctx,
                &state,
                SelectEvents {
                    on_open_change: Some(Rc::new(move |_, _| {
                        callback.set(true);
                        Ok(())
                    })),
                    ..Default::default()
                },
            );
            state.disabled.set(!readonly);
            state.read_only.set(readonly);
            model.prepare(ctx).unwrap();
            assert!(
                !model
                    .choose(&nodes[2], SelectChangeReason::ItemPress, None)
                    .unwrap()
            );
            assert!(
                state.open.get_val(),
                "an unavailable root rejects the entire item activation, including close"
            );
            assert!(!called.get());
            assert!(state.selected(&"apple".into()));
        });
    }
}
#[test]
fn retirement_in_value_maintenance_does_not_commit_or_republish_parts() {
    with_build_context(|ctx| {
        let state = SelectState::new(Some("apple".to_owned()));
        let (host, model, nodes) = setup(ctx, &state, SelectEvents::default());
        state
            .value
            .set(SelectSelection::Single(Some("blueberry".into())));
        model.prepare(ctx).unwrap();
        let owner = model.context();
        model
            .configure(
                ctx,
                &state,
                SelectEvents {
                    on_value_change: Some(Rc::new(move |_, _| {
                        owner.model()?.retire();
                        Ok(())
                    })),
                    ..Default::default()
                },
            )
            .unwrap();
        model.popup_focused(true);
        let view = model.view();
        ctx.tree.remove_child(host.root.id(), host.d.id()).unwrap();
        model.prepare(ctx).unwrap();
        assert_eq!(
            *state.value.get_ref(),
            SelectSelection::Single(Some("blueberry".into()))
        );
        assert!(
            !view.popup_focus_visible.get_val(),
            "retired parts must withdraw their focus appearance"
        );
        assert!(model.state().is_err());
        assert!(nodes.iter().all(|node| !node.alive()));
    });
}

#[test]
fn reconfiguring_a_retained_item_value_republishes_its_selected_registration() {
    with_build_context(|ctx| {
        let state = SelectState::new(Some("apple".to_owned()));
        state.open.set(true);
        let (mut host, model, nodes) = setup(ctx, &state, SelectEvents::default());
        state
            .value
            .set(SelectSelection::Single(Some("dragonfruit".into())));
        model.prepare(ctx).unwrap();
        nodes[3].retire();
        let replacement = Node::new(
            ctx,
            host.d.as_mut(),
            &model,
            "dragonfruit".into(),
            "Dragonfruit".into(),
            StateCell::new(false),
        )
        .unwrap();
        model.prepare(ctx).unwrap();
        assert_eq!(
            model.active().get_val(),
            Some(replacement.id()),
            "changing Item value reruns its registration effect even at the same native ID and slot"
        );
        assert_eq!(model.take_focus(), Some(replacement.id()));
    });
}

#[test]
fn replacing_comparison_or_selection_mode_reruns_the_item_registration_effects() {
    for comparison in [false, true] {
        with_build_context(|ctx| {
            let state = SelectState::new(Some("apple".to_owned()));
            state.open.set(true);
            let (_host, model, nodes) = setup(ctx, &state, SelectEvents::default());
            model.highlight(&nodes[3]);
            if comparison {
                let replaced = state
                    .clone()
                    .with_comparison(|item, value| item == "banana" && value == "apple");
                model
                    .configure(ctx, &replaced, SelectEvents::default())
                    .unwrap();
            } else {
                state
                    .value
                    .set(SelectSelection::Multiple(vec!["banana".into()]));
            }
            model.prepare(ctx).unwrap();
            assert_eq!(
                model.active().get_val(),
                Some(nodes[2].id()),
                "Item registration depends on the comparison and selection mode, as well as its numeric index"
            );
            assert_eq!(model.take_focus(), Some(nodes[2].id()));
        });
    }
}

#[test]
fn unavailable_trigger_input_cannot_close_a_forced_open_root_but_dismissal_still_can() {
    for read_only in [false, true] {
        with_build_context(|ctx| {
            let state = SelectState::new(Some("apple".to_owned()));
            state.open.set(true);
            let (_host, model, _nodes) = setup(ctx, &state, SelectEvents::default());
            state.disabled.set(!read_only);
            state.read_only.set(read_only);
            assert!(
                !model
                    .toggle_trigger(Some(ActivationSource::Keyboard))
                    .unwrap()
            );
            assert!(
                state.open.get_val(),
                "Root unavailable guards a trigger toggle in both directions"
            );
            assert!(
                model
                    .request_open(false, SelectChangeReason::OutsidePress, None)
                    .unwrap()
            );
            assert!(
                !state.open.get_val(),
                "Escape/outside/application close remains a separate policy"
            );
        });
    }
}
