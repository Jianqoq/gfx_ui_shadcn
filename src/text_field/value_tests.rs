//! Value assignment rules come from independently mounted official Input and Textarea.
use super::*;
use crate::bindings::Bindings;
use gfx_ui::{
    build::Widget,
    elements::{Text, TextSelection},
    lib::cosmic_text::Cursor,
    testing::with_build_context,
};
use serde_json::{Value, json};
use std::cell::RefCell;

fn selection(model: &Editor) -> Value {
    let text = model.handle.text();
    let position = |cursor: Option<Cursor>| {
        let cursor = cursor.unwrap_or_default();
        let prefix = text
            .split_inclusive('\n')
            .take(cursor.line)
            .map(str::len)
            .sum::<usize>();
        text[..prefix + cursor.index].encode_utf16().count()
    };
    let range = model.handle.selection().get();
    let a = position(range.anchor());
    let b = position(range.active());
    json!([a.min(b), a.max(b)])
}

#[test]
fn initial_and_external_value_selection_match_official_input_and_textarea() {
    let oracle: Value =
        serde_json::from_str(include_str!("../../tests/fixtures/text-value-browser.json")).unwrap();
    with_build_context(|ctx| {
        for report in oracle["reports"].as_array().unwrap() {
            let mode = if report["kind"] == "input" {
                Mode::SingleLine
            } else {
                Mode::Multiline
            };
            let state = TextFieldState::new("Initial");
            state.disabled.set(report["state"] == "disabled");
            state.read_only.set(report["state"] == "readonly");
            let mut text = Text::build(ctx).unwrap();
            let scope = Bindings::default();
            let model = Editor::new(
                &scope,
                &state,
                text.editing_handle(),
                mode,
                TextFieldEvents::new(|_| {
                    panic!("Programmatic source assignment must not report a user edit")
                }),
                None,
            );
            for phase in report["phases"].as_array().unwrap() {
                if phase["op"] == "same" {
                    model
                        .handle
                        .selection()
                        .set(TextSelection::collapsed(Cursor::new(0, 1)));
                }
                if let Some(value) = phase["input"].as_str() {
                    state.value.set(value.to_owned());
                }
                let label = format!("{}/{}/{}", report["kind"], report["state"], phase["op"]);
                assert_eq!(
                    model.handle.text(),
                    phase["state"]["value"].as_str().unwrap(),
                    "{label}"
                );
                assert_eq!(selection(&model), phase["state"]["selection"], "{label}");
                assert_eq!(model.history_available.get_val(), (false, false), "{label}");
            }
        }
    });
}

#[test]
fn accessible_replacement_uses_the_same_value_and_selection_rules() {
    let oracle: Value =
        serde_json::from_str(include_str!("../../tests/fixtures/text-value-browser.json")).unwrap();
    with_build_context(|ctx| {
        for report in oracle["reports"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|report| report["state"] == "editable")
        {
            let mode = if report["kind"] == "input" {
                Mode::SingleLine
            } else {
                Mode::Multiline
            };
            let state = TextFieldState::new("Initial");
            let changes = Rc::new(RefCell::new(Vec::new()));
            let recorded = changes.clone();
            let mut text = Text::build(ctx).unwrap();
            let scope = Bindings::default();
            let model = Editor::new(
                &scope,
                &state,
                text.editing_handle(),
                mode,
                TextFieldEvents::new(move |change| {
                    recorded
                        .borrow_mut()
                        .push((change.value.to_owned(), change.reason));
                    Ok(())
                }),
                None,
            );
            for phase in report["phases"].as_array().unwrap().iter().skip(1) {
                if phase["op"] == "same" {
                    model
                        .handle
                        .selection()
                        .set(TextSelection::collapsed(Cursor::new(0, 1)));
                }
                let changed = model.set_value(phase["input"].as_str().unwrap()).unwrap();
                let label = format!("{}/{}", report["kind"], phase["op"]);
                assert_eq!(changed, phase["op"] != "same", "{label}");
                assert_eq!(
                    model.handle.text(),
                    phase["state"]["value"].as_str().unwrap(),
                    "{label}"
                );
                assert_eq!(selection(&model), phase["state"]["selection"], "{label}");
            }
            assert_eq!(changes.borrow().len(), 3);
            assert!(
                changes
                    .borrow()
                    .iter()
                    .all(|(_, reason)| *reason == TextChangeReason::SetValue)
            );
        }
    });
}
