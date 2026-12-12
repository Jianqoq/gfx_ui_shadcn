use super::*;
use gfx_ui::{
    elements::TextSelection,
    elements::{DynChildren, Rect},
    input::{Key, NamedKey},
    macros::component,
    testing::with_build_context,
};
#[component(hierarchy:root {a b c})]
struct Host {
    #[child]
    root: DynChildren,
    #[child]
    a: Rect,
    #[child]
    b: Rect,
    #[child]
    c: Rect,
}
fn nodes(ctx: &mut BuildContext, host: &mut Host, model: &Model<String>) -> Vec<Node<String>> {
    [
        (&mut host.a, "Apple", false),
        (&mut host.b, "Banana", true),
        (&mut host.c, "Blueberry", false),
    ]
    .into_iter()
    .map(|(root, value, disabled)| {
        Node::new(
            ctx,
            root.as_mut(),
            model,
            value.into(),
            value,
            StateCell::new(disabled),
        )
        .unwrap()
    })
    .collect()
}
pub(super) fn key(
    ctx: &BuildContext,
    model: &Model<String>,
    key: NamedKey,
    composing: bool,
) -> bool {
    let value = model.config().unwrap().state.input_value.get_ref().clone();
    let handled = model
        .key(crate::text_field::TextKeyInput {
            key: &Key::Named(key),
            modifiers: Default::default(),
            composing,
            repeat: false,
            value: &value,
            selection: TextSelection::default(),
        })
        .unwrap();
    apply_key_selection(ctx, model);
    handled
}

fn apply_key_selection(ctx: &BuildContext, model: &Model<String>) {
    if let Some(confirmation) = model.take_keyboard_confirmation() {
        confirmation
            .option
            .choose(
                ctx,
                Some(gfx_ui::interaction::component_event::ActivationSource::Keyboard),
            )
            .unwrap();
    }
}
fn type_query(model: &Model<String>, value: &str) -> anyhow::Result<bool> {
    let state = model.config()?.state;
    if model.editor_input(value)? {
        state.input_value.set(value.to_owned());
        Ok(true)
    } else {
        Ok(false)
    }
}
#[test]
fn virtual_navigation_includes_disabled_items_and_the_input_but_cannot_choose_disabled() {
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        let m = Model::new(ctx, host.root.as_ref()).unwrap();
        let state = ComboboxState::new(None::<String>);
        m.configure(ctx, &state, Default::default(), None, Some("en-US"))
            .unwrap();
        let n = nodes(ctx, &mut host, &m);
        m.prepare(ctx).unwrap();
        assert!(key(ctx, &m, NamedKey::ArrowDown, false));
        m.prepare(ctx).unwrap();
        assert_eq!(m.0.active.get_val(), Some(n[0].id()));
        key(ctx, &m, NamedKey::ArrowDown, false);
        assert_eq!(m.0.active.get_val(), Some(n[1].id()));
        assert!(key(ctx, &m, NamedKey::Enter, false));
        assert!(state.value.get_ref().is_empty());
        assert!(state.open.get_val());
        key(ctx, &m, NamedKey::ArrowDown, false);
        key(ctx, &m, NamedKey::ArrowDown, false);
        assert!(m.0.active.get_val().is_none());
        n[1].hover(true).unwrap();
        assert!(
            m.0.active.get_val().is_none(),
            "disabled source rows have pointer-events:none while remaining keyboard-navigable"
        );
        assert!(!key(ctx, &m, NamedKey::Home, false));
        assert!(!key(ctx, &m, NamedKey::End, false));
        assert!(key(ctx, &m, NamedKey::Enter, true));
        assert!(state.open.get_val());
        assert!(!key(ctx, &m, NamedKey::Enter, false));
        assert!(!state.open.get_val());
    });
}
#[test]
fn single_and_multiple_selection_query_close_and_clear_follow_the_browser_oracle() {
    for multiple in [false, true] {
        with_build_context(|ctx| {
            let mut host = Host::build(ctx).unwrap();
            let m = Model::new(ctx, host.root.as_ref()).unwrap();
            // These oracle phases contain an external editor; an unmounted Source Root defaults to popup input.
            m.0.input_inside_popup.set(false);
            let state = if multiple {
                ComboboxState::multiple_values(vec!["Apple".to_owned()])
            } else {
                ComboboxState::new(None::<String>)
            };
            m.configure(ctx, &state, Default::default(), None, Some("en-US"))
                .unwrap();
            let _n = nodes(ctx, &mut host, &m);
            m.prepare(ctx).unwrap();
            type_query(&m, "bl").unwrap();
            m.prepare(ctx).unwrap();
            assert_eq!(m.0.filtered.get_ref().as_slice(), ["Blueberry"]);
            assert!(m.0.active.get_val().is_none());
            key(ctx, &m, NamedKey::ArrowDown, false);
            key(ctx, &m, NamedKey::Enter, false);
            m.complete_close().unwrap();
            assert!(!state.open.get_val());
            assert!(state.selected(&"Blueberry".into()));
            assert_eq!(
                &*state.input_value.get_ref(),
                if multiple { "" } else { "Blueberry" }
            );
            m.clear(ComboboxChangeReason::ClearPress, None).unwrap();
            assert!(state.value.get_ref().is_empty());
            assert!(state.input_value.get_ref().is_empty());
        });
    }
}
#[test]
fn interrupted_exit_resets_the_multiple_popup_editor_as_in_the_browser() {
    let source: Vec<serde_json::Value> = serde_json::from_str(include_str!(
        "../../../tests/fixtures/combobox-motion-portal-query-browser.json"
    ))
    .unwrap();
    with_build_context(|ctx| {
        let host = Host::build(ctx).unwrap();
        let model = Model::new(ctx, host.root.as_ref()).unwrap();
        let state = ComboboxState::multiple_values(vec![]);
        let items = State::new(["Apple", "Banana", "Cherry"].map(str::to_owned).into());
        model
            .configure(ctx, &state, Default::default(), Some(&items), Some("en-US"))
            .unwrap();
        assert!(type_query(&model, "Ba").unwrap());
        for expected in source {
            let action = expected["action"].as_str().unwrap();
            match action {
                "filtered" => {}
                "closing" => assert!(key(ctx, &model, NamedKey::Escape, false)),
                "reopened-during-exit" => assert!(key(ctx, &model, NamedKey::ArrowDown, false)),
                _ => unreachable!(),
            }
            model.prepare(ctx).unwrap();
            assert_eq!(
                serde_json::json!(*state.input_value.get_ref()),
                expected["editor"],
                "{action}"
            );
            assert_eq!(
                serde_json::json!(*model.0.filtered.get_ref()),
                expected["options"],
                "{action}"
            );
        }
    });
}

#[test]
fn canceled_and_controlled_value_proposals_do_not_mutate_the_source_or_close_after_veto() {
    for controlled in [false, true] {
        with_build_context(|ctx| {
            let mut host = Host::build(ctx).unwrap();
            let m = Model::new(ctx, host.root.as_ref()).unwrap();
            let mut state = ComboboxState::new(None::<String>);
            if controlled {
                let value = state.value.clone();
                state = state.with_controlled_value(value);
            }
            state.open.set(true);
            let mut events = ComboboxEvents::default();
            if !controlled {
                events.on_value_change = Some(Rc::new(|e| {
                    e.cancel();
                    Ok(())
                }));
            }
            m.configure(ctx, &state, events, None, Some("en-US"))
                .unwrap();
            let n = nodes(ctx, &mut host, &m);
            m.prepare(ctx).unwrap();
            assert_eq!(n[0].choose(ctx, None).unwrap(), controlled);
            assert!(state.value.get_ref().is_empty());
            assert_eq!(state.open.get_val(), !controlled);
        });
    }
}
#[test]
fn callback_publication_and_retirement_win_over_an_older_choice() {
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        let m = Model::new(ctx, host.root.as_ref()).unwrap();
        let state = ComboboxState::new(None::<String>);
        state.open.set(true);
        let newer = state.value.clone();
        let events = ComboboxEvents {
            on_value_change: Some(Rc::new(move |_| {
                newer.set(ComboboxSelection::Single(Some("Newer".into())));
                Ok(())
            })),
            ..Default::default()
        };
        m.configure(ctx, &state, events, None, Some("en-US"))
            .unwrap();
        let n = nodes(ctx, &mut host, &m);
        m.prepare(ctx).unwrap();
        assert!(!n[0].choose(ctx, None).unwrap());
        assert!(state.selected(&"Newer".into()));
        assert!(state.input_value.get_ref().is_empty());
        assert!(state.open.get_val());
        let context = m.context();
        m.retire();
        assert!(context.state().is_err());
    });
}
#[test]
fn automatic_highlight_is_not_reapplied_over_each_keyboard_navigation_or_unrelated_update() {
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        let m = Model::new(ctx, host.root.as_ref()).unwrap();
        let state = ComboboxState::new(None::<String>);
        state.auto_highlight.set(AutoHighlight::Always);
        m.configure(ctx, &state, Default::default(), None, Some("en-US"))
            .unwrap();
        let n = nodes(ctx, &mut host, &m);
        m.prepare(ctx).unwrap();
        m.request_open(true, ComboboxChangeReason::InputPress, None)
            .unwrap();
        m.prepare(ctx).unwrap();
        assert_eq!(m.0.active.get_val(), Some(n[0].id()));
        key(ctx, &m, NamedKey::ArrowDown, false);
        m.prepare(ctx).unwrap();
        assert_eq!(m.0.active.get_val(), Some(n[1].id()));
        state.invalid.set(true);
        m.prepare(ctx).unwrap();
        assert_eq!(m.0.active.get_val(), Some(n[1].id()));
    });
}

#[test]
fn external_selection_publication_updates_single_query_without_opening_the_popup() {
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        let m = Model::new(ctx, host.root.as_ref()).unwrap();
        // These oracle phases contain an external editor; an unmounted Source Root defaults to popup input.
        m.0.input_inside_popup.set(false);
        let state = ComboboxState::new(None::<String>);
        m.configure(ctx, &state, Default::default(), None, Some("en-US"))
            .unwrap();
        let _nodes = nodes(ctx, &mut host, &m);
        m.prepare(ctx).unwrap();
        state
            .value
            .set(ComboboxSelection::Single(Some("Blueberry".into())));
        m.prepare(ctx).unwrap();
        assert_eq!(&*state.input_value.get_ref(), "Blueberry");
        assert!(!state.open.get_val());
    });
}

#[test]
fn virtual_highlight_and_invalid_paint_changes_do_not_rerun_the_items_filter() {
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        let m = Model::new(ctx, host.root.as_ref()).unwrap();
        let count = Rc::new(Cell::new(0usize));
        let calls = count.clone();
        let state = ComboboxState::new(None::<String>).with_filter(move |value, query| {
            calls.set(calls.get() + 1);
            value.contains(query)
        });
        m.configure(ctx, &state, Default::default(), None, Some("en-US"))
            .unwrap();
        let _nodes = nodes(ctx, &mut host, &m);
        m.prepare(ctx).unwrap();
        m.request_open(true, ComboboxChangeReason::InputPress, None)
            .unwrap();
        m.prepare(ctx).unwrap();
        let before = count.get();
        key(ctx, &m, NamedKey::ArrowDown, false);
        m.prepare(ctx).unwrap();
        state.invalid.set(true);
        m.prepare(ctx).unwrap();
        assert_eq!(
            count.get(),
            before,
            "virtual focus and paint flags are not filter dependencies"
        );
        type_query(&m, "Blue").unwrap();
        m.prepare(ctx).unwrap();
        assert!(count.get() > before);
        assert_eq!(m.0.filtered.get_ref().as_slice(), ["Blueberry"]);
    });
}

#[test]
fn highlighted_callback_indexes_the_filtered_collection() {
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        let m = Model::new(ctx, host.root.as_ref()).unwrap();
        let state = ComboboxState::new(None::<String>);
        let seen = Rc::new(RefCell::new(Vec::new()));
        let log = seen.clone();
        m.configure(
            ctx,
            &state,
            ComboboxEvents {
                on_item_highlighted: Some(Rc::new(move |value, details| {
                    log.borrow_mut().push((value.cloned(), details.index));
                    Ok(())
                })),
                ..Default::default()
            },
            None,
            Some("en-US"),
        )
        .unwrap();
        let _nodes = nodes(ctx, &mut host, &m);
        m.prepare(ctx).unwrap();
        type_query(&m, "Blue").unwrap();
        m.prepare(ctx).unwrap();
        key(ctx, &m, NamedKey::ArrowDown, false);
        assert_eq!(
            seen.borrow().last(),
            Some(&(Some("Blueberry".to_owned()), Some(0)))
        );
    });
}

#[test]
fn selected_highlight_waits_for_items_when_the_list_mounts_before_its_children() {
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        let m = Model::new(ctx, host.root.as_ref()).unwrap();
        let state = ComboboxState::new(Some("Apple".to_owned()));
        m.configure(ctx, &state, Default::default(), None, Some("en-US"))
            .unwrap();
        // A retained list can mount one frame before its queued native item factories.
        m.0.list.set(Some(host.id()));
        m.request_open(true, ComboboxChangeReason::InputPress, None)
            .unwrap();
        m.prepare(ctx).unwrap();
        assert!(m.0.active.get_val().is_none());
        let n = nodes(ctx, &mut host, &m);
        m.prepare(ctx).unwrap();
        assert_eq!(m.0.active.get_val(), Some(n[0].id()));
        key(ctx, &m, NamedKey::ArrowDown, false);
        state.invalid.set(true);
        m.prepare(ctx).unwrap();
        assert_eq!(
            m.0.active.get_val(),
            Some(n[1].id()),
            "opening must settle once, without resetting later navigation"
        );
    });
}

#[test]
fn chip_remove_preserves_a_different_highlight_and_clears_only_the_removed_option() {
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        let model = Model::new(ctx, host.root.as_ref()).unwrap();
        let state =
            ComboboxState::multiple_values(vec!["Apple".to_owned(), "Blueberry".to_owned()]);
        model
            .configure(ctx, &state, Default::default(), None, Some("en-US"))
            .unwrap();
        let rows = nodes(ctx, &mut host, &model);
        model.prepare(ctx).unwrap();
        model
            .set_active(Some(rows[2].id()), ComboboxChangeReason::Keyboard, None)
            .unwrap();
        assert!(
            model
                .remove_at(0, ComboboxChangeReason::ChipRemove, None)
                .unwrap()
        );
        assert_eq!(state.value.get_ref().values(), &["Blueberry".to_owned()]);
        assert_eq!(
            model.0.active.get_val(),
            Some(rows[2].id()),
            "removing Apple must not erase the Blueberry highlight"
        );
        assert!(
            model
                .remove_at(0, ComboboxChangeReason::ChipRemove, None)
                .unwrap()
        );
        assert!(model.0.active.get_val().is_none());
    });
}

#[test]
fn keyboard_chip_deletion_clears_highlight_and_respects_read_only_and_cancelled_selection() {
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        let model = Model::new(ctx, host.root.as_ref()).unwrap();
        let state =
            ComboboxState::multiple_values(vec!["Apple".to_owned(), "Blueberry".to_owned()]);
        let cancel = Rc::new(Cell::new(false));
        let cancelled = cancel.clone();
        model
            .configure(
                ctx,
                &state,
                ComboboxEvents {
                    on_value_change: Some(Rc::new(move |event| {
                        if cancelled.get() {
                            event.cancel();
                        }
                        Ok(())
                    })),
                    ..Default::default()
                },
                None,
                Some("en-US"),
            )
            .unwrap();
        let rows = nodes(ctx, &mut host, &model);
        model.prepare(ctx).unwrap();
        model
            .set_active(Some(rows[2].id()), ComboboxChangeReason::Keyboard, None)
            .unwrap();
        state.read_only.set(true);
        assert!(
            !model
                .remove_at(0, ComboboxChangeReason::ChipRemove, None)
                .unwrap()
        );
        assert_eq!(model.0.active.get_val(), Some(rows[2].id()));
        state.read_only.set(false);
        cancel.set(true);
        assert!(
            !model
                .remove_at(0, ComboboxChangeReason::None, None)
                .unwrap()
        );
        assert_eq!(state.value.get_ref().values().len(), 2);
        assert!(model.0.active.get_val().is_none());
        cancel.set(false);
        assert!(
            model
                .remove_at(0, ComboboxChangeReason::None, None)
                .unwrap()
        );
        assert_eq!(state.value.get_ref().values(), &["Blueberry".to_owned()]);
        assert!(
            !model
                .remove_at(4, ComboboxChangeReason::ChipRemove, None)
                .unwrap()
        );
    });
}

#[test]
fn chip_remove_cannot_overwrite_selection_published_from_the_comparison_callback() {
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        let model = Model::new(ctx, host.root.as_ref()).unwrap();
        let state =
            ComboboxState::multiple_values(vec!["Apple".to_owned(), "Blueberry".to_owned()]);
        let selection = state.value.clone();
        let publish = Rc::new(Cell::new(false));
        let armed = publish.clone();
        let state = state.with_comparison(move |left, right| {
            if armed.replace(false) {
                selection.set(ComboboxSelection::Multiple(vec!["Café".to_owned()]));
            }
            left == right
        });
        model
            .configure(ctx, &state, Default::default(), None, Some("en-US"))
            .unwrap();
        let rows = nodes(ctx, &mut host, &model);
        model.prepare(ctx).unwrap();
        model
            .set_active(Some(rows[2].id()), ComboboxChangeReason::Keyboard, None)
            .unwrap();
        publish.set(true);
        assert!(
            !model
                .remove_at(0, ComboboxChangeReason::ChipRemove, None)
                .unwrap(),
            "a newer explicit selection supersedes the old removal"
        );
        assert_eq!(state.value.get_ref().values(), &["Café".to_owned()]);
    });
}

#[test]
fn chip_delete_cannot_overwrite_selection_published_from_the_highlight_callback() {
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        let model = Model::new(ctx, host.root.as_ref()).unwrap();
        let state =
            ComboboxState::multiple_values(vec!["Apple".to_owned(), "Blueberry".to_owned()]);
        let selection = state.value.clone();
        let publish = Rc::new(Cell::new(false));
        let armed = publish.clone();
        model
            .configure(
                ctx,
                &state,
                ComboboxEvents {
                    on_item_highlighted: Some(Rc::new(move |_, _| {
                        if armed.replace(false) {
                            selection.set(ComboboxSelection::Multiple(vec!["Café".to_owned()]));
                        }
                        Ok(())
                    })),
                    ..Default::default()
                },
                None,
                Some("en-US"),
            )
            .unwrap();
        let rows = nodes(ctx, &mut host, &model);
        model.prepare(ctx).unwrap();
        model
            .set_active(Some(rows[2].id()), ComboboxChangeReason::Keyboard, None)
            .unwrap();
        publish.set(true);
        assert!(
            !model
                .remove_at(0, ComboboxChangeReason::None, None)
                .unwrap(),
            "highlight callbacks may supersede an old deletion too"
        );
        assert_eq!(state.value.get_ref().values(), &["Café".to_owned()]);
    });
}

#[test]
fn source_render_disabled_override_accepts_editor_queries_and_clear_without_opening() {
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        let model = Model::new(ctx, host.root.as_ref()).unwrap();
        model.0.input_inside_popup.set(false);
        let state = ComboboxState::new(Some("Blueberry".to_owned()));
        let events = Rc::new(RefCell::new(Vec::new()));
        let query_events = events.clone();
        let value_events = events.clone();
        model
            .configure(
                ctx,
                &state,
                ComboboxEvents {
                    on_input_value_change: Some(Rc::new(move |event| {
                        query_events.borrow_mut().push(('i', event.reason));
                        Ok(())
                    })),
                    on_value_change: Some(Rc::new(move |event| {
                        value_events.borrow_mut().push(('v', event.reason));
                        Ok(())
                    })),
                    ..Default::default()
                },
                None,
                Some("en-US"),
            )
            .unwrap();
        let _nodes = nodes(ctx, &mut host, &model);
        model.prepare(ctx).unwrap();
        events.borrow_mut().clear();
        state.disabled.set(true);
        assert!(
            type_query(&model, "Ap").unwrap(),
            "native editor availability is resolved by the render boundary, not Root query policy"
        );
        assert!(!state.open.get_val());
        assert!(state.selected(&"Blueberry".into()));
        assert!(type_query(&model, "").unwrap());
        assert!(state.value.get_ref().is_empty());
        assert!(!state.open.get_val());
        assert_eq!(
            &*events.borrow(),
            &[
                ('i', ComboboxChangeReason::InputChange),
                ('i', ComboboxChangeReason::InputChange),
                ('v', ComboboxChangeReason::InputClear),
                ('i', ComboboxChangeReason::InputClear),
            ]
        );
    });
}

#[test]
fn typed_selected_label_search_ends_the_bypass_in_both_input_placements() {
    for inside in [false, true] {
        with_build_context(|ctx| {
            let mut host = Host::build(ctx).unwrap();
            let model = Model::new(ctx, host.root.as_ref()).unwrap();
            model.0.input_inside_popup.set(inside);
            let state = ComboboxState::new(Some("Blueberry".to_owned()));
            model
                .configure(ctx, &state, Default::default(), None, Some("en-US"))
                .unwrap();
            let _nodes = nodes(ctx, &mut host, &model);
            model.prepare(ctx).unwrap();
            assert_eq!(
                model.0.filtered.get_ref().len(),
                3,
                "initial selection text is not a typed search, including with a popup input"
            );
            type_query(&model, "Blue").unwrap();
            type_query(&model, "Blueberry").unwrap();
            model.prepare(ctx).unwrap();
            assert_eq!(
                model.0.filtered.get_ref().as_slice(),
                ["Blueberry"],
                "typing the selected label must filter in either placement"
            );
            for space in [' ', '\u{00a0}', '\u{feff}', '\u{2003}'] {
                let raw = format!("{space}Blueberry{space}");
                type_query(&model, &raw).unwrap();
                model.prepare(ctx).unwrap();
                assert_eq!(model.0.filtered.get_ref().as_slice(), ["Blueberry"]);
                assert_eq!(
                    &*state.input_value.get_ref(),
                    &raw,
                    "trim the filter query, never the native editor text"
                );
            }
            model
                .request_open(false, ComboboxChangeReason::EscapeKey, None)
                .unwrap();
            model.complete_close().unwrap();
            model.prepare(ctx).unwrap();
            assert_eq!(
                model.0.filtered.get_ref().len(),
                3,
                "close completion resets the search session even with unchanged selected text"
            );
        });
    }
}

#[test]
fn custom_filter_receives_the_effective_source_query() {
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        let model = Model::new(ctx, host.root.as_ref()).unwrap();
        let queries = Rc::new(RefCell::new(Vec::new()));
        let observed = queries.clone();
        let state =
            ComboboxState::new(Some("Blueberry".to_owned())).with_filter(move |_, query| {
                observed.borrow_mut().push(query.to_owned());
                true
            });
        model
            .configure(ctx, &state, Default::default(), None, Some("en-US"))
            .unwrap();
        let _nodes = nodes(ctx, &mut host, &model);
        model.prepare(ctx).unwrap();
        assert!(!queries.borrow().is_empty());
        assert!(
            queries.borrow().iter().all(String::is_empty),
            "Source passes the bypass query to custom filters as well as the default filter"
        );
        queries.borrow_mut().clear();
        type_query(&model, " bl ").unwrap();
        model.prepare(ctx).unwrap();
        assert!(!queries.borrow().is_empty());
        assert!(queries.borrow().iter().all(|query| query == "bl"));
    });
}
#[test]
fn filter_query_trims_ecmascript_whitespace_without_changing_editor_state() {
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        let model = Model::new(ctx, host.root.as_ref()).unwrap();
        let state = ComboboxState::new(None::<String>);
        model
            .configure(ctx, &state, Default::default(), None, Some("en-US"))
            .unwrap();
        let _nodes = nodes(ctx, &mut host, &model);
        for space in [' ', '\u{00a0}', '\u{feff}', '\u{2003}'] {
            let raw = format!("{space}Apple{space}");
            type_query(&model, &raw).unwrap();
            model.prepare(ctx).unwrap();
            assert_eq!(model.0.filtered.get_ref().as_slice(), ["Apple"]);
            assert_eq!(&*state.input_value.get_ref(), &raw);
        }
        type_query(&model, "\u{0085}Apple\u{0085}").unwrap();
        model.prepare(ctx).unwrap();
        assert!(
            model.0.filtered.get_ref().is_empty(),
            "ECMAScript does not trim NEL, unlike Rust str::trim"
        );
    });
}

#[test]
fn navigation_and_enter_wait_for_real_rows_in_the_latest_filtered_collection() {
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        let model = Model::new(ctx, host.root.as_ref()).unwrap();
        model.0.input_inside_popup.set(false);
        let state = ComboboxState::new(None::<String>);
        let items = State::new(vec![
            "Apple".to_owned(),
            "Banana".to_owned(),
            "Blueberry".to_owned(),
        ]);
        model
            .configure(ctx, &state, Default::default(), Some(&items), Some("en-US"))
            .unwrap();
        model.prepare(ctx).unwrap();
        type_query(&model, "bl").unwrap();
        model.prepare(ctx).unwrap();
        assert!(key(ctx, &model, NamedKey::ArrowDown, false));
        assert!(
            key(ctx, &model, NamedKey::Enter, false),
            "Enter belongs to pending navigation while real native rows commit"
        );
        let _nodes = nodes(ctx, &mut host, &model);
        model.prepare(ctx).unwrap();
        apply_key_selection(ctx, &model);
        assert!(state.selected(&"Blueberry".into()));
        assert!(!state.open.get_val());
    });
}

#[test]
fn a_newer_edit_or_session_change_cancels_pending_option_confirmation() {
    for change in [
        "edit",
        "close",
        "external-close-reopen",
        "external-query",
        "external-selection",
        "reconfigure",
        "disable",
        "retire",
    ] {
        with_build_context(|ctx| {
            let mut host = Host::build(ctx).unwrap();
            let model = Model::new(ctx, host.root.as_ref()).unwrap();
            let state = ComboboxState::new(None::<String>);
            let items = State::new(vec!["Apple".to_owned(), "Blueberry".to_owned()]);
            model
                .configure(ctx, &state, Default::default(), Some(&items), Some("en-US"))
                .unwrap();
            model.prepare(ctx).unwrap();
            type_query(&model, "bl").unwrap();
            model.prepare(ctx).unwrap();
            key(ctx, &model, NamedKey::ArrowDown, false);
            key(ctx, &model, NamedKey::Enter, false);
            assert!(model.0.pending_enter.get().is_some());
            match change {
                "edit" => {
                    type_query(&model, "ap").unwrap();
                }
                "close" => {
                    model
                        .request_open(false, ComboboxChangeReason::EscapeKey, None)
                        .unwrap();
                }
                "external-query" => state.input_value.set("ap".into()),
                "external-selection" => state
                    .value
                    .set(ComboboxSelection::Single(Some("Apple".into()))),
                "external-close-reopen" => {
                    state.open.set(false);
                    state.open.set(true);
                }
                "reconfigure" => {
                    model
                        .configure(ctx, &state, Default::default(), Some(&items), Some("en-US"))
                        .unwrap();
                }
                "disable" => state.disabled.set(true),
                "retire" => model.retire(),
                _ => unreachable!(),
            }
            if change != "retire" {
                let _nodes = nodes(ctx, &mut host, &model);
                model.prepare(ctx).unwrap();
                apply_key_selection(ctx, &model);
            }
            if change == "external-selection" {
                assert!(state.selected(&"Apple".into()), "newer selection must win");
            } else {
                assert!(
                    state.value.get_ref().is_empty(),
                    "obsolete confirmation after {change}"
                );
            }
            assert!(model.0.pending_enter.get().is_none());
        });
    }
}

#[test]
fn a_queued_keyboard_confirmation_requires_the_original_option_and_session() {
    for change in ["query", "open", "active", "option", "rebind", "disabled"] {
        with_build_context(|ctx| {
            let mut host = Host::build(ctx).unwrap();
            let model = Model::new(ctx, host.root.as_ref()).unwrap();
            let state = ComboboxState::new(None::<String>);
            model
                .configure(ctx, &state, Default::default(), None, Some("en-US"))
                .unwrap();
            let options = nodes(ctx, &mut host, &model);
            let payload = State::new("Apple".to_owned());
            options[0].bind_value(&payload);
            model.prepare(ctx).unwrap();
            assert!(key(ctx, &model, NamedKey::ArrowDown, false));
            model.prepare(ctx).unwrap();
            assert_eq!(model.active_node().unwrap().id(), options[0].id());
            assert!(
                model
                    .key(crate::text_field::TextKeyInput {
                        key: &Key::Named(NamedKey::Enter),
                        modifiers: Default::default(),
                        composing: false,
                        repeat: false,
                        value: "",
                        selection: TextSelection::default(),
                    })
                    .unwrap()
            );
            let queued = model.take_keyboard_confirmation().unwrap();
            assert!(queued.is_current());
            match change {
                "query" => state.input_value.set("Another".into()),
                "open" => {
                    state.open.set(false);
                    state.open.set(true);
                }
                "active" => {
                    for index in [2, 0] {
                        model
                            .set_active(
                                Some(options[index].id()),
                                ComboboxChangeReason::Keyboard,
                                None,
                            )
                            .unwrap();
                    }
                }
                "option" => {
                    options[0].retire();
                    let replacement = Node::new(
                        ctx,
                        host.a.as_ref(),
                        &model,
                        "Alternate".into(),
                        "Alternate",
                        StateCell::new(false),
                    )
                    .unwrap();
                    assert_eq!(replacement.id(), queued.option.id());
                    model
                        .set_active(Some(replacement.id()), ComboboxChangeReason::Keyboard, None)
                        .unwrap();
                }
                "rebind" => payload.set("Alternate".into()),
                "disabled" => {
                    state.disabled.set(true);
                    state.disabled.set(false);
                }
                _ => unreachable!(),
            }
            assert!(!queued.is_current(), "obsolete activation after {change}");
            assert!(state.value.get_ref().is_empty());
        });
    }
}

#[test]
fn grid_preserves_the_editor_caret_until_there_is_a_highlight() {
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        let model = Model::new(ctx, host.root.as_ref()).unwrap();
        let state = ComboboxState::new(None::<String>);
        state.grid.set(true);
        model
            .configure(ctx, &state, Default::default(), None, Some("en-US"))
            .unwrap();
        let items = nodes(ctx, &mut host, &model);
        model.prepare(ctx).unwrap();

        assert!(!key(ctx, &model, NamedKey::ArrowDown, false));
        assert!(!state.open.get_val());
        assert!(!key(ctx, &model, NamedKey::ArrowLeft, false));
        state.open.set(true);
        model.prepare(ctx).unwrap();

        assert!(!key(ctx, &model, NamedKey::ArrowRight, false));
        assert!(model.active_node().is_none());
        assert!(key(ctx, &model, NamedKey::ArrowDown, false));
        assert_eq!(model.0.active.get_val(), Some(items[0].id()));
        assert!(key(ctx, &model, NamedKey::ArrowRight, false));
        assert_eq!(model.0.active.get_val(), Some(items[1].id()));
        assert!(key(ctx, &model, NamedKey::Enter, false));
        assert!(state.open.get_val());
        assert!(state.value.get_ref().is_empty());
    });
}
