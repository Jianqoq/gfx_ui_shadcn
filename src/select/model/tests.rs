use super::*;
use gfx_ui::{
    elements::{DynChildren, Rect},
    input::NamedKey,
    layout::StyleExt,
    lib::taffy::Display,
    macros::component,
    testing::{semantic_snapshot, with_build_context},
};
use std::time::{Duration, Instant};
#[component(hierarchy:root {a b c d})]
struct Host {
    #[child]
    root: DynChildren,
    #[child]
    a: Rect,
    #[child]
    b: Rect,
    #[child]
    c: Rect,
    #[child]
    d: Rect,
}
fn members(ctx: &mut BuildContext, host: &mut Host, m: &Model<String>) -> Vec<Node<String>> {
    [
        (&mut host.a, "Apple", false),
        (&mut host.b, "Apricot", true),
        (&mut host.c, "Banana", false),
        (&mut host.d, "Blueberry", false),
    ]
    .into_iter()
    .map(|(root, text, disabled)| {
        Node::new(
            ctx,
            root.as_mut(),
            m,
            text.to_lowercase(),
            text.into(),
            StateCell::new(disabled),
        )
        .unwrap()
    })
    .collect()
}
#[test]
fn mounted_option_text_without_declared_items_does_not_replace_the_selected_value() {
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        let model = Model::new(ctx, host.root.as_ref()).unwrap();
        let state = SelectState::new(Some("apple".to_owned()));
        model
            .configure(ctx, &state, SelectEvents::default())
            .unwrap();
        model.prepare(ctx).unwrap();
        assert_eq!(model.view().text.get_ref().as_str(), "apple");

        let _nodes = members(ctx, &mut host, &model);
        model.prepare(ctx).unwrap();
        assert_eq!(model.view().text.get_ref().as_str(), "apple");
    });
}

#[test]
fn arrows_include_disabled_items_typeahead_skips_them_and_closed_multiple_does_nothing() {
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        let m = Model::new(ctx, host.root.as_ref()).unwrap();
        let state = SelectState::new(None::<String>);
        m.configure(ctx, &state, SelectEvents::default()).unwrap();
        let nodes = members(ctx, &mut host, &m);
        m.prepare(ctx).unwrap();
        assert_eq!(
            m.target(ctx.tree, Some(nodes[0].id()), NamedKey::ArrowDown),
            Some(nodes[1].id())
        );
        let now = Instant::now();
        m.typeahead_at('a', now).unwrap();
        assert!(state.selected(&"apple".into()));
        assert!(!state.open.get_val());
        m.typeahead_at('b', now + Duration::from_secs(1)).unwrap();
        assert!(state.selected(&"banana".into()));
        m.typeahead_at('b', now + Duration::from_millis(1100))
            .unwrap();
        assert!(state.selected(&"blueberry".into()));
        state.value.set(SelectSelection::Multiple(vec![]));
        m.typeahead_at('a', now + Duration::from_secs(2)).unwrap();
        assert!(state.value.get_ref().is_empty());
        assert!(
            !m.choose(&nodes[1], SelectChangeReason::ItemPress, None)
                .unwrap()
        );
    });
}
#[test]
fn display_none_keeps_registration_and_typeahead_but_skips_arrow_navigation() {
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        let model = Model::new(ctx, host.root.as_ref()).unwrap();
        let state = SelectState::new(Some("apple".to_owned()));
        model
            .configure(ctx, &state, SelectEvents::default())
            .unwrap();
        let nodes = members(ctx, &mut host, &model);
        host.c.display(Display::None);
        semantic_snapshot(host.as_mut(), ctx, (300., 200.)).unwrap();
        model.prepare(ctx).unwrap();

        model.typeahead('b').unwrap();
        assert!(state.selected(&"banana".into()));
        assert_eq!(model.members().len(), 4);
        model.prepare(ctx).unwrap();
        state.open.set(true);
        model.prepare(ctx).unwrap();
        model.finish_initial_layout(ctx.tree, false);
        assert_eq!(model.active().get_val(), Some(nodes[2].id()));
        assert_eq!(
            model.navigate(ctx.tree, Some(nodes[2].id()), NamedKey::ArrowUp),
            Some(nodes[1].id()),
            "a visible disabled option remains eligible"
        );
        assert_eq!(
            model.navigate(ctx.tree, Some(nodes[1].id()), NamedKey::ArrowDown),
            Some(nodes[3].id()),
            "layout-hidden options retain their slots and are skipped by arrows"
        );
    });
}
#[test]
fn hidden_typeahead_moves_the_navigation_cursor_without_moving_actual_focus() {
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        let model = Model::new(ctx, host.root.as_ref()).unwrap();
        let state = SelectState::new(Some("apple".to_owned()));
        model
            .configure(ctx, &state, SelectEvents::default())
            .unwrap();
        let nodes = members(ctx, &mut host, &model);
        host.c.display(Display::None);
        semantic_snapshot(host.as_mut(), ctx, (300., 200.)).unwrap();
        state.open.set(true);
        model.prepare(ctx).unwrap();
        model.finish_initial_layout(ctx.tree, false);

        assert_eq!(model.typeahead('b').unwrap(), Some(nodes[2].id()));
        assert_eq!(model.active().get_val(), Some(nodes[2].id()));
        assert!(!model.is_item_visible(ctx.tree, nodes[2].id()));
        assert_eq!(
            model.navigate(ctx.tree, Some(nodes[0].id()), NamedKey::ArrowDown),
            Some(nodes[3].id())
        );
        assert!(state.selected(&"apple".into()));
    });
}
#[test]
fn first_entry_without_a_selection_skips_both_hidden_and_disabled_options() {
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        let model = Model::new(ctx, host.root.as_ref()).unwrap();
        let state = SelectState::new(None::<String>);
        model
            .configure(ctx, &state, SelectEvents::default())
            .unwrap();
        let nodes = members(ctx, &mut host, &model);
        host.c.display(Display::None);
        host.d.display(Display::None);
        model.prepare(ctx).unwrap();
        model.navigate_trigger(ctx.tree, NamedKey::ArrowUp).unwrap();
        model.prepare(ctx).unwrap();
        semantic_snapshot(host.as_mut(), ctx, (300., 200.)).unwrap();
        model.finish_initial_layout(ctx.tree, false);

        assert_eq!(model.active().get_val(), Some(nodes[0].id()));
    });
}
#[test]
fn a_vetoed_or_controlled_single_value_still_proposes_close_but_multiple_stays_open() {
    for (controlled, cancel, multiple) in [
        (false, true, false),
        (true, false, false),
        (false, false, true),
    ] {
        with_build_context(|ctx| {
            let mut host = Host::build(ctx).unwrap();
            let m = Model::new(ctx, host.root.as_ref()).unwrap();
            let initial = if multiple {
                SelectSelection::Multiple(vec![])
            } else {
                SelectSelection::Single(Some("apple".into()))
            };
            let state = if controlled {
                SelectState::controlled(State::new(initial))
            } else {
                let s = SelectState::new(None);
                s.value.set(initial);
                s
            };
            state.open.set(true);
            m.configure(
                ctx,
                &state,
                SelectEvents {
                    on_value_change: Some(Rc::new(move |_, event| {
                        if cancel {
                            event.cancel()
                        }
                        Ok(())
                    })),
                    ..Default::default()
                },
            )
            .unwrap();
            let nodes = members(ctx, &mut host, &m);
            m.prepare(ctx).unwrap();
            m.choose(&nodes[2], SelectChangeReason::ItemPress, None)
                .unwrap();
            assert_eq!(state.open.get_val(), multiple);
            assert_eq!(state.selected(&"banana".into()), multiple);
        });
    }
}
#[test]
fn window_and_member_leases_release_values_and_never_remove_a_replacement_registration() {
    let (root, node) = with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        let m = Model::new(ctx, host.root.as_ref()).unwrap();
        m.configure(ctx, &SelectState::default(), SelectEvents::default())
            .unwrap();
        let old = Node::new(
            ctx,
            host.a.as_mut(),
            &m,
            "old".into(),
            "Old".into(),
            StateCell::new(false),
        )
        .unwrap();
        let new = Node::new(
            ctx,
            host.a.as_mut(),
            &m,
            "new".into(),
            "New".into(),
            StateCell::new(false),
        )
        .unwrap();
        old.retire();
        m.prepare(ctx).unwrap();
        assert_eq!(m.members().len(), 1);
        (m.context(), new)
    });
    assert!(root.state().is_err());
    assert!(!node.alive());
    assert!(node.value().is_none());
}
#[test]
fn explicit_open_publications_and_canceled_replacements_own_the_outcome() {
    with_build_context(|ctx| {
        let host = Host::build(ctx).unwrap();
        let m = Model::new(ctx, host.root.as_ref()).unwrap();
        let state = SelectState::default();
        let open = state.open.clone();
        m.configure(
            ctx,
            &state,
            SelectEvents {
                on_open_change: Some(Rc::new(move |_, _| {
                    open.set(false);
                    Ok(())
                })),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(
            m.request_open(true, SelectChangeReason::TriggerPress, None)
                .unwrap()
        );
        assert!(!state.open.get_val());
        m.configure(
            ctx,
            &state,
            SelectEvents {
                on_open_change: Some(Rc::new(|_, e| {
                    e.cancel();
                    Ok(())
                })),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(
            !m.request_open(true, SelectChangeReason::TriggerPress, None)
                .unwrap()
        );
        assert!(!state.open.get_val());
    });
}

#[test]
fn explicit_label_formatters_override_item_labels_and_empty_serialized_single_values_use_placeholder()
 {
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        let m = Model::new(ctx, host.root.as_ref()).unwrap();
        m.configure(
            ctx,
            &SelectState::single_with(Some("apple".to_owned()), |v| format!("Custom {v}")),
            SelectEvents::default(),
        )
        .unwrap();
        let _nodes = members(ctx, &mut host, &m);
        m.prepare(ctx).unwrap();
        assert_eq!(&*m.view().text.get_ref(), "Custom apple");
        m.configure(
            ctx,
            &SelectState::new(Some(String::new())),
            SelectEvents::default(),
        )
        .unwrap();
        m.prepare(ctx).unwrap();
        assert!(m.view().empty.get_val());
    });
}
#[test]
fn stable_preparation_reuses_collection_readings_instead_of_reshaping_values_every_frame() {
    with_build_context(|ctx| {
        let host = Host::build(ctx).unwrap();
        let m = Model::new(ctx, host.root.as_ref()).unwrap();
        let calls = Rc::new(Cell::new(0));
        let out = calls.clone();
        let state = SelectState::single_with(Some("apple".to_owned()), move |v| {
            out.set(out.get() + 1);
            v.clone()
        });
        m.configure(ctx, &state, SelectEvents::default()).unwrap();
        m.prepare(ctx).unwrap();
        let first = calls.get();
        assert!(first > 0);
        for _ in 0..20 {
            m.prepare(ctx).unwrap();
        }
        assert_eq!(calls.get(), first);
        state
            .value
            .set(SelectSelection::Single(Some("banana".to_owned())));
        m.prepare(ctx).unwrap();
        let changed = calls.get();
        assert!(changed > first);
        m.prepare(ctx).unwrap();
        assert_eq!(calls.get(), changed);
    });
}

#[test]
fn an_externally_retained_trigger_view_is_disabled_when_its_root_window_retires() {
    let view = with_build_context(|ctx| {
        let host = Host::build(ctx).unwrap();
        let m = Model::new(ctx, host.root.as_ref()).unwrap();
        let state = SelectState::default();
        state.open.set(true);
        m.configure(ctx, &state, SelectEvents::default()).unwrap();
        m.prepare(ctx).unwrap();
        m.view()
    });
    assert!(view.disabled.get_val());
    assert!(!view.open.get_val());
    assert!(view.text.get_ref().is_empty());
}

#[test]
fn a_retained_value_binding_releases_the_selection_when_the_root_window_retires() {
    let value = with_build_context(|ctx| {
        let host = Host::build(ctx).unwrap();
        let model = Model::new(ctx, host.root.as_ref()).unwrap();
        let state = SelectState::new(Some("apple".to_owned()));
        model
            .configure(ctx, &state, SelectEvents::default())
            .unwrap();
        let value = model.value_state();
        assert!(!value.get_ref().placeholder);
        assert_eq!(
            value.get_ref().value,
            SelectSelection::Single(Some("apple".into()))
        );
        value
    });
    assert_eq!(*value.get_ref(), crate::select::SelectValueState::default());
}

#[test]
fn real_option_row_heights_match_the_frozen_official_style_matrix() {
    use crate::{
        select::{SelectItem, SelectItemProps},
        style::Style,
        theme::{FONT_INTER, Mode, Theme},
    };
    use gfx_ui::{layout::StyleExt, prelude::*, testing::settled_semantic_snapshot};
    #[component(hierarchy:root {item})]
    struct Row {
        #[child]
        root: DynChildren,
        #[child]
        item: SelectItem<String>,
    }
    let source: serde_json::Value =
        serde_json::from_str(include_str!("../../../tests/fixtures/select-browser.json")).unwrap();
    for (name, style) in [("nova", Style::Nova), ("vega", Style::Vega)] {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let mut row = Row::build(ctx).unwrap();
            row.root.width(px(212.)).flex_direction(flex_column());
            let m = Model::new(ctx, row.root.as_ref()).unwrap();
            m.configure(ctx, &SelectState::default(), SelectEvents::default())
                .unwrap();
            row.item
                .configure(
                    ctx,
                    &Theme::new(Mode::Light, style),
                    &m.context(),
                    SelectItemProps::new("apple".to_owned(), "Apple"),
                )
                .unwrap();
            row.item.automation_id("option");
            m.prepare(ctx).unwrap();
            let snapshot = settled_semantic_snapshot(row.as_mut(), ctx, (212., 200.)).unwrap();
            let reference = source
                .as_array()
                .unwrap()
                .iter()
                .find(|s| s["style"] == name)
                .unwrap()["operations"]
                .as_array()
                .unwrap()
                .iter()
                .find(|o| o["action"] == "pointer align=true")
                .unwrap()["geometry"]
                .as_array()
                .unwrap()
                .iter()
                .find(|n| n["id"] == "light-selected-apple")
                .unwrap();
            assert_eq!(
                f64::from(
                    snapshot
                        .unique_node_by_automation_id("option")
                        .unwrap()
                        .bounds
                        .height
                ),
                reference["box"]["height"].as_f64().unwrap()
            );
        });
    }
}

#[test]
fn closed_home_end_are_inert_and_arrow_up_enters_the_last_item_without_a_selection() {
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        let m = Model::new(ctx, host.root.as_ref()).unwrap();
        let state = SelectState::new(None::<String>);
        m.configure(ctx, &state, SelectEvents::default()).unwrap();
        let nodes = members(ctx, &mut host, &m);
        m.prepare(ctx).unwrap();
        m.navigate_trigger(ctx.tree, NamedKey::Home).unwrap();
        m.navigate_trigger(ctx.tree, NamedKey::End).unwrap();
        assert!(!state.open.get_val());
        m.navigate_trigger(ctx.tree, NamedKey::ArrowUp).unwrap();
        m.prepare(ctx).unwrap();
        m.finish_initial_layout(ctx.tree, false);
        assert_eq!(m.active().get_val(), Some(nodes[3].id()));
        state.open.set(false);
        state
            .value
            .set(SelectSelection::Single(Some("banana".into())));
        m.prepare(ctx).unwrap();
        m.navigate_trigger(ctx.tree, NamedKey::ArrowUp).unwrap();
        m.prepare(ctx).unwrap();
        m.finish_initial_layout(ctx.tree, false);
        assert_eq!(m.active().get_val(), Some(nodes[2].id()));
    });
}

#[test]
fn an_open_collection_resolves_initial_highlight_when_lazy_items_arrive() {
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        let m = Model::new(ctx, host.root.as_ref()).unwrap();
        let state = SelectState::new(Some("banana".to_owned()));
        state.open.set(true);
        m.configure(ctx, &state, SelectEvents::default()).unwrap();
        m.prepare(ctx).unwrap();
        assert_eq!(m.active().get_val(), None);
        let nodes = members(ctx, &mut host, &m);
        m.prepare(ctx).unwrap();
        m.finish_initial_layout(ctx.tree, false);
        assert_eq!(m.active().get_val(), Some(nodes[2].id()));
        m.clear_highlight();
        m.prepare(ctx).unwrap();
        assert_eq!(m.active().get_val(), None);
    });
}

#[test]
fn changing_configuration_disabling_closing_and_retiring_cancel_the_owned_pointer_transaction() {
    with_build_context(|ctx| {
        let host = Host::build(ctx).unwrap();
        let m = Model::new(ctx, host.root.as_ref()).unwrap();
        let state = SelectState::new(Some("banana".to_owned()));
        state.open.set(true);
        m.configure(ctx, &state, SelectEvents::default()).unwrap();
        m.register_trigger(
            ctx,
            host.a.id(),
            &StateCell::new(None),
            &Bindings::default(),
        )
        .unwrap();
        let (observer, navigation) = {
            let pointer = m.0.trigger_pointer.borrow();
            let pointer = pointer.as_ref().unwrap();
            (pointer.movement.clone(), pointer.navigation.clone())
        };
        assert!(!navigation.is_enabled());
        m.use_keyboard_navigation();
        assert!(navigation.is_enabled());
        assert!(!observer.is_enabled());
        m.begin_pointer(None, 0.).unwrap();
        assert!(observer.is_enabled());
        state.read_only.set(true);
        assert!(!observer.is_enabled());
        assert!(!navigation.is_enabled());
        assert_eq!(
            m.0.gesture.borrow_mut().release(None, true, Instant::now()),
            None
        );
        state.read_only.set(false);
        m.begin_pointer(None, 0.).unwrap();
        state.open.set(false);
        assert!(!observer.is_enabled());
        assert!(!navigation.is_enabled());
        state.open.set(true);
        m.begin_pointer(None, 0.).unwrap();
        m.configure(ctx, &state, SelectEvents::default()).unwrap();
        assert!(!observer.is_enabled());
        assert!(navigation.is_enabled());
        assert!(m.0.mouse_press.borrow().is_none());
        m.begin_pointer(None, 0.).unwrap();
        m.configure(ctx, &state, SelectEvents::default()).unwrap();
        assert_eq!(
            m.0.gesture.borrow_mut().release(None, true, Instant::now()),
            None
        );
        assert!(m.0.mouse_press.borrow().is_none());
        m.begin_pointer(None, 0.).unwrap();
        m.retire();
        assert!(!observer.is_enabled());
        assert!(!navigation.is_enabled());
    });
}

#[test]
fn opening_release_survives_logical_close_and_retires_on_configuration_or_disable() {
    with_build_context(|ctx| {
        let host = Host::build(ctx).unwrap();
        let model = Model::new(ctx, host.root.as_ref()).unwrap();
        let state = SelectState::new(Some("banana".to_owned()));
        model
            .configure(ctx, &state, SelectEvents::default())
            .unwrap();
        model
            .register_trigger(
                ctx,
                host.a.id(),
                &StateCell::new(None),
                &Bindings::default(),
            )
            .unwrap();
        let release = model
            .0
            .trigger_pointer
            .borrow()
            .as_ref()
            .unwrap()
            .release
            .clone();

        model.schedule_opening_release(host.a.id());
        assert!(release.is_enabled());
        state.open.set(true);
        state.open.set(false);
        assert!(release.is_enabled());
        model
            .configure(ctx, &state, SelectEvents::default())
            .unwrap();
        assert!(!release.is_enabled());

        model.schedule_opening_release(host.a.id());
        state.disabled.set(true);
        assert!(!release.is_enabled());
        state.disabled.set(false);
        model.schedule_opening_release(host.a.id());
        model.retire();
        assert!(!release.is_enabled());
    });
}

mod focus;

mod reconcile;

mod geometry;

#[test]
fn an_empty_custom_display_label_is_not_an_empty_submitted_single_value() {
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        let model = Model::new(ctx, host.root.as_ref()).unwrap();
        let state = SelectState::single_with(Some("apple".to_owned()), |_| String::new());
        model
            .configure(ctx, &state, SelectEvents::default())
            .unwrap();
        let _nodes = members(ctx, &mut host, &model);
        model.prepare(ctx).unwrap();
        assert!(
            !model.view().empty.get_val(),
            "placeholder emptiness follows the submitted value, independently of the display label"
        );
        assert_eq!(&*model.view().text.get_ref(), "");
    });
}
