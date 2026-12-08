use super::{Editor, InputType, Mode, TextChangeReason, TextFieldEvents, TextFieldState};
use crate::bindings::Bindings;
use gfx_ui::{build::Widget, elements::Text, testing::with_build_context};
use serde_json::Value;
use std::{cell::Cell, rc::Rc};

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
