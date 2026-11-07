use super::*;
use crate::{
    combobox::*,
    direction::Direction,
    text_field::TextKeyInput,
    theme::{FONT_INTER, Theme},
};
use gfx_ui::testing::with_build_context;
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{Rect, TextSelection},
    input::{Key, ModifiersState, NamedKey},
    layout::StyleExt,
    macros::component,
    prelude::*,
    semantics::SemanticRole,
    var::State,
};
#[component(hierarchy:root {owner chips outside})]
struct Host {
    #[child]
    root: Rect,
    #[child]
    owner: Combobox,
    #[child]
    chips: ComboboxChips,
    #[child]
    outside: ComboboxChipsInput,
}
fn host(
    ctx: &mut BuildContext,
    theme: &Theme,
) -> (Box<Host>, ComboboxState<String>, ComboboxCollection) {
    ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
    let mut host = Host::build(ctx).unwrap();
    host.root
        .width(px(900.))
        .height(px(650.))
        .pad(px(24.))
        .flex_direction(flex_column())
        .align_items(align_start());
    let state = ComboboxState::multiple_values(vec!["Apple".into(), "Blueberry".into()]);
    host.owner
        .configure(ctx, &state, Default::default(), None, Some("en-US"))
        .unwrap();
    let root = host.owner.context();
    host.chips.configure(ctx, theme, &root).unwrap();
    host.chips.width(px(280.)).automation_id("chips");
    let t = theme.clone();
    let r = root.clone();
    host.chips
        .body_mut()
        .handle()
        .push_with::<ComboboxChipsInput, _>(move |input, ctx| {
            input.configure(
                ctx,
                &t,
                &r,
                crate::input::InputProps {
                    accessible_name: "Fruit",
                    placeholder: "Choose fruit",
                },
            )?;
            input.automation_id("input");
            Ok(())
        })
        .unwrap();
    let c = host.chips.context();
    let t = theme.clone();
    let collection = ComboboxValue::render::<_, ComboboxChip>(
        ctx,
        host.chips.body_mut(),
        &root,
        move |chip, ctx, item| {
            let name = item.value.get_ref().clone();
            chip.configure_collection_item(ctx, &t, &c, item, Default::default())?;
            chip.automation_id(format!("chip-{name}"));
            Ok(())
        },
    )
    .unwrap();
    (host, state, collection)
}
fn frame(host: &mut Host, ctx: &mut BuildContext) -> gfx_ui::semantics::AutomationSnapshot {
    crate::test_frames::idle(host, ctx, (900., 650.)).unwrap()
}
fn key(
    chips: &ComboboxChipsContext,
    origin: gfx_ui::ids::ElementId,
    key: NamedKey,
    direction: Direction,
) -> bool {
    chips
        .key_input(
            origin,
            &TextKeyInput {
                key: &Key::Named(key),
                modifiers: ModifiersState::empty(),
                composing: false,
                repeat: false,
                value: "",
                selection: TextSelection::default(),
            },
            direction,
        )
        .unwrap()
}
#[test]
fn chips_and_bare_input_match_source_flow_with_actual_retained_rows_and_narrow_wrapping() {
    let oracle: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/combobox-chips-browser.json"
    ))
    .unwrap();
    for report in oracle["reports"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["direction"] == "ltr")
    {
        with_build_context(|ctx| {
            let theme = Theme::new(
                if report["mode"] == "dark" {
                    crate::theme::Mode::Dark
                } else {
                    crate::theme::Mode::Light
                },
                if report["style"] == "vega" {
                    crate::style::Style::Vega
                } else {
                    crate::style::Style::Nova
                },
            );
            let (mut host, _, _collection) = host(ctx, &theme);
            for phase in ["initial", "narrow-wrap"] {
                if phase == "narrow-wrap" {
                    host.chips.width(px(140.));
                }
                let snapshot = frame(&mut host, ctx);
                let expected = &report["phases"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|p| p["op"] == phase)
                    .unwrap()["state"];
                let chips = snapshot.unique_node_by_automation_id("chips").unwrap();
                assert_eq!(chips.role, SemanticRole::Toolbar);
                let mut pairs = vec![
                    ("chips", &expected["chips"]["box"]),
                    ("input", &expected["input"]["box"]),
                ];
                for value in expected["values"].as_array().unwrap() {
                    pairs.push((value["name"].as_str().unwrap(), &value["box"]));
                }
                for (name, bounds) in pairs {
                    let actual = snapshot.unique_node_by_automation_id(name).unwrap().bounds;
                    for (field, actual) in [
                        ("x", actual.x),
                        ("y", actual.y),
                        ("width", actual.width),
                        ("height", actual.height),
                    ] {
                        assert!(
                            (f64::from(actual) - bounds[field].as_f64().unwrap()).abs() < 0.03,
                            "{} {} {} {}: native={actual}, source={}",
                            report["style"],
                            phase,
                            name,
                            field,
                            bounds[field]
                        );
                    }
                }
            }
        });
    }
}
#[test]
fn deletion_waits_for_real_collection_commit_and_restores_the_previous_rendered_chip() {
    for direction in [Direction::Ltr, Direction::Rtl] {
        with_build_context(|ctx| {
            let (mut host, state, _collection) = host(ctx, &Theme::default());
            frame(&mut host, ctx);
            let c = host.chips.context();
            let inner = c.inner().unwrap();
            let order = inner.order.borrow().clone();
            let input = host.owner.context().model().unwrap().0.input.get().unwrap();
            assert!(key(
                &c,
                input,
                if direction == Direction::Rtl {
                    NamedKey::ArrowRight
                } else {
                    NamedKey::ArrowLeft
                },
                direction
            ));
            assert_eq!(c.resolve_focus(Some(input)).unwrap(), Some(Some(order[1])));
            let entry = super::context::Entry {
                id: order[1],
                alive: std::cell::Cell::new(true),
            };
            assert!(
                c.key_chip(
                    &entry,
                    &Key::Named(NamedKey::Delete),
                    ModifiersState::empty(),
                    direction
                )
                .unwrap()
            );
            assert_eq!(state.value.get_ref().values(), &["Apple".to_owned()]);
            assert_eq!(
                c.resolve_focus(Some(order[1])).unwrap(),
                None,
                "pending retained mutations cannot focus a stale row"
            );
            frame(&mut host, ctx);
            assert_eq!(inner.order.borrow().as_slice(), &[order[0]]);
            // The after-layout hook consumes the intent only when the projected rows match.
            assert!(inner.pending.borrow().is_none());
            state.value.set(ComboboxSelection::Multiple(Vec::new()));
            assert_eq!(
                frame(&mut host, ctx)
                    .unique_node_by_automation_id("chips")
                    .unwrap()
                    .role,
                SemanticRole::Generic
            );
        });
    }
}
#[test]
fn an_unrelated_new_focus_cancels_the_deferred_delete_intent() {
    with_build_context(|ctx| {
        let (mut host, _, _collection) = host(ctx, &Theme::default());
        frame(&mut host, ctx);
        let c = host.chips.context();
        let inner = c.inner().unwrap();
        let old = inner.order.borrow()[1];
        c.focus(old, Some(0)).unwrap();
        assert_eq!(c.resolve_focus(Some(host.root.id())).unwrap(), Some(None));
        assert!(inner.pending.borrow().is_none());
    });
}
#[test]
fn chips_availability_and_outside_inputs_do_not_acquire_multiselect_keyboard_behavior() {
    with_build_context(|ctx| {
        let (mut host, state, _collection) = host(ctx, &Theme::default());
        frame(&mut host, ctx);
        let c = host.chips.context();
        let origin = host.owner.context().model().unwrap().0.input.get().unwrap();
        state.read_only.set(true);
        assert!(!key(&c, origin, NamedKey::Backspace, Direction::Ltr));
        state.read_only.set(false);
        state.disabled.set(true);
        assert!(!key(&c, origin, NamedKey::Backspace, Direction::Ltr));
        assert_eq!(state.value.get_ref().values().len(), 2);
        state.disabled.set(false);
        let outside = super::reading::Reading::new(ctx, host.outside.as_ref()).unwrap();
        outside.prepare(ctx, &host.owner.context()).unwrap();
        assert!(
            !outside
                .key(&TextKeyInput {
                    key: &Key::Named(NamedKey::Backspace),
                    modifiers: ModifiersState::empty(),
                    composing: false,
                    repeat: false,
                    value: "",
                    selection: TextSelection::default()
                })
                .unwrap()
        );
    });
}
#[test]
fn data_slot_padding_follows_actual_mounted_descendants_instead_of_selected_value_count() {
    with_build_context(|ctx| {
        let (mut host, _, collection) = host(ctx, &Theme::default());
        frame(&mut host, ctx);
        assert!(host.chips.context().inner().unwrap().has_slot.get_val());
        drop(collection);
        frame(&mut host, ctx);
        assert!(!host.chips.context().inner().unwrap().has_slot.get_val());
        let attrs = State::new(crate::data::Attributes::default().with("slot", "combobox-chip"));
        let provider = std::rc::Rc::new(std::cell::RefCell::new(None));
        let retained = provider.clone();
        host.chips
            .body_mut()
            .handle()
            .push_with::<Rect, _>(move |node, ctx| {
                let data = crate::data::Provider::new(ctx, node.as_ref())?;
                data.bind(ctx, &attrs)?;
                retained.replace(Some(data));
                node.width(px(10.)).height(px(10.));
                Ok(())
            })
            .unwrap();
        frame(&mut host, ctx);
        assert!(host.chips.context().inner().unwrap().has_slot.get_val());
    });
}

#[test]
fn first_character_handoff_uses_native_undo_and_rejects_retired_or_unavailable_editors() {
    with_build_context(|ctx| {
        let (mut host, state, _collection) = host(ctx, &Theme::default());
        frame(&mut host, ctx);
        let model = host.owner.context().model().unwrap();
        assert!(model.insert_editor_text("q").unwrap());
        assert_eq!(&*state.input_value.get_ref(), "q");
        let editor = model
            .0
            .editor
            .borrow()
            .as_ref()
            .unwrap()
            .1
            .upgrade()
            .unwrap();
        assert!(editor.undo(false).unwrap());
        assert!(state.input_value.get_ref().is_empty());
        state.read_only.set(true);
        assert!(!model.insert_editor_text("x").unwrap());
        state.read_only.set(false);
        state.disabled.set(true);
        assert!(!model.insert_editor_text("x").unwrap());
        state.disabled.set(false);
        host.chips.drop_widget(ctx).unwrap();
        assert!(!model.insert_editor_text("x").unwrap());
        assert!(state.input_value.get_ref().is_empty());
        assert_eq!(state.value.get_ref().values().len(), 2);
    });
}

#[test]
fn callback_retirement_cannot_schedule_focus_from_an_obsolete_chip_transaction() {
    with_build_context(|ctx| {
        let (mut host, state, _collection) = host(ctx, &Theme::default());
        frame(&mut host, ctx);
        let root = host.owner.context();
        let retired = root.clone();
        host.owner
            .configure(
                ctx,
                &state,
                ComboboxEvents {
                    on_value_change: Some(std::rc::Rc::new(move |_| {
                        retired.model()?.retire();
                        Ok(())
                    })),
                    ..Default::default()
                },
                None,
                Some("en-US"),
            )
            .unwrap();
        let c = host.chips.context();
        let inner = c.inner().unwrap();
        let id = inner.order.borrow()[1];
        let entry = super::context::Entry {
            id,
            alive: std::cell::Cell::new(true),
        };
        c.key_chip(
            &entry,
            &Key::Named(NamedKey::Delete),
            ModifiersState::empty(),
            Direction::Ltr,
        )
        .unwrap();
        assert!(
            inner.pending.borrow().is_none(),
            "retired Roots cannot publish a late focus intent"
        );
    });
}

#[test]
fn value_rejects_a_foreign_root_before_running_or_mounting_any_candidate() {
    with_build_context(|ctx| {
        let (mut host, _, _collection) = host(ctx, &Theme::default());
        frame(&mut host, ctx);
        let foreign = Combobox::<String>::build(ctx).unwrap();
        foreign
            .configure(
                ctx,
                &ComboboxState::multiple_values(vec!["Foreign".into()]),
                Default::default(),
                None,
                Some("en-US"),
            )
            .unwrap();
        let calls = std::rc::Rc::new(std::cell::Cell::new(0));
        let counter = calls.clone();
        assert!(
            ComboboxValue::render::<_, Rect>(
                ctx,
                host.chips.body_mut(),
                &foreign.context(),
                move |_, _, _| {
                    counter.set(counter.get() + 1);
                    Ok(())
                }
            )
            .is_err()
        );
        let snapshot = frame(&mut host, ctx);
        assert_eq!(calls.get(), 0);
        assert!(
            snapshot
                .unique_node_by_automation_id("chip-Apple")
                .is_some()
        );
        assert!(
            snapshot
                .unique_node_by_automation_id("chip-Blueberry")
                .is_some()
        );
    });
}
