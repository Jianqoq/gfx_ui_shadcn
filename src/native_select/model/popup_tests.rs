//! Browser-backed popup transactions: visible preview must not mutate actual selectedness.
use super::*;
use crate::native_select::{
    NativeSelectHandler, NativeSelectOptGroupProps, NativeSelectOptionProps,
};
use gfx_ui::{
    elements::Rect,
    input::{Key, ModifiersState, NamedKey},
    testing::with_build_context,
};
use serde_json::{Value, json};

fn oracle() -> Value {
    use sha2::{Digest, Sha256};
    let oracle: Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/native-select-popup-browser.json"
    ))
    .unwrap();
    for (key, bytes) in [
        (
            "case_sha256",
            include_str!("../../../tests/fixtures/native-select-cases.json"),
        ),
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
            include_str!("../../../reference/capture-native-select-popup.mjs"),
        ),
    ] {
        assert_eq!(
            oracle[key],
            format!("{:x}", Sha256::digest(bytes.as_bytes())),
            "stale popup evidence: {key}"
        );
    }
    oracle
}
fn key(chord: &str) -> (Key, ModifiersState) {
    let mut modifiers = ModifiersState::empty();
    let mut parts = chord.split('+').peekable();
    while parts.peek().is_some() {
        let part = parts.next().unwrap();
        if parts.peek().is_none() {
            return (
                match part {
                    "ArrowUp" => Key::Named(NamedKey::ArrowUp),
                    "ArrowDown" => Key::Named(NamedKey::ArrowDown),
                    "ArrowRight" => Key::Named(NamedKey::ArrowRight),
                    "ArrowLeft" => Key::Named(NamedKey::ArrowLeft),
                    "Home" => Key::Named(NamedKey::Home),
                    "End" => Key::Named(NamedKey::End),
                    "PageUp" => Key::Named(NamedKey::PageUp),
                    "PageDown" => Key::Named(NamedKey::PageDown),
                    "Enter" => Key::Named(NamedKey::Enter),
                    "Space" => Key::Named(NamedKey::Space),
                    "Escape" => Key::Named(NamedKey::Escape),
                    "Tab" => Key::Named(NamedKey::Tab),
                    "F4" => Key::Named(NamedKey::F4),
                    text => Key::Character(text.into()),
                },
                modifiers,
            );
        }
        modifiers |= match part {
            "Alt" => ModifiersState::ALT,
            "Shift" => ModifiersState::SHIFT,
            "Control" => ModifiersState::CONTROL,
            _ => panic!("unknown modifier {part}"),
        };
    }
    panic!("empty key chord")
}
pub(super) fn add_option(
    ctx: &mut BuildContext,
    model: &Model,
    parent: ElementId,
    spec: &Value,
) -> (Box<Rect>, Node, String) {
    let mut row = Rect::build(ctx).unwrap();
    ctx.add_child(parent, row.id()).unwrap();
    let disabled = StateCell::new(spec["disabled"] == true);
    let hidden = StateCell::new(spec["hidden"] == true);
    let node = Node::new(
        ctx,
        row.as_mut(),
        model,
        NativeSelectOptionProps {
            text: spec["text"].as_str().unwrap_or(""),
            value: spec["value"].as_str(),
            label: spec["label"].as_str(),
            disabled: Some(&disabled),
            hidden: Some(&hidden),
            default_selected: spec["selected"].as_bool(),
            ..Default::default()
        },
    )
    .unwrap();
    (row, node, spec["id"].as_str().unwrap().to_owned())
}
fn reading(
    model: &Model,
    events: &RefCell<Vec<Value>>,
    rows: &[(Box<Rect>, Node, String)],
) -> Value {
    let event = model.snapshot();
    let active = model.popup_active().get_val().and_then(|id| {
        rows.iter()
            .find(|(row, _, _)| row.id() == id)
            .map(|(_, _, id)| id.clone())
    });
    json!({"value":event.value,"index":event.selected_index.map_or(-1,|i|i as i64),"values":event.selected_values,
           "open":model.view().open.get_val(),"caption":model.view().text.get_ref().clone(),"active":active,"events":events.borrow().clone()})
}
#[test]
fn popup_preview_and_commit_follow_actual_official_browser_transactions() {
    let source = oracle();
    for scene in source["reports"]
        .as_array()
        .unwrap()
        .iter()
        .chain(source["mutation_reports"].as_array().unwrap())
    {
        with_build_context(|ctx| {
            let root = Rect::build(ctx).unwrap();
            let model = Model::new(ctx, root.as_ref()).unwrap();
            let spec = &scene["spec"];
            let requested = State::new(NativeSelectValue::Single(
                spec["value"].as_str().map(str::to_owned),
            ));
            let controlled = spec["controlled"].is_string();
            let state = if controlled {
                NativeSelectState::controlled(requested.clone())
            } else if let Some(value) = spec["defaultValue"].as_str() {
                NativeSelectState::single(value)
            } else {
                NativeSelectState::default()
            };
            state.disabled.set(spec["disabled"] == true);
            let events = Rc::new(RefCell::new(Vec::<Value>::new()));
            let handler = |kind: &'static str| -> NativeSelectHandler {
                let events = events.clone();
                let weak = model.context();
                let requested = requested.clone();
                let managed = spec["controlled"] == "managed";
                Rc::new(move |e| {
                    events.borrow_mut().push(json!({"kind":kind,"value":e.value,"index":e.selected_index.map_or(-1,|i|i as i64),"values":e.selected_values,"open":weak.model()?.view().open.get_val()}));
                    if kind == "change" && managed {
                        requested.set(NativeSelectValue::Single(Some(e.value.clone())));
                    }
                    Ok(())
                })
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
            let mut rows = Vec::new();
            let mut groups = Vec::new();
            for item in spec["nodes"].as_array().unwrap() {
                if let Some(options) = item["options"].as_array() {
                    let mut group_root = Rect::build(ctx).unwrap();
                    ctx.add_child(root.id(), group_root.id()).unwrap();
                    let disabled = StateCell::new(item["disabled"] == true);
                    let group = Group::new(
                        ctx,
                        group_root.as_mut(),
                        &model,
                        NativeSelectOptGroupProps {
                            label: item["label"].as_str().unwrap_or(""),
                            disabled: Some(&disabled),
                        },
                    )
                    .unwrap();
                    for option in options {
                        rows.push(add_option(ctx, &model, group_root.id(), option));
                    }
                    groups.push((group_root, group));
                } else {
                    rows.push(add_option(ctx, &model, root.id(), item));
                }
            }
            model.prepare(ctx).unwrap();
            for phase in scene["phases"].as_array().unwrap() {
                let op = phase["op"].as_str().unwrap();
                match op {
                    "initial" => {}
                    "focus" => {}
                    "disable-owner" => {
                        state.disabled.set(true);
                        model.prepare(ctx).unwrap();
                    }
                    "multiple-owner" => {
                        state.multiple.set(true);
                        model.prepare(ctx).unwrap();
                    }
                    "value-c" => model.context().set_value("c").unwrap(),
                    "value-a" => model.context().set_value("a").unwrap(),
                    "disable-b" => {
                        let (_, node, _) = rows.iter().find(|(_, _, id)| id == "b").unwrap();
                        let disabled = StateCell::new(true);
                        node.reconfigure(
                            &model,
                            NativeSelectOptionProps {
                                disabled: Some(&disabled),
                                ..NativeSelectOptionProps::new("b", "Banana")
                            },
                        )
                        .unwrap();
                        model.prepare(ctx).unwrap();
                    }
                    "remove-b" => {
                        rows.iter().find(|(_, _, id)| id == "b").unwrap().1.retire();
                        model.prepare(ctx).unwrap();
                    }
                    "blur" | "outside" => model.blur().unwrap(),
                    _ => {
                        let (key, modifiers) = key(op);
                        model.key(&key, modifiers).unwrap();
                    }
                }
                let expected = &phase["state"];
                let wanted = json!({"value":expected["value"],"index":expected["index"],"values":expected["values"],"open":expected["open"],"caption":expected["caption"],"active":expected["active"],"events":expected["events"]});
                assert_eq!(
                    reading(&model, &events, &rows),
                    wanted,
                    "scene {} / {op}",
                    scene["name"]
                );
            }
            drop((rows, groups));
        });
    }
}
#[test]
fn popup_notification_failure_closes_before_handlers_and_restores_controlled_selection() {
    for controlled in [false, true] {
        with_build_context(|ctx| {
            let root = Rect::build(ctx).unwrap();
            let model = Model::new(ctx, root.as_ref()).unwrap();
            let state = if controlled {
                NativeSelectState::controlled(State::new(NativeSelectValue::Single(Some(
                    "a".into(),
                ))))
            } else {
                NativeSelectState::single("a")
            };
            let owner = model.context();
            model
                .configure(
                    ctx,
                    &state,
                    NativeSelectEvents {
                        on_input: Some(Rc::new(move |e| {
                            assert_eq!(e.value, "b");
                            assert!(!owner.is_open()?);
                            anyhow::bail!("host failed")
                        })),
                        ..Default::default()
                    },
                )
                .unwrap();
            let rows = [
                add_option(
                    ctx,
                    &model,
                    root.id(),
                    &json!({"id":"a","value":"a","text":"Apple"}),
                ),
                add_option(
                    ctx,
                    &model,
                    root.id(),
                    &json!({"id":"b","value":"b","text":"Banana"}),
                ),
            ];
            model.prepare(ctx).unwrap();
            model.toggle_open().unwrap();
            model
                .key(&Key::Named(NamedKey::ArrowDown), ModifiersState::empty())
                .unwrap();
            assert_eq!(model.snapshot().value, "a");
            assert!(model.context().close().is_err());
            assert!(!model.view().open.get_val());
            assert_eq!(model.popup_active().get_val(), None);
            let expected = if controlled { "a" } else { "b" };
            assert_eq!(model.snapshot().value, expected);
            assert_eq!(state.value.get_ref().values(), [expected.to_owned()]);
            for (_, node, _) in rows {
                assert!(!node.highlighted().get_val());
            }
        });
    }
}
#[test]
fn retiring_an_option_retires_its_paint_but_popup_payload_keeps_the_native_list_index() {
    with_build_context(|ctx| {
        let root = Rect::build(ctx).unwrap();
        let model = Model::new(ctx, root.as_ref()).unwrap();
        model
            .configure(
                ctx,
                &NativeSelectState::default(),
                NativeSelectEvents::default(),
            )
            .unwrap();
        let a = add_option(
            ctx,
            &model,
            root.id(),
            &json!({"id":"a","value":"a","text":"Apple"}),
        );
        let b = add_option(
            ctx,
            &model,
            root.id(),
            &json!({"id":"b","value":"b","text":"Banana"}),
        );
        let c = add_option(
            ctx,
            &model,
            root.id(),
            &json!({"id":"c","value":"c","text":"Cherry"}),
        );
        model.prepare(ctx).unwrap();
        model.toggle_open().unwrap();
        model
            .key(&Key::Named(NamedKey::ArrowDown), ModifiersState::empty())
            .unwrap();
        assert!(b.1.highlighted().get_val());
        b.1.retire();
        assert!(!b.1.highlighted().get_val());
        assert!(b.1.activation_model(b.1.version()).is_none());
        assert_eq!(
            &*model.view().text.get_ref(),
            "Banana",
            "native provisional caption remains until closing"
        );
        model.context().close().unwrap();
        assert_eq!(
            model.snapshot().value,
            "c",
            "the browser resolves cached list index 1 after the mutation"
        );
        assert_eq!(model.snapshot().selected_index, Some(1));
        assert!(!model.context().is_open().unwrap());
        drop((a, b, c));
    });
}
