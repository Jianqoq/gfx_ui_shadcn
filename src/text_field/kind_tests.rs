use super::{Editor, InputType, Mode, TextChangeReason, TextFieldEvents, TextFieldState};
use crate::bindings::Bindings;
use gfx_ui::{build::Widget, elements::Text, testing::with_build_context};
use serde_json::Value;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

#[test]
fn search_clear_respects_veto_and_availability_and_does_not_restore_old_queries() {
    with_build_context(|ctx| {
        let mut text = Text::build(ctx).unwrap();
        let state = TextFieldState::new("market");
        let bindings = Bindings::default();
        let veto = Rc::new(Cell::new(true));
        let calls = Rc::new(RefCell::new(Vec::new()));
        let gate = veto.clone();
        let changes = calls.clone();
        let model = Editor::new(
            &bindings,
            &state,
            text.editing_handle(),
            Mode::for_input(InputType::Search),
            TextFieldEvents::new(move |change| {
                if change.reason == TextChangeReason::SearchClear {
                    changes.borrow_mut().push(change.value.to_owned());
                    if gate.get() {
                        change.cancel();
                    }
                }
                Ok(())
            }),
            None,
        );
        model.handle.selection().select_all();
        assert!(model.insert("markets", TextChangeReason::Input).unwrap());
        assert!(!model.clear_search().unwrap());
        assert_eq!(state.value.get_ref().as_str(), "markets");
        veto.set(false);
        state.read_only.set(true);
        assert!(!model.clear_search().unwrap());
        state.read_only.set(false);
        state.disabled.set(true);
        assert!(!model.clear_search().unwrap());
        state.disabled.set(false);
        assert!(model.clear_search().unwrap());
        assert!(!model.clear_search().unwrap());
        assert!(!model.undo(false).unwrap());
        assert!(!model.undo(true).unwrap());
        assert!(state.value.get_ref().is_empty());
        assert_eq!(*calls.borrow(), ["", ""]);
        assert!(model.insert("stock", TextChangeReason::Input).unwrap());
        assert!(model.undo(false).unwrap());
        assert!(state.value.get_ref().is_empty());
    });
}

#[test]
fn typed_insertions_keep_native_selection_and_match_browser_value_changes() {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/input-types-browser.json"
    ))
    .unwrap();
    let mut count = 0;
    for profile in fixture["keyboard"].as_array().unwrap() {
        let kind = match profile["kind"].as_str().unwrap() {
            "email" => InputType::Email { multiple: false },
            "emails" => InputType::Email { multiple: true },
            "url" => InputType::Url,
            "tel" => InputType::Telephone,
            other => panic!("Unexpected Input type: {other}"),
        };
        with_build_context(|ctx| {
            let mut text = Text::build(ctx).unwrap();
            let state = TextFieldState::default();
            let changes = Rc::new(Cell::new(0));
            let counter = changes.clone();
            let bindings = Bindings::default();
            let mode = Mode::for_input(kind);
            let model = Editor::new(
                &bindings,
                &state,
                text.editing_handle(),
                mode,
                TextFieldEvents::new(move |_| {
                    counter.set(counter.get() + 1);
                    Ok(())
                }),
                None,
            );
            for step in profile["entries"].as_array().unwrap() {
                match step["key"].as_str().unwrap() {
                    "Backspace" => {
                        model.delete(ctx.font_system, true, false).unwrap();
                    }
                    value => {
                        model.insert(value, TextChangeReason::Input).unwrap();
                    }
                }
                let buffer = model.display.get_ref();
                let actual = mode.edited_value(&buffer);
                let expected = step["value"].as_str().unwrap();
                assert_eq!(actual.as_ref(), expected, "{kind:?} {}", step["key"]);
                assert_eq!(state.value.get_ref().as_str(), expected);
                assert_eq!(changes.get(), step["changes"].as_u64().unwrap() as usize);
                assert_eq!(
                    mode.type_mismatch(&actual).is_none(),
                    step["valid"].as_bool().unwrap()
                );
                assert_eq!(actual.as_ref(), step["entries"][0][1].as_str().unwrap());
                count += 1;
            }
        });
    }
    assert_eq!(count, 23);
}
