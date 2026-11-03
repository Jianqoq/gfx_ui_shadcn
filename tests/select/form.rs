//! Public typed native Root projection versus actual official hidden inputs, FormData and Validity.
use gfx_ui_shadcn::{
    gfx_ui::{
        build::{BuildContext, Widget},
        testing::with_build_context,
    },
    select::{Select, SelectEvents, SelectSelection, SelectState},
};
use serde_json::{Value, json};
#[derive(Clone, PartialEq)]
struct Object {
    id: String,
    title: String,
}
fn title(value: &str, empty: bool) -> String {
    if empty {
        String::new()
    } else if value.is_empty() {
        "Empty choice".into()
    } else {
        let first = value.chars().next().unwrap();
        format!(
            "{}{} display",
            first.to_uppercase(),
            &value[first.len_utf8()..]
        )
    }
}
fn compare<T: Clone + PartialEq + 'static>(
    ctx: &mut BuildContext,
    spec: &Value,
    source: &Value,
    state: SelectState<T>,
    next: SelectSelection<T>,
) {
    state.disabled.set(spec["disabled"] == true);
    state.read_only.set(spec["readOnly"] == true);
    state.required.set(spec["required"] == true);
    let root = Select::<T>::build(ctx).unwrap();
    root.configure(ctx, &state, SelectEvents::default())
        .unwrap();
    let owner = root.context();
    for phase in source["phases"].as_array().unwrap().iter().take(2) {
        if phase["op"] == "change" {
            state.value.set(next.clone());
        }
        let data = owner
            .form_snapshot(Some(spec["fieldName"].as_str().unwrap_or("fruit")))
            .unwrap();
        assert_eq!(
            json!({"entries":data.entries,"will_validate":data.will_validate,"value_missing":data.value_missing,"valid":data.valid}),
            phase["state"]["snapshot"],
            "{} {}",
            spec["name"],
            phase["op"]
        );
    }
    ctx.remove(root.id()).unwrap();
    assert!(
        owner.form_snapshot(Some("fruit")).is_err(),
        "retired Root cannot export stale submitted entries"
    );
}
#[test]
fn single_multiple_required_disabled_readonly_empty_and_object_entries_match_the_official_form() {
    let cases: Value =
        serde_json::from_str(include_str!("../fixtures/select-form-cases.json")).unwrap();
    let source: Value =
        serde_json::from_str(include_str!("../fixtures/select-forms-browser.json")).unwrap();
    let mut count = 0;
    for row in source.as_array().unwrap() {
        let spec = cases
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["name"] == row["name"])
            .unwrap();
        with_build_context(|ctx| {
            if spec["object"] == true {
                let initial = Object {
                    id: spec["value"]["id"].as_str().unwrap().into(),
                    title: spec["value"]["title"].as_str().unwrap().into(),
                };
                let state = SelectState::with_serializers(
                    SelectSelection::Single(Some(initial)),
                    |v: &Object| v.title.clone(),
                    |v| v.id.clone(),
                );
                compare(
                    ctx,
                    spec,
                    row,
                    state,
                    SelectSelection::Single(Some(Object {
                        id: "beta".into(),
                        title: "Object beta".into(),
                    })),
                );
            } else {
                let empty = spec["emptyLabel"] == true;
                let mut state = if spec["multiple"] == true {
                    SelectState::multiple_with(
                        spec["value"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(|v| v.as_str().unwrap().to_owned())
                            .collect(),
                        move |v: &String| title(v, empty),
                    )
                } else {
                    SelectState::single_with(
                        spec["value"].as_str().map(str::to_owned),
                        move |v: &String| title(v, empty),
                    )
                };
                if spec["customWire"] == true {
                    state = state.with_submission(|v| format!("wire:{v}"));
                }
                let next = if spec["multiple"] == true {
                    SelectSelection::Multiple(vec!["banana".into(), "apple".into()])
                } else {
                    SelectSelection::Single(Some("banana".into()))
                };
                compare(ctx, spec, row, state, next);
            }
        });
        count += 2;
    }
    assert_eq!(count, 64);
}
#[test]
fn a_value_publication_during_serialization_cannot_return_superseded_entries() {
    use std::{cell::RefCell, rc::Rc};
    with_build_context(|ctx| {
        let shared = Rc::new(RefCell::new(None::<SelectState<String>>));
        let publication = Rc::downgrade(&shared);
        let state = SelectState::new(Some("apple".to_owned())).with_submission(move |value| {
            if value == "apple" {
                publication
                    .upgrade()
                    .unwrap()
                    .borrow()
                    .as_ref()
                    .unwrap()
                    .value
                    .set(SelectSelection::Single(Some("banana".into())));
            }
            value.clone()
        });
        shared.replace(Some(state.clone()));
        let root = Select::<String>::build(ctx).unwrap();
        root.configure(ctx, &state, SelectEvents::default())
            .unwrap();
        assert_eq!(
            root.context().form_snapshot(Some("fruit")).unwrap().entries,
            [("fruit".to_owned(), "banana".to_owned())]
        );
    });
}
#[test]
fn unnamed_entries_do_not_suppress_required_validation_and_nonconverging_serializers_report_errors()
{
    use std::{cell::RefCell, rc::Rc};
    with_build_context(|ctx| {
        let state = SelectState::new(None::<String>);
        state.required.set(true);
        let root = Select::<String>::build(ctx).unwrap();
        root.configure(ctx, &state, SelectEvents::default())
            .unwrap();
        let data = root.context().form_snapshot(None).unwrap();
        assert!(data.entries.is_empty() && data.value_missing && !data.valid);
        let shared = Rc::new(RefCell::new(None::<SelectState<String>>));
        let publication = Rc::downgrade(&shared);
        let state = SelectState::new(Some("apple".to_owned())).with_submission(move |value| {
            let state = publication
                .upgrade()
                .unwrap()
                .borrow()
                .as_ref()
                .unwrap()
                .clone();
            let current = state.value.get_ref().clone();
            state.value.set(current);
            value.clone()
        });
        shared.replace(Some(state.clone()));
        root.configure(ctx, &state, SelectEvents::default())
            .unwrap();
        assert!(root.context().form_snapshot(Some("fruit")).is_err());
    });
}

#[test]
fn the_shared_scalar_text_input_sanitizes_line_breaks_but_multiple_hidden_entries_preserve_them() {
    with_build_context(|ctx| {
        let root = Select::<String>::build(ctx).unwrap();
        let state = SelectState::new(Some("a\r\nb\nc".to_owned()));
        root.configure(ctx, &state, SelectEvents::default())
            .unwrap();
        assert_eq!(
            root.context().form_snapshot(Some("fruit")).unwrap().entries,
            [("fruit".to_owned(), "abc".to_owned())]
        );
        state
            .value
            .set(SelectSelection::Single(Some("\r\n".into())));
        state.required.set(true);
        assert!(
            root.context()
                .form_snapshot(Some("fruit"))
                .unwrap()
                .value_missing
        );
        state.value.set(SelectSelection::Multiple(vec![
            "a\r\nb".into(),
            "\n".into(),
        ]));
        let data = root.context().form_snapshot(Some("fruit")).unwrap();
        assert_eq!(
            data.entries,
            [
                ("fruit".to_owned(), "a\r\nb".to_owned()),
                ("fruit".to_owned(), "\n".to_owned())
            ]
        );
        assert!(data.valid);
    });
}
