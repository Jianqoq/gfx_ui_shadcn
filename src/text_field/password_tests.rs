//! Independent official Input sequences exercise shared editing, not a second password editor.
use super::*;
use crate::bindings::Bindings;
use gfx_ui::{
    build::Widget,
    elements::Text,
    lib::cosmic_text::Motion,
    testing::{semantic_snapshot, with_build_context},
};
use serde_json::{Value, json};
use std::cell::RefCell;

fn selection(model: &Editor) -> Value {
    let text = model.handle.text();
    let selected = model.handle.selection().get();
    let start = selected.anchor().unwrap_or_default().index;
    let end = selected.active().unwrap_or_default().index;
    json!([
        text[..start.min(end)].encode_utf16().count(),
        text[..start.max(end)].encode_utf16().count()
    ])
}
#[test]
fn editing_and_undo_groups_match_official_plain_and_password_input_sequences() {
    let reference: Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/input-history-browser.json"
    ))
    .unwrap();
    let cases: Value =
        serde_json::from_str(include_str!("../../tests/fixtures/password-cases.json")).unwrap();
    with_build_context(|ctx| {
        for report in reference["reports"].as_array().unwrap() {
            let source = cases
                .as_array()
                .unwrap()
                .iter()
                .find(|case| case["name"] == report["source"])
                .unwrap();
            let state = TextFieldState::new(source["value"].as_str().unwrap());
            state.obscured.set(report["hidden"].as_bool().unwrap());
            state
                .read_only
                .set(source["readOnly"].as_bool().unwrap_or(false));
            let mut text = Text::build(ctx).unwrap();
            text.obscured(&state.obscured);
            let events = Rc::new(RefCell::new(Vec::<String>::new()));
            let recorded = events.clone();
            let scope = Bindings::default();
            let model = Editor::new(
                &scope,
                &state,
                text.editing_handle(),
                Mode::SingleLine,
                TextFieldEvents::new(move |change| {
                    recorded.borrow_mut().push(change.value.to_owned());
                    Ok(())
                }),
                None,
            );
            semantic_snapshot(text.as_mut(), ctx, (600., 240.)).unwrap();
            model.handle.selection().collapse_to_start();
            for phase in report["phases"].as_array().unwrap() {
                let op = phase["op"].as_str().unwrap();
                if let Some(value) = op.strip_prefix("type:") {
                    model.insert(value, TextChangeReason::Input).unwrap();
                } else {
                    match op {
                        "Home" => model.move_cursor(ctx.font_system, Motion::Home, false),
                        "End" => model.move_cursor(ctx.font_system, Motion::End, false),
                        "ArrowLeft" => model.move_cursor(ctx.font_system, Motion::Left, false),
                        "ArrowRight" => model.move_cursor(ctx.font_system, Motion::Right, false),
                        "Backspace" => {
                            model.delete(ctx.font_system, true, false).unwrap();
                        }
                        "Delete" => {
                            model.delete(ctx.font_system, false, false).unwrap();
                        }
                        "Control+a" => {
                            model.handle.selection().select_all();
                            model.selection_changed();
                        }
                        "Control+z" => {
                            model.undo(false).unwrap();
                        }
                        "Control+Shift+z" => {
                            model.undo(true).unwrap();
                        }
                        _ => panic!("Unknown official operation {op}"),
                    }
                }
                let label = format!("{}/{}/{op}", report["name"], report["hidden"]);
                assert_eq!(
                    model.handle.text(),
                    phase["value"].as_str().unwrap(),
                    "{label}"
                );
                assert_eq!(selection(&model), phase["selection"], "{label}");
                assert_eq!(json!(&*events.borrow()), phase["events"], "{label}");
            }
        }
    });
}
#[test]
fn external_reset_clears_preedit_and_history_even_when_the_committed_value_is_already_empty() {
    with_build_context(|ctx| {
        let state = TextFieldState::password("");
        let mut text = Text::build(ctx).unwrap();
        text.obscured(&state.obscured);
        let scope = Bindings::default();
        let model = Editor::new(
            &scope,
            &state,
            text.editing_handle(),
            Mode::SingleLine,
            TextFieldEvents::default(),
            None,
        );
        model.insert("secret", TextChangeReason::Input).unwrap();
        model.handle.selection().select_all();
        model.delete(ctx.font_system, true, false).unwrap();
        assert_eq!(&*state.value.get_ref(), "");
        state.value.set(String::new());
        assert!(
            !model.undo(false).unwrap(),
            "an identical external reset must not restore a secret"
        );
        model.preedit("未提交");
        assert!(model.composing());
        state.value.set(String::new());
        assert!(!model.composing());
        assert!(model.handle.text().is_empty());
        assert!(!model.undo(false).unwrap());
    });
}
#[test]
fn hidden_copy_and_cut_never_export_or_delete_and_live_masking_keeps_undo() {
    with_build_context(|ctx| {
        let state = TextFieldState::password("");
        let mut text = Text::build(ctx).unwrap();
        text.obscured(&state.obscured);
        let scope = Bindings::default();
        let model = Editor::new(
            &scope,
            &state,
            text.editing_handle(),
            Mode::SingleLine,
            TextFieldEvents::default(),
            None,
        );
        model.insert("A😀B", TextChangeReason::Input).unwrap();
        model.handle.selection().select_all();
        let selected = model.handle.selection().get();
        model.copy().unwrap();
        assert!(!model.cut().unwrap());
        assert_eq!(model.handle.text(), "A😀B");
        assert_eq!(model.handle.selection().get(), selected);
        for hidden in [false, true] {
            state.obscured.set(hidden);
            assert_eq!(model.handle.selection().get(), selected);
        }
        assert!(model.undo(false).unwrap());
        assert!(model.handle.text().is_empty());
    });
}
