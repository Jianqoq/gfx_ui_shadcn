mod grid;
mod groups;
mod scroll;
use super::*;
use gfx_ui::{
    build::Widget, elements::Rect, layout::StyleExt, macros::component, prelude::*,
    testing::with_build_context, var::StateCell,
};
#[component(hierarchy:root {a b c})]
struct Rows {
    #[child]
    root: Rect,
    #[child]
    a: ComboboxItem,
    #[child]
    b: ComboboxItem,
    #[child]
    c: ComboboxItem,
}
#[component(hierarchy:root {empty list})]
struct Body {
    #[child]
    root: Rect,
    #[child]
    empty: ComboboxEmpty,
    #[child]
    list: ComboboxList<String, Rows>,
}
#[component(hierarchy:root {owner input})]
struct Host {
    #[child]
    root: Rect,
    #[child]
    owner: Combobox,
    #[child]
    input: ComboboxInput,
}
fn mounted_host(ctx: &mut gfx_ui::build::BuildContext) -> (Box<Host>, ComboboxState<String>) {
    ctx.font_system
        .db_mut()
        .load_font_data(crate::theme::FONT_INTER.to_vec());
    let theme = crate::theme::Theme::default();
    theme.motion.set(gfx_ui::motion::MotionPolicy::Instant);
    let mut host = Host::build(ctx).unwrap();
    host.root.width(pct(100.)).height(pct(100.)).pad(px(24.));
    ctx.provide_text_style(
        host.id(),
        gfx_ui::text::TextStyle {
            font_size: Some(14.),
            line_height: Some(20.0.into()),
            ..Default::default()
        },
    )
    .unwrap();
    let state = ComboboxState::new(None::<String>);
    host.owner
        .configure(ctx, &state, Default::default(), None, Some("en-US"))
        .unwrap();
    let context = host.owner.context();
    host.input
        .configure(
            ctx,
            &theme,
            &context,
            ComboboxInputProps {
                show_clear: true,
                ..Default::default()
            },
        )
        .unwrap();
    host.input.width(px(280.));
    let t = theme.clone();
    host.owner
        .set_content::<Body, _>(ctx, &theme, Default::default(), move |content, ctx, c| {
            let b = content.body_mut();
            b.empty.configure(ctx, &t, c, "No fruit found")?;
            b.list.configure(ctx, &t, c)?;
            let rows = b.list.body_mut();
            rows.root.flex_direction(flex_column());
            for (item, name) in [
                (&mut rows.a, "Apple"),
                (&mut rows.b, "Banana"),
                (&mut rows.c, "Blueberry"),
            ] {
                item.configure(
                    ctx,
                    &t,
                    c,
                    ComboboxItemProps {
                        value: name.to_owned(),
                        label: name,
                        disabled: Some(&StateCell::new(name == "Banana")),
                    },
                )?;
            }
            Ok(())
        })
        .unwrap();
    (host, state)
}
#[test]
fn native_combobox_open_input_popup_and_scroll_layout_reach_quiescence() {
    with_build_context(|ctx| {
        let (mut host, _state) = mounted_host(ctx);
        let context = host.owner.context();
        crate::test_frames::idle(host.as_mut(), ctx, (900., 650.)).unwrap();
        context.open().unwrap();
        crate::test_frames::idle(host.as_mut(), ctx, (900., 650.)).unwrap();
        let popup = context.model().unwrap().0.popup.get().unwrap();
        assert!(
            (ctx.tree.layout(popup).unwrap().size.width - 279.).abs() < 0.1,
            "clear part must not hide the authored trigger before it is mounted; popup width={}",
            ctx.tree.layout(popup).unwrap().size.width
        );
    });
}

#[test]
fn native_editor_history_is_owned_by_the_editor_when_combobox_observes_query_changes() {
    with_build_context(|ctx| {
        use crate::text_field::{Editor, Mode, TextChangeReason, TextFieldEvents, TextFieldState};
        let host = Host::build(ctx).unwrap();
        let state = ComboboxState::new(None::<String>);
        host.owner
            .configure(ctx, &state, Default::default(), None, Some("en-US"))
            .unwrap();
        let context = host.owner.context();
        let m = context.model().unwrap();
        let scope = crate::bindings::Bindings::default();
        let mut text = gfx_ui::elements::Text::build(ctx).unwrap();
        let input = TextFieldState {
            value: state.input_value.clone(),
            ..Default::default()
        };
        let editor = Editor::new(
            &scope,
            &input,
            text.editing_handle(),
            Mode::SingleLine,
            TextFieldEvents::new(move |e| {
                if !m.editor_input(e.value)? {
                    e.cancel();
                }
                Ok(())
            }),
            None,
        );
        editor.insert("b", TextChangeReason::Input).unwrap();
        editor.insert("l", TextChangeReason::Input).unwrap();
        assert_eq!(&*state.input_value.get_ref(), "bl");
        assert!(
            editor.undo(false).unwrap(),
            "Combobox must not publish over the native editing transaction and discard its undo history"
        );
        // The independently verified native typing group undoes both adjacent characters.
        assert_eq!(&*state.input_value.get_ref(), "");
        assert!(editor.undo(true).unwrap());
        assert_eq!(&*state.input_value.get_ref(), "bl");
    });
}

#[test]
fn rejected_foreign_input_rebinding_keeps_existing_disabled_bindings() {
    with_build_context(|ctx| {
        ctx.font_system
            .db_mut()
            .load_font_data(crate::theme::FONT_INTER.to_vec());
        let theme = crate::theme::Theme::default();
        theme.motion.set(gfx_ui::motion::MotionPolicy::Instant);
        let mut a = Host::build(ctx).unwrap();
        a.root.width(px(900.)).height(px(650.));
        let state = ComboboxState::new(None::<String>);
        a.owner
            .configure(ctx, &state, Default::default(), None, Some("en-US"))
            .unwrap();
        let own_disabled = StateCell::new(false);
        a.input
            .configure(
                ctx,
                &theme,
                &a.owner.context(),
                ComboboxInputProps {
                    disabled: Some(&own_disabled),
                    ..Default::default()
                },
            )
            .unwrap();
        a.input.editor_mut().automation_id("owned-input");
        with_build_context(|other| {
            let b = Host::build(other).unwrap();
            b.owner
                .configure(
                    other,
                    &ComboboxState::new(None::<String>),
                    Default::default(),
                    None,
                    Some("en-US"),
                )
                .unwrap();
            assert_eq!(a.input.id(), b.input.id());
            assert!(
                a.input
                    .configure(other, &theme, &b.owner.context(), Default::default())
                    .is_err()
            );
        });
        state.disabled.set(true);
        own_disabled.set(true);
        let snapshot = crate::test_frames::idle(a.as_mut(), ctx, (900., 650.)).unwrap();
        assert!(
            snapshot
                .unique_node_by_automation_id("owned-input")
                .unwrap()
                .disabled,
            "rejected reconfiguration must not retire the existing input's bindings"
        );
    });
}
#[test]
fn foreign_item_configuration_rejects_matching_numeric_element_ids() {
    with_build_context(|ctx| {
        let theme = crate::theme::Theme::default();
        theme.motion.set(gfx_ui::motion::MotionPolicy::Instant);
        let a = Host::build(ctx).unwrap();
        let mut item = ComboboxItem::build(ctx).unwrap();
        a.owner
            .configure(
                ctx,
                &ComboboxState::new(None::<String>),
                Default::default(),
                None,
                Some("en-US"),
            )
            .unwrap();
        with_build_context(|other| {
            let b = Host::build(other).unwrap();
            let other_item = ComboboxItem::<String>::build(other).unwrap();
            b.owner
                .configure(
                    other,
                    &ComboboxState::new(None::<String>),
                    Default::default(),
                    None,
                    Some("en-US"),
                )
                .unwrap();
            assert_eq!(item.id(), other_item.id());
            assert!(
                item.configure(
                    other,
                    &theme,
                    &b.owner.context(),
                    ComboboxItemProps::new("Apple".to_owned(), "Apple")
                )
                .is_err()
            );
        });
    });
}

#[test]
fn native_virtual_highlight_exposes_the_controlled_popup_and_omits_filtered_out_rows() {
    with_build_context(|ctx| {
        let (mut host, state) = mounted_host(ctx);
        host.input.editor_mut().automation_id("combo-input");
        let context = host.owner.context();
        crate::test_frames::idle(host.as_mut(), ctx, (900., 650.)).unwrap();
        context.open().unwrap();
        crate::test_frames::idle(host.as_mut(), ctx, (900., 650.)).unwrap();
        let m = context.model().unwrap();
        let target = m.members()[0].id();
        m.set_active(Some(target), ComboboxChangeReason::Keyboard, None)
            .unwrap();
        let snapshot = crate::test_frames::idle(host.as_mut(), ctx, (900., 650.)).unwrap();
        let input = snapshot
            .unique_node_by_automation_id("combo-input")
            .unwrap();
        assert_eq!(
            input.role,
            gfx_ui::semantics::SemanticRole::EditableComboBox
        );
        let active = snapshot.node(input.active_descendant.unwrap()).unwrap();
        assert_eq!(active.name.as_deref(), Some("Apple"));
        assert_eq!(input.controls.len(), 1);
        // Exercise the virtual-focus policy directly. UiAutomation::focus is a native
        // programmatic focus request, not a platform accessibility focus action.
        assert_eq!(
            m.members()[2].accessibility_focus().unwrap(),
            Some(host.input.editor_mut().id())
        );
        assert_eq!(context.active_item().unwrap().as_deref(), Some("Blueberry"));
        assert_eq!(*state.value.get_ref(), ComboboxSelection::Single(None));
        state.input_value.set("Blue".into());
        let snapshot = crate::test_frames::idle(host.as_mut(), ctx, (900., 650.)).unwrap();
        let options = snapshot
            .nodes
            .iter()
            .filter(|n| n.role == gfx_ui::semantics::SemanticRole::ListBoxOption)
            .map(|n| n.name.as_deref().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(options, ["Blueberry"]);
    });
}

#[test]
fn fragment_collection_rejects_a_foreign_host_even_when_numeric_root_ids_match() {
    with_build_context(|ctx| {
        let host = Host::build(ctx).unwrap();
        host.owner
            .configure(
                ctx,
                &ComboboxState::new(None::<String>),
                Default::default(),
                None,
                Some("en-US"),
            )
            .unwrap();
        with_build_context(|other| {
            let mut foreign = gfx_ui::elements::DynChildren::build(other).unwrap();
            assert_eq!(host.id(), foreign.id());
            assert!(
                ComboboxCollection::mount::<Rect>(
                    ctx,
                    &mut foreign,
                    &host.owner.context(),
                    |_, _, _| Ok(())
                )
                .is_err()
            );
        });
    });
}

#[test]
fn rejected_foreign_collection_item_does_not_call_application_label_code() {
    use std::{cell::Cell, rc::Rc};
    with_build_context(|ctx| {
        let host = Host::build(ctx).unwrap();
        let calls = Rc::new(Cell::new(0));
        let count = calls.clone();
        let state = ComboboxState::with_serializers(
            ComboboxSelection::Single(None::<String>),
            move |v| {
                count.set(count.get() + 1);
                v.clone()
            },
            Clone::clone,
        );
        host.owner
            .configure(ctx, &state, Default::default(), None, Some("en-US"))
            .unwrap();
        with_build_context(|other| {
            let mut foreign = ComboboxItem::<String>::build(other).unwrap();
            let result = foreign.configure_collection_item(
                ctx,
                &Default::default(),
                &host.owner.context(),
                ComboboxCollectionItem {
                    value: gfx_ui::var::State::new("Apple".into()),
                    index: StateCell::new(0),
                },
                None,
            );
            assert!(result.is_err());
            assert_eq!(calls.get(), 0);
        });
    });
}
#[test]
fn an_explicit_anchor_uses_anchor_width_without_the_default_input_addition() {
    with_build_context(|ctx| {
        let (mut host, _) = mounted_host(ctx);
        let theme = crate::theme::Theme::default();
        theme.motion.set(gfx_ui::motion::MotionPolicy::Instant);
        let t = theme.clone();
        host.owner
            .set_content::<Body, _>(
                ctx,
                &theme,
                ComboboxContentProps {
                    anchor: Some(ComboboxAnchor::from_rect(&StateCell::new(Some(
                        AnchorRect {
                            x: 24.,
                            y: 24.,
                            width: 400.,
                            height: 40.,
                        },
                    )))),
                    ..Default::default()
                },
                move |content, ctx, c| {
                    let body = content.body_mut();
                    body.list.configure(ctx, &t, c)?;
                    Ok(())
                },
            )
            .unwrap();
        let context = host.owner.context();
        context.open().unwrap();
        crate::test_frames::idle(host.as_mut(), ctx, (900., 650.)).unwrap();
        let popup = context.model().unwrap().0.popup.get().unwrap();
        assert_eq!(ctx.tree.layout(popup).unwrap().size.width, 400.);
    });
}
#[component(hierarchy:root {list})]
struct CollectionBody {
    #[child]
    root: Rect,
    #[child]
    list: ComboboxList,
    #[default(None)]
    collection: Option<ComboboxCollection>,
}
#[test]
fn retained_native_items_choose_the_updated_payload_after_a_keyed_catalog_update() {
    with_build_context(|ctx| {
        let (mut host, _) = mounted_host(ctx);
        let theme = crate::theme::Theme::default();
        theme.motion.set(gfx_ui::motion::MotionPolicy::Instant);
        let t = theme.clone();
        let state =
            ComboboxState::new(None::<String>).with_comparison(|a, b| a.eq_ignore_ascii_case(b));
        let items = gfx_ui::var::State::new(vec!["Apple".to_owned()]);
        host.owner
            .configure(ctx, &state, Default::default(), Some(&items), Some("en-US"))
            .unwrap();
        let context = host.owner.context();
        host.input
            .configure(ctx, &theme, &context, Default::default())
            .unwrap();
        host.owner
            .set_content::<CollectionBody, _>(
                ctx,
                &theme,
                Default::default(),
                move |content, ctx, c| {
                    let body = content.body_mut();
                    body.list.configure(ctx, &t, c)?;
                    let t = t.clone();
                    let c = c.clone();
                    body.collection = Some(ComboboxCollection::mount::<ComboboxItem>(
                        ctx,
                        body.list.body_mut(),
                        &c.clone(),
                        move |row, ctx, item| {
                            row.configure_collection_item(ctx, &t, &c, item, None)?;
                            row.automation_id("retained-option");
                            Ok(())
                        },
                    )?);
                    Ok(())
                },
            )
            .unwrap();
        context.open().unwrap();
        let before = crate::test_frames::idle(host.as_mut(), ctx, (900., 650.)).unwrap();
        let id = before
            .unique_node_by_automation_id("retained-option")
            .unwrap()
            .id;
        items.set(vec!["APPLE".into()]);
        let after = crate::test_frames::idle(host.as_mut(), ctx, (900., 650.)).unwrap();
        let row = after
            .unique_node_by_automation_id("retained-option")
            .unwrap();
        assert_eq!(row.id, id);
        assert_eq!(row.name.as_deref(), Some("APPLE"));
        let model = context.model().unwrap();
        assert_eq!(model.members().len(), 1);
        model.members()[0].choose(ctx, None).unwrap();
        assert_eq!(
            *state.value.get_ref(),
            ComboboxSelection::Single(Some("APPLE".into()))
        );
    });
}

#[component(hierarchy:root {owner values})]
struct ValuesHost {
    #[child]
    root: Rect,
    #[child]
    owner: Combobox,
    #[child]
    values: gfx_ui::elements::DynChildren,
}
#[test]
fn function_value_projects_only_selection_and_retains_reordered_native_nodes() {
    with_build_context(|ctx| {
        let mut host = ValuesHost::build(ctx).unwrap();
        host.root.width(px(500.)).height(px(400.));
        let state =
            ComboboxState::multiple_values(vec!["Apple".to_owned(), "Blueberry".to_owned()]);
        host.owner
            .configure(ctx, &state, Default::default(), None, Some("en-US"))
            .unwrap();
        let _values = ComboboxValue::render::<_, Rect>(
            ctx,
            &mut host.values,
            &host.owner.context(),
            |row, _, data| {
                row.automation_id(format!("value-{}", data.value.get_ref()));
                Ok(())
            },
        )
        .unwrap();
        let before = crate::test_frames::idle(host.as_mut(), ctx, (500., 400.)).unwrap();
        let apple = before
            .unique_node_by_automation_id("value-Apple")
            .unwrap()
            .id;
        let blue = before
            .unique_node_by_automation_id("value-Blueberry")
            .unwrap()
            .id;
        state.input_value.set("unselected query".into());
        state.value.set(ComboboxSelection::Multiple(vec![
            "Blueberry".into(),
            "Apple".into(),
        ]));
        let after = crate::test_frames::idle(host.as_mut(), ctx, (500., 400.)).unwrap();
        let nodes: Vec<_> = after
            .nodes
            .iter()
            .filter(|n| {
                n.automation_id
                    .as_deref()
                    .is_some_and(|id| id.starts_with("value-"))
            })
            .map(|n| n.id)
            .collect();
        assert_eq!(nodes, [blue, apple]);
        state
            .value
            .set(ComboboxSelection::Multiple(vec!["Apple".into()]));
        let after = crate::test_frames::idle(host.as_mut(), ctx, (500., 400.)).unwrap();
        assert_eq!(
            after
                .unique_node_by_automation_id("value-Apple")
                .unwrap()
                .id,
            apple
        );
        assert!(
            after
                .unique_node_by_automation_id("value-Blueberry")
                .is_none()
        );
        host.owner.context().model().unwrap().retire();
        crate::test_frames::idle(host.values.as_mut(), ctx, (500., 400.)).unwrap();
        assert!(host.values.is_empty());
    });
}

#[test]
fn removing_an_editor_clears_the_roots_focus_and_positioning_references() {
    with_build_context(|ctx| {
        let (mut host, _) = mounted_host(ctx);
        let context = host.owner.context();
        crate::test_frames::idle(host.as_mut(), ctx, (900., 650.)).unwrap();
        let model = context.model().unwrap();
        assert!(model.0.input.get().is_some());
        assert!(model.0.anchor.get_val().is_some());
        host.input.drop_widget(ctx).unwrap();
        assert!(
            model.0.input.get().is_none(),
            "an unmounted editor must not remain the active focus target"
        );
        assert!(model.0.anchor.get_val().is_none());
    });
}

#[test]
fn source_render_disabled_override_keeps_the_styled_editor_enabled_under_a_disabled_root() {
    with_build_context(|ctx| {
        let (mut host, state) = mounted_host(ctx);
        host.input.editor_mut().automation_id("styled-input");
        state.disabled.set(true);
        let snapshot = crate::test_frames::idle(host.as_mut(), ctx, (900., 650.)).unwrap();
        assert!(
            !snapshot
                .unique_node_by_automation_id("styled-input")
                .unwrap()
                .disabled,
            "the official styled Input render supplies disabled=false independently of Root"
        );
        let own_disabled = StateCell::new(true);
        host.input
            .configure(
                ctx,
                &crate::theme::Theme::default(),
                &host.owner.context(),
                ComboboxInputProps {
                    disabled: Some(&own_disabled),
                    ..Default::default()
                },
            )
            .unwrap();
        let snapshot = crate::test_frames::idle(host.as_mut(), ctx, (900., 650.)).unwrap();
        assert!(
            snapshot
                .unique_node_by_automation_id("styled-input")
                .unwrap()
                .disabled
        );
        own_disabled.set(false);
        let snapshot = crate::test_frames::idle(host.as_mut(), ctx, (900., 650.)).unwrap();
        assert!(
            !snapshot
                .unique_node_by_automation_id("styled-input")
                .unwrap()
                .disabled
        );
        host.owner.context().model().unwrap().retire();
        let snapshot = crate::test_frames::idle(host.input.as_mut(), ctx, (900., 650.)).unwrap();
        assert!(
            snapshot
                .unique_node_by_automation_id("styled-input")
                .unwrap()
                .disabled,
            "Root retirement must disable even a rendered input with its own false override"
        );
    });
}

#[test]
fn positioned_combobox_tracks_the_browser_caps_and_retains_the_side_until_closed() {
    use crate::style::Style;
    use gfx_ui::var::State;
    use std::{cell::RefCell, rc::Rc};

    let profiles: Vec<serde_json::Value> = serde_json::from_str(include_str!(
        "../../tests/fixtures/combobox-space-browser.json"
    ))
    .unwrap();
    for profile in profiles {
        with_build_context(|ctx| {
            let style = if profile["style"] == "vega" {
                Style::Vega
            } else {
                Style::Nova
            };
            let kind = profile["kind"].as_str().unwrap();
            let horizontal = kind == "horizontal";
            let phases = profile["phases"].as_array().unwrap();
            let theme = crate::theme::Theme::default();
            theme.motion.set(gfx_ui::motion::MotionPolicy::Instant);
            theme.style.set(style);
            ctx.font_system
                .db_mut()
                .load_font_data(crate::theme::FONT_INTER.to_vec());
            theme.provide_window_text_style(ctx).unwrap();
            let mut host = Host::build(ctx).unwrap();
            host.root.width(px(340.0)).height(px(240.0));
            let state = ComboboxState::new(None::<String>);
            let items = State::new(
                std::iter::once("Blueberry".to_owned())
                    .chain((1..=18).map(|index| format!("Fruit {index}")))
                    .collect(),
            );
            host.owner
                .configure(ctx, &state, Default::default(), Some(&items), Some("en-US"))
                .unwrap();
            let context = host.owner.context();
            host.input
                .configure(ctx, &theme, &context, Default::default())
                .unwrap();
            let group = &phases[0]["group"];
            host.input
                .position(absolute())
                .inset_left(px(group[0].as_f64().unwrap() as f32))
                .inset_top(px(group[1].as_f64().unwrap() as f32))
                .width(px(group[2].as_f64().unwrap() as f32));
            let source = &phases[0]["anchor"];
            let geometry = |index| source[index].as_f64().unwrap();
            let anchor = horizontal.then(|| {
                ComboboxAnchor::from_rect(&StateCell::new(Some(AnchorRect {
                    x: geometry(0_usize),
                    y: geometry(1_usize),
                    width: geometry(2_usize),
                    height: geometry(3_usize),
                })))
            });
            let offsets = (kind == "callback").then(|| {
                State::new(
                    PositionOffsets::default()
                        .with_side(|geometry| {
                            let base = if geometry.side == Side::Top { 8.0 } else { 4.0 };
                            base + geometry.positioner.height / 16.0
                        })
                        .with_align(|geometry| geometry.anchor.width / 16.0),
                )
            });
            let observed = Rc::new(RefCell::new(None));
            let factory_output = observed.clone();
            let popup_theme = theme.clone();
            host.owner
                .set_content::<CollectionBody, _>(
                    ctx,
                    &theme,
                    ComboboxContentProps {
                        position: Position {
                            side: if horizontal {
                                Side::Right
                            } else {
                                Side::Bottom
                            },
                            ..ComboboxContentProps::default().position
                        },
                        offsets,
                        anchor,
                        ..Default::default()
                    },
                    move |content, ctx, model| {
                        if horizontal {
                            content.popup_mut().width(px(220.0));
                        }
                        content.popup_mut().automation_id("space-popup");
                        let popup = (content.popup_id(), content.placement());
                        let body = content.body_mut();
                        body.list.configure(ctx, &popup_theme, model)?;
                        factory_output.replace(Some((popup.0, popup.1, body.list.id())));
                        let (theme, model) = (popup_theme.clone(), model.clone());
                        body.collection = Some(ComboboxCollection::mount::<ComboboxItem>(
                            ctx,
                            body.list.body_mut(),
                            &model.clone(),
                            move |row, ctx, item| {
                                let id = format!("space-{}", item.value.get_ref());
                                row.configure_collection_item(ctx, &theme, &model, item, None)?;
                                row.automation_id(id);
                                Ok(())
                            },
                        )?);
                        Ok(())
                    },
                )
                .unwrap();
            crate::test_frames::idle(host.as_mut(), ctx, (340.0, 240.0)).unwrap();
            context.open().unwrap();
            let mut stable_ids = None;
            for (index, expected) in phases.iter().enumerate() {
                if index == 1 {
                    state.input_value.set("Blueberry".into());
                }
                if index == 2 {
                    context.close().unwrap();
                    let closed =
                        crate::test_frames::idle(host.as_mut(), ctx, (340.0, 240.0)).unwrap();
                    assert!(closed.unique_node_by_automation_id("space-popup").is_none());
                    state.input_value.set("Blueberry".into());
                    context.open().unwrap();
                }
                let label = (style, kind, expected["phase"].as_str().unwrap());
                let snapshot = crate::test_frames::idle(host.as_mut(), ctx, (340.0, 240.0))
                    .unwrap_or_else(|error| panic!("{label:?}: {error}"));
                let popup = snapshot
                    .unique_node_by_automation_id("space-popup")
                    .unwrap();
                let blueberry = snapshot
                    .unique_node_by_automation_id("space-Blueberry")
                    .unwrap();
                let ids = (popup.id, blueberry.id);
                if index == 2 {
                    let (previous_popup, previous_row) = stable_ids.unwrap();
                    assert_ne!(previous_popup, popup.id);
                    assert_ne!(previous_row, blueberry.id);
                } else {
                    assert_eq!(*stable_ids.get_or_insert(ids), ids);
                }
                let output = observed.borrow();
                let (popup_id, placement, list_id) = output.as_ref().unwrap();
                let p = placement.get_val().unwrap();
                let (width, height) = {
                    let size = ctx.tree.layout(*popup_id).unwrap().size;
                    (f64::from(size.width), f64::from(size.height))
                };
                let list_height = f64::from(ctx.tree.layout(*list_id).unwrap().size.height);
                let wanted_side = match expected["side"].as_str().unwrap() {
                    "top" => Side::Top,
                    "bottom" => Side::Bottom,
                    "left" => Side::Left,
                    side => panic!("unexpected {side}"),
                };
                assert_eq!(
                    p.side, wanted_side,
                    "{label:?} {p:?}; popup {width}x{height}, list {list_height}"
                );
                for (i, actual) in [(p.x + 0.5).floor(), (p.y + 0.5).floor(), width, height]
                    .into_iter()
                    .enumerate()
                {
                    let reference = expected["popup"][i].as_f64().unwrap();
                    assert!(
                        (actual - reference).abs() < 0.05,
                        "{label:?} popup {i}: {actual} != {reference}"
                    );
                }
                let reference_height = expected["list"][3].as_f64().unwrap();
                assert!(
                    (list_height - reference_height).abs() < 0.05,
                    "{label:?} list: {list_height} != {reference_height}"
                );
            }
        });
    }
}
