//! Input must use current source availability even before the next collection/layout pass.
use super::*;
use crate::native_select::{NativeSelectOptGroupProps, NativeSelectOptionProps};
use gfx_ui::{
    elements::Rect,
    input::{Key, ModifiersState, NamedKey},
    testing::with_build_context,
};
use serde_json::{Value, json};
fn oracle() -> Value {
    use sha2::{Digest, Sha256};
    let value: Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/native-select-availability-browser.json"
    ))
    .unwrap();
    for (key, source) in [
        (
            "source_sha256",
            include_str!("../../../upstream/base/native-select.tsx"),
        ),
        (
            "host_sha256",
            include_str!("../../../reference/native-selects.tsx"),
        ),
        (
            "capture_sha256",
            include_str!("../../../reference/capture-native-select-availability.mjs"),
        ),
    ] {
        assert_eq!(
            value[key],
            format!("{:x}", Sha256::digest(source.as_bytes())),
            "stale availability evidence: {key}"
        );
    }
    value
}
fn reading(model: &Model, events: &RefCell<Vec<Value>>) -> Value {
    let s = model.snapshot();
    json!({"value":s.value,"index":s.selected_index.map_or(-1,|i|i as i64),"values":s.selected_values,"entries":model.form_snapshot(Some("fruit")).unwrap().entries,"events":events.borrow().clone()})
}
#[derive(Clone, Copy, Debug)]
enum Driver {
    Key,
    Pointer,
    Accessibility,
}
fn run(spec: &Value, driver: Driver) {
    with_build_context(|ctx| {
        let root = Rect::build(ctx).unwrap();
        let mut rows = [
            Rect::build(ctx).unwrap(),
            Rect::build(ctx).unwrap(),
            Rect::build(ctx).unwrap(),
        ];
        let mut group_root = Rect::build(ctx).unwrap();
        ctx.add_child(root.id(), rows[0].id()).unwrap();
        ctx.add_child(root.id(), group_root.id()).unwrap();
        ctx.add_child(group_root.id(), rows[1].id()).unwrap();
        ctx.add_child(root.id(), rows[2].id()).unwrap();
        let model = Model::new(ctx, root.as_ref()).unwrap();
        let events = Rc::new(RefCell::new(Vec::<Value>::new()));
        let handler = |kind: &'static str| -> super::super::NativeSelectHandler {
            let events = events.clone();
            Rc::new(move |e| {
                events.borrow_mut().push(json!({"kind":kind,"value":e.value,"index":e.selected_index.map_or(-1,|i|i as i64),"values":e.selected_values}));
                Ok(())
            })
        };
        let state = if spec["multiple"] == true {
            NativeSelectState::multiple(vec!["a".into()])
        } else {
            NativeSelectState::default()
        };
        model
            .configure(
                ctx,
                &state,
                NativeSelectEvents {
                    on_input: Some(handler("input")),
                    on_change: Some(handler("change")),
                },
            )
            .unwrap();
        let live = StateCell::new(spec["initial"].as_bool().unwrap());
        let attribute = spec["attribute"].as_str().unwrap();
        let _group = Group::new(
            ctx,
            group_root.as_mut(),
            &model,
            NativeSelectOptGroupProps {
                label: "Berries",
                disabled: (attribute == "group").then_some(&live),
            },
        )
        .unwrap();
        let _nodes: Vec<_> = rows
            .iter_mut()
            .zip([("a", "Apple"), ("b", "Banana"), ("c", "Cherry")])
            .map(|(row, (value, text))| {
                Node::new(
                    ctx,
                    row.as_mut(),
                    &model,
                    NativeSelectOptionProps {
                        disabled: (value == "b" && attribute == "disabled").then_some(&live),
                        hidden: (value == "b" && attribute == "hidden").then_some(&live),
                        ..NativeSelectOptionProps::new(value, text)
                    },
                )
                .unwrap()
            })
            .collect();
        model.prepare(ctx).unwrap();
        if spec["multiple"] == true {
            model
                .key(&Key::Named(NamedKey::Home), ModifiersState::empty())
                .unwrap();
        }
        assert_eq!(reading(&model, &events), spec["before"], "before {spec}");
        live.set(spec["next"].as_bool().unwrap());
        // Sources can change between input events; compare both before/after collection update.
        if spec["settled"] == true {
            model.prepare(ctx).unwrap();
        }
        if matches!(driver, Driver::Accessibility) {
            model.choose_accessibility(rows[1].id()).unwrap();
        } else if matches!(driver, Driver::Pointer) {
            model.choose(rows[1].id(), false, false).unwrap();
        } else {
            let (key, modifiers) = match spec["key"].as_str().unwrap() {
                "ArrowDown" => (Key::Named(NamedKey::ArrowDown), ModifiersState::empty()),
                "b" | "b-multiple" => (Key::Character("b".into()), ModifiersState::empty()),
                "Shift+End" => (Key::Named(NamedKey::End), ModifiersState::SHIFT),
                _ => unreachable!(),
            };
            model.key(&key, modifiers).unwrap();
        }
        assert_eq!(
            reading(&model, &events),
            spec[if matches!(driver, Driver::Key) {
                "after"
            } else {
                "before"
            }],
            "after {spec}, driver {driver:?}"
        );
    });
}
#[test]
fn live_arrow_navigation_matches_browser_after_disabled_hidden_and_group_changes() {
    for spec in oracle()["reports"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["key"] == "ArrowDown")
    {
        run(spec, Driver::Key);
    }
}
#[test]
fn native_typeahead_matches_hidden_options_but_skips_disabled_options_and_groups() {
    for spec in oracle()["reports"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["key"] == "b" || s["key"] == "b-multiple")
    {
        run(spec, Driver::Key);
    }
}
#[test]
fn live_multiple_range_selection_matches_browser_before_and_after_layout() {
    for spec in oracle()["reports"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["key"] == "Shift+End")
    {
        run(spec, Driver::Key);
    }
}
#[test]
fn pointer_commit_rejects_options_disabled_or_hidden_after_the_last_layout() {
    for spec in oracle()["reports"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["initial"] == false && s["key"] == "b")
    {
        run(spec, Driver::Pointer);
    }
}

#[test]
fn accessibility_commit_rechecks_live_availability_before_collection_layout() {
    for spec in oracle()["reports"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["initial"] == false && s["key"] == "b")
    {
        run(spec, Driver::Accessibility);
    }
}
