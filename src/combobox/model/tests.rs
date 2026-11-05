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
            StateCell::new(disabled),
        )
        .unwrap()
    })
    .collect()
}
fn key(model: &Model<String>, key: NamedKey, composing: bool) -> bool {
    let value = model.config().unwrap().state.input_value.get_ref().clone();
    model
        .key(crate::text_field::TextKeyInput {
            key: &Key::Named(key),
            modifiers: Default::default(),
            composing,
            value: &value,
            selection: TextSelection::default(),
        })
        .unwrap()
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
        assert!(key(&m, NamedKey::ArrowDown, false));
        m.prepare(ctx).unwrap();
        assert_eq!(m.0.active.get_val(), Some(n[0].id()));
        key(&m, NamedKey::ArrowDown, false);
        assert_eq!(m.0.active.get_val(), Some(n[1].id()));
        assert!(key(&m, NamedKey::Enter, false));
        assert!(state.value.get_ref().is_empty());
        assert!(state.open.get_val());
        key(&m, NamedKey::ArrowDown, false);
        key(&m, NamedKey::ArrowDown, false);
        assert!(m.0.active.get_val().is_none());
        n[1].hover(true).unwrap();
        assert!(
            m.0.active.get_val().is_none(),
            "disabled source rows have pointer-events:none while remaining keyboard-navigable"
        );
        assert!(!key(&m, NamedKey::Home, false));
        assert!(!key(&m, NamedKey::End, false));
        assert!(!key(&m, NamedKey::Enter, true));
        assert!(state.open.get_val());
        assert!(!key(&m, NamedKey::Enter, false));
        assert!(!state.open.get_val());
    });
}
#[test]
fn single_and_multiple_selection_query_close_and_clear_follow_the_browser_oracle() {
    for multiple in [false, true] {
        with_build_context(|ctx| {
            let mut host = Host::build(ctx).unwrap();
            let m = Model::new(ctx, host.root.as_ref()).unwrap();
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
            key(&m, NamedKey::ArrowDown, false);
            key(&m, NamedKey::Enter, false);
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
            assert_eq!(n[0].choose(None).unwrap(), controlled);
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
        assert!(!n[0].choose(None).unwrap());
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
        key(&m, NamedKey::ArrowDown, false);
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
        key(&m, NamedKey::ArrowDown, false);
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
        key(&m, NamedKey::ArrowDown, false);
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
        key(&m, NamedKey::ArrowDown, false);
        state.invalid.set(true);
        m.prepare(ctx).unwrap();
        assert_eq!(
            m.0.active.get_val(),
            Some(n[1].id()),
            "opening must settle once, without resetting later navigation"
        );
    });
}
