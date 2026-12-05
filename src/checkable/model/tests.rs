//! Differential native checkbox input transactions against pinned real browser actions.
use super::*;
use crate::checkable::*;
use gfx_ui::{elements::Rect, macros::component, testing::with_build_context};
use serde_json::{Value, json};
#[component(hierarchy:root {input})]
struct Host {
    #[child]
    root: Rect,
    #[child]
    input: Rect,
}
fn configured(ctx: &mut BuildContext, state: &CheckableState) -> (Box<Rect>, Model) {
    let root = Rect::build(ctx).unwrap();
    let model = Model::new(ctx, root.as_ref()).unwrap();
    model
        .configure(ctx, state, StateCell::new(false), Default::default())
        .unwrap();
    (root, model)
}
fn native(model: &Model, name: Option<&str>, events: &RefCell<Vec<Value>>) -> Value {
    let root = model.snapshot().unwrap();
    let input = model.form_snapshot(name).unwrap();
    json!({"root":{"checked":if root.indeterminate{"mixed"}else if root.checked{"true"}else{"false"},
        "disabled":root.disabled,"readOnly":root.read_only,"required":root.required},
        "input":{"checked":input.checked,"mixed":input.indeterminate,"disabled":input.disabled,
            "inputDisabled":input.input_disabled,"value":input.value,"required":input.required,
            "willValidate":input.will_validate,"valueMissing":input.value_missing,"valid":input.valid},
        "form":{"entries":input.entries,"valid":!input.will_validate||input.valid},"events":events.borrow().clone()})
}
fn projected(source: &Value) -> Value {
    let mut s = source.clone();
    s.as_object_mut().unwrap().remove("props");
    s["root"].as_object_mut().unwrap().remove("tag");
    s["root"].as_object_mut().unwrap().remove("opacity");
    s
}
#[test]
fn official_checkable_input_matrix_has_complete_and_hash_verified_sources() {
    use sha2::{Digest, Sha256};
    let cases: Vec<Value> = serde_json::from_str(include_str!(
        "../../../tests/fixtures/checkable-form-cases.json"
    ))
    .unwrap();
    let source: Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/checkable-form-browser.json"
    ))
    .unwrap();
    assert_eq!(cases.len(), 36);
    assert_eq!(source["reports"].as_array().unwrap().len(), cases.len() * 4);
    assert_eq!(
        source["reports"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["phases"].as_array().unwrap().len())
            .sum::<usize>(),
        2160
    );
    for (path, expected) in source["sources"].as_object().unwrap() {
        let content =
            std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap();
        assert_eq!(
            format!("{:x}", Sha256::digest(content)),
            expected.as_str().unwrap(),
            "{path}"
        );
    }
}
#[test]
fn native_hidden_inputs_match_pinned_root_tracking_reset_controlled_and_callback_sequences() {
    let cases: Vec<Value> = serde_json::from_str(include_str!(
        "../../../tests/fixtures/checkable-form-cases.json"
    ))
    .unwrap();
    let source: Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/checkable-form-browser.json"
    ))
    .unwrap();
    for report in source["reports"].as_array().unwrap() {
        let spec = cases.iter().find(|s| s["name"] == report["name"]).unwrap();
        with_build_context(|ctx| {
            let host = Host::build(ctx).unwrap();
            let fieldset =
                crate::scoped::Provider::<crate::fieldset::Disabled>::new(ctx, host.root.as_ref())
                    .unwrap();
            fieldset
                .value()
                .set(crate::fieldset::Disabled(spec["fieldset"] == true));
            let state = if spec["controlled"] == true {
                CheckableState::controlled(StateCell::new(spec["checked"] == true))
            } else {
                CheckableState::new(spec["checked"] == true)
            };
            state.disabled.set(spec["disabled"] == true);
            state.read_only.set(spec["readOnly"] == true);
            state.required.set(spec["required"] == true);
            if let Some(value) = spec["value"].as_str() {
                state.value.set(value.to_owned());
            }
            if let Some(value) = spec["uncheckedValue"].as_str() {
                state.unchecked_value.set(Some(value.to_owned()));
            }
            let model = Model::new(ctx, host.input.as_ref()).unwrap();
            model
                .configure(
                    ctx,
                    &state,
                    StateCell::new(spec["mixed"] == true),
                    Default::default(),
                )
                .unwrap();
            model.prepare(ctx).unwrap();
            let name = if spec.get("fieldName").is_some() {
                spec["fieldName"].as_str()
            } else {
                Some("risk")
            };
            let events = RefCell::new(Vec::new());
            for phase in report["phases"].as_array().unwrap() {
                let op = phase["op"].as_str().unwrap();
                match op {
                    "click" | "space" | "click-readonly" | "click-disabled" | "click-enabled" => {
                        model
                            .request(|value| {
                                events
                                    .borrow_mut()
                                    .push(json!({"value":value,"reason":"none"}));
                                if spec["follow"] == true {
                                    state.checked.set(value);
                                }
                                if spec["disableOnChange"] == true {
                                    state.disabled.set(true);
                                }
                                if spec["readOnlyOnChange"] == true {
                                    state.read_only.set(true);
                                }
                                Ok(if spec["cancel"] == true {
                                    ChangeDecision::Cancel
                                } else {
                                    ChangeDecision::Accept
                                })
                            })
                            .unwrap();
                    }
                    "reset" | "reset-final" => model.reset_input().unwrap(),
                    "readonly" => state.read_only.set(true),
                    "editable" => state.read_only.set(false),
                    "disabled" => state.disabled.set(true),
                    "enabled" => state.disabled.set(false),
                    "required" => state.required.set(true),
                    "value-change" => state.value.set("active".into()),
                    "unchecked-change" => state.unchecked_value.set(Some("idle".into())),
                    "initial" => {}
                    _ => panic!("Unknown source operation {op}"),
                }
                assert_eq!(
                    native(&model, name, &events),
                    projected(&phase["state"]),
                    "{}/{}/{} {op}",
                    report["style"],
                    report["mode"],
                    report["name"]
                );
            }
        });
    }
}
#[test]
fn a_checked_change_callback_disabling_the_root_does_not_cancel_its_accepted_value() {
    with_build_context(|ctx| {
        let state = CheckableState::default();
        let (_root, model) = configured(ctx, &state);
        assert!(
            model
                .request(|_| {
                    state.disabled.set(true);
                    Ok(ChangeDecision::Accept)
                })
                .unwrap()
        );
        assert!(state.checked.get_val());
        assert!(
            model
                .form_snapshot(Some("risk"))
                .unwrap()
                .entries
                .is_empty()
        );
    });
}
#[test]
fn unavailable_roots_never_toggle_and_cancel_or_error_restores_native_checkedness() {
    with_build_context(|ctx| {
        let state = CheckableState::default();
        let (_root, model) = configured(ctx, &state);
        for (disabled, readonly) in [(true, false), (false, true), (true, true)] {
            state.disabled.set(disabled);
            state.read_only.set(readonly);
            assert!(
                !model
                    .request(|_| panic!("Unavailable root invoked callback"))
                    .unwrap()
            );
            assert!(!model.form_snapshot(Some("risk")).unwrap().checked);
        }
        state.disabled.set(false);
        state.read_only.set(false);
        assert!(!model.request(|_| Ok(ChangeDecision::Cancel)).unwrap());
        assert!(model.request(|_| anyhow::bail!("callback error")).is_err());
        assert!(!model.form_snapshot(Some("risk")).unwrap().checked);
        assert!(!state.checked.get_val());
    });
}
#[test]
fn a_reset_keeps_root_and_tracker_while_successful_entries_use_both_actual_inputs() {
    with_build_context(|ctx| {
        let state = CheckableState::new(true);
        state.unchecked_value.set(Some("off".into()));
        let (_root, model) = configured(ctx, &state);
        model.request(|_| Ok(ChangeDecision::Accept)).unwrap();
        assert!(!state.checked.get_val());
        model.reset_input().unwrap();
        assert_eq!(
            model.form_snapshot(Some("risk")).unwrap().entries,
            [("risk".into(), "off".into()), ("risk".into(), "on".into())]
        );
        let calls = Cell::new(0);
        assert!(
            !model
                .request(|_| {
                    calls.set(calls.get() + 1);
                    Ok(ChangeDecision::Accept)
                })
                .unwrap()
        );
        assert_eq!(calls.get(), 0);
        assert_eq!(
            model.form_snapshot(Some("risk")).unwrap().entries,
            [("risk".into(), "off".into())]
        );
    });
}
#[test]
fn reconfiguration_and_retirement_during_callback_supersede_the_old_transaction() {
    with_build_context(|ctx| {
        let first = CheckableState::new(false);
        let second = CheckableState::new(true);
        let (_root, model) = configured(ctx, &first);
        model
            .request(|_| {
                model.configure(ctx, &second, StateCell::new(false), Default::default())?;
                Ok(ChangeDecision::Accept)
            })
            .unwrap();
        assert!(!first.checked.get_val());
        assert!(model.snapshot().unwrap().checked);
        first.checked.set(true);
        first.checked.set(false);
        assert!(model.form_snapshot(None).unwrap().checked);
        second.checked.set(false);
        assert!(!model.form_snapshot(None).unwrap().checked);
        model
            .request(|_| {
                model.retire();
                Ok(ChangeDecision::Accept)
            })
            .unwrap();
        assert!(!second.checked.get_val());
        assert!(model.context().snapshot().is_err());
    });
}
#[test]
fn early_public_observers_read_current_native_state_without_erasing_reset_only_state() {
    with_build_context(|ctx| {
        let state = CheckableState::new(false);
        let context = Rc::new(RefCell::new(None::<CheckableContext>));
        let seen = Rc::new(RefCell::new(Vec::new()));
        let output = seen.clone();
        let weak = context.clone();
        let _watch = state.checked.watch(move |_| {
            if let Some(c) = weak.borrow().as_ref() {
                output
                    .borrow_mut()
                    .push(c.form_snapshot(None).unwrap().checked);
            }
        });
        let (_root, model) = configured(ctx, &state);
        context.replace(Some(model.context()));
        state.checked.set(true);
        assert_eq!(*seen.borrow(), [true]);
        model.reset_input().unwrap();
        assert!(!model.form_snapshot(None).unwrap().checked);
        assert!(model.snapshot().unwrap().checked);
        state.required.set(true);
        assert!(model.form_snapshot(None).unwrap().checked);
    });
}

#[test]
fn checkbox_group_parent_is_unnamed_but_still_a_native_constraint() {
    with_build_context(|ctx| {
        let state = CheckableState::default();
        state.required.set(true);
        state.unchecked_value.set(Some("off".into()));
        let (root, model) = configured(ctx, &state);
        model
            .configure_with_form_name(
                ctx,
                &state,
                StateCell::default(),
                Default::default(),
                FormName::Group {
                    owner: root.id(),
                    name: State::default(),
                    parent: true,
                },
            )
            .unwrap();
        let initial = model.form_snapshot(Some("master")).unwrap();
        assert!(initial.will_validate && initial.value_missing && initial.entries.is_empty());
        model.request(|_| Ok(ChangeDecision::Accept)).unwrap();
        let checked = model.form_snapshot(Some("master")).unwrap();
        assert!(checked.valid && checked.entries.is_empty());
        ctx.validate_owner(root.id()).unwrap();
    });
}

#[test]
fn checkable_custom_validity_survives_reset_and_tracks_constraint_participation() {
    with_build_context(|ctx| {
        let state = CheckableState::new(true);
        let (_root, model) = configured(ctx, &state);
        let context = model.context();
        context
            .set_custom_validity("Check this subscription")
            .unwrap();
        assert_eq!(
            model
                .form_snapshot(Some("alerts"))
                .unwrap()
                .custom_validity
                .as_deref(),
            Some("Check this subscription")
        );
        model.reset_input().unwrap();
        let checked = model.form_snapshot(Some("alerts")).unwrap();
        assert!(checked.will_validate && !checked.valid && !checked.value_missing);
        assert_eq!(checked.entries, [("alerts".into(), "on".into())]);
        state.disabled.set(true);
        let disabled = model.form_snapshot(Some("alerts")).unwrap();
        assert!(!disabled.will_validate && !disabled.valid && disabled.entries.is_empty());
        state.disabled.set(false);
        context.set_custom_validity("").unwrap();
        assert!(model.form_snapshot(Some("alerts")).unwrap().valid);
    });
}
