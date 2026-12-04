use super::*;
use crate::slider::{SliderCollisionBehavior, SliderScale};
use gfx_ui::{elements::Rect, testing::with_build_context};
fn configured(
    ctx: &mut BuildContext,
    state: &SliderState,
    events: SliderEvents,
) -> (Box<Rect>, Model) {
    let root = Rect::build(ctx).unwrap();
    let model = Model::new(ctx, root.as_ref(), StateCell::new(Direction::Ltr)).unwrap();
    model.configure(ctx, state, events).unwrap();
    (root, model)
}
#[test]
fn explicit_interaction_cancel_retires_capture_without_committing_or_replacing_value() {
    with_build_context(|ctx| {
        let state = SliderState::new(SliderValue::Scalar(20.));
        let commits = Rc::new(Cell::new(0));
        let output = commits.clone();
        let (_root, model) = configured(
            ctx,
            &state,
            SliderEvents {
                on_value_committed: Some(Rc::new(move |_| {
                    output.set(output.get() + 1);
                    Ok(())
                })),
                ..Default::default()
            },
        );
        model.press(0, true, 20.).unwrap();
        model.move_to(40.).unwrap();
        model.context().cancel_interaction().unwrap();
        assert!(!model.snapshot().unwrap().dragging);
        assert!(!model.captured().get_val());
        assert!(!model.move_to(90.).unwrap());
        model.release(false).unwrap();
        assert_eq!(state.value(), Some(SliderValue::Scalar(40.)));
        assert_eq!(commits.get(), 0);
    });
}
#[test]
fn absent_default_uses_first_configured_min_and_scalar_keeps_two_physical_thumbs() {
    with_build_context(|ctx| {
        let state = SliderState::default();
        state.scale.set(SliderScale {
            min: 10.,
            max: 110.,
            ..SliderScale::default()
        });
        let (_root, model) = configured(ctx, &state, SliderEvents::default());
        assert_eq!(model.snapshot().unwrap().value, SliderValue::Scalar(10.));
        assert_eq!(model.snapshot().unwrap().thumb_count, 2);
        assert!(
            !model.press(1, false, 60.).unwrap(),
            "the source's scalar track tie can select an invalid physical ordinal"
        );
        assert!(
            model
                .key(1, SliderKey::Right, false, model.control_direction())
                .unwrap()
        );
        assert_eq!(state.value(), Some(SliderValue::Scalar(11.)));
    });
}
#[test]
fn one_element_array_pointer_proposal_is_scalar_but_default_template_stays_one_thumb() {
    with_build_context(|ctx| {
        let state = SliderState::new(SliderValue::Array(vec![35.]));
        let (_root, model) = configured(ctx, &state, SliderEvents::default());
        model
            .key(0, SliderKey::Right, false, model.control_direction())
            .unwrap();
        assert_eq!(state.value(), Some(SliderValue::Array(vec![36.])));
        model.press(0, false, 60.).unwrap();
        model.release(false).unwrap();
        assert_eq!(state.value(), Some(SliderValue::Scalar(60.)));
        assert_eq!(model.snapshot().unwrap().thumb_count, 1);
    });
}
#[test]
fn controlled_rejection_still_commits_the_last_accepted_pointer_proposal() {
    with_build_context(|ctx| {
        let raw = State::new(SliderValue::Array(vec![20., 70.]));
        let state = SliderState::controlled(raw.clone());
        let commits = Rc::new(RefCell::new(Vec::new()));
        let output = commits.clone();
        let (_root, model) = configured(
            ctx,
            &state,
            SliderEvents {
                on_value_committed: Some(Rc::new(move |c| {
                    output.borrow_mut().push(c.clone());
                    Ok(())
                })),
                ..Default::default()
            },
        );
        model.press(0, true, 20.).unwrap();
        model.move_to(40.).unwrap();
        model.release(false).unwrap();
        assert_eq!(*raw.get_ref(), SliderValue::Array(vec![20., 70.]));
        assert_eq!(commits.borrow().len(), 1);
        assert_eq!(
            commits.borrow()[0].value,
            SliderValue::Array(vec![40., 70.])
        );
        assert_eq!(commits.borrow()[0].reason, SliderChangeReason::Drag);
    });
}
#[test]
fn canceled_swap_does_not_leak_index_or_replace_the_last_accepted_proposal() {
    with_build_context(|ctx| {
        let state = SliderState::new(SliderValue::Array(vec![20., 60., 80.]));
        state.collision.set(SliderCollisionBehavior::Swap);
        let commits = Rc::new(RefCell::new(Vec::new()));
        let output = commits.clone();
        let (_root, model) = configured(
            ctx,
            &state,
            SliderEvents {
                on_value_change: Some(Rc::new(|c| {
                    Ok(if c.active_thumb_index > 0 {
                        ChangeDecision::Cancel
                    } else {
                        ChangeDecision::Accept
                    })
                })),
                on_value_committed: Some(Rc::new(move |c| {
                    output.borrow_mut().push(c.clone());
                    Ok(())
                })),
            },
        );
        model.press(0, true, 20.).unwrap();
        assert!(model.move_to(30.).unwrap());
        assert!(!model.move_to(90.).unwrap());
        assert_eq!(model.active_index(), Some(0));
        model.release(false).unwrap();
        assert_eq!(
            commits.borrow()[0].value,
            SliderValue::Array(vec![30., 60., 80.])
        );
    });
}
#[test]
fn disabling_in_change_cancels_capture_but_does_not_veto_the_accepted_value() {
    with_build_context(|ctx| {
        let state = SliderState::new(SliderValue::Scalar(20.));
        let disabled = state.disabled.clone();
        let (_root, model) = configured(
            ctx,
            &state,
            SliderEvents {
                on_value_change: Some(Rc::new(move |_| {
                    disabled.set(true);
                    Ok(ChangeDecision::Accept)
                })),
                ..Default::default()
            },
        );
        model.press(0, true, 20.).unwrap();
        assert!(model.move_to(40.).unwrap());
        assert_eq!(state.value(), Some(SliderValue::Scalar(40.)));
        assert_eq!(model.active_index(), None);
        assert!(!model.captured().get_val());
        assert!(!model.move_to(50.).unwrap());
    });
}
#[test]
fn keyboard_cancel_errors_and_canceled_capture_never_commit() {
    with_build_context(|ctx| {
        let state = SliderState::new(SliderValue::Array(vec![20., 70.]));
        let (_root, model) = configured(
            ctx,
            &state,
            SliderEvents {
                on_value_change: Some(Rc::new(|_| Ok(ChangeDecision::Cancel))),
                on_value_committed: Some(Rc::new(|_| panic!("canceled changes must not commit"))),
            },
        );
        assert!(
            !model
                .key(0, SliderKey::Right, false, model.control_direction())
                .unwrap()
        );
        assert_eq!(state.value(), Some(SliderValue::Array(vec![20., 70.])));
        model
            .configure(
                ctx,
                &state,
                SliderEvents {
                    on_value_change: Some(Rc::new(|_| anyhow::bail!("failed change"))),
                    ..Default::default()
                },
            )
            .unwrap();
        assert!(
            model
                .key(0, SliderKey::Right, false, model.control_direction())
                .is_err()
        );
        assert_eq!(state.value(), Some(SliderValue::Array(vec![20., 70.])));
        model
            .configure(
                ctx,
                &state,
                SliderEvents {
                    on_value_committed: Some(Rc::new(|_| {
                        panic!("canceled capture must not commit")
                    })),
                    ..Default::default()
                },
            )
            .unwrap();
        model.press(0, true, 20.).unwrap();
        model.move_to(40.).unwrap();
        model.release(true).unwrap();
        assert_eq!(state.value(), Some(SliderValue::Array(vec![40., 70.])));
    });
}
#[test]
fn raw_arrays_stay_unclamped_empty_arrays_have_no_parts_and_invalid_updates_are_errors() {
    with_build_context(|ctx| {
        let state = SliderState::controlled(State::new(SliderValue::Array(vec![120., -20.])));
        let (_root, model) = configured(ctx, &state, SliderEvents::default());
        assert_eq!(model.snapshot().unwrap().values, vec![-20., 120.]);
        state.set_value(SliderValue::Array(vec![]));
        assert_eq!(model.snapshot().unwrap().thumb_count, 0);
        assert!(
            !model
                .key(0, SliderKey::Right, false, model.control_direction())
                .unwrap()
        );
        state.set_value(SliderValue::Scalar(f64::NAN));
        assert!(model.snapshot().is_err());
    });
}
#[test]
fn foreign_window_and_retained_context_cannot_reconfigure_a_retired_owner() {
    let retained = Rc::new(RefCell::new(None));
    let output = retained.clone();
    with_build_context(|ctx| {
        let state = SliderState::default();
        let (_root, model) = configured(ctx, &state, SliderEvents::default());
        with_build_context(|foreign| {
            assert!(
                model
                    .configure(foreign, &state, SliderEvents::default())
                    .is_err()
            )
        });
        *output.borrow_mut() = Some(model.context());
        ctx.remove(model.0.owner).unwrap();
        assert!(model.context().snapshot().is_err());
    });
    assert!(retained.borrow().as_ref().unwrap().snapshot().is_err());
}

#[test]
fn native_controller_matches_all_frozen_browser_keyboard_phases_and_callback_order() {
    use crate::slider::fixtures::fixture;
    use serde_json::Value;
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("../../../tests/fixtures/slider-cases.json")).unwrap();
    let oracle: Value =
        serde_json::from_str(include_str!("../../../tests/fixtures/slider-browser.json")).unwrap();
    fn normalized(v: &Value) -> Value {
        match v {
            Value::Number(n) => serde_json::json!(n.as_f64().unwrap()),
            Value::Array(a) => Value::Array(a.iter().map(normalized).collect()),
            Value::Object(o) => {
                Value::Object(o.iter().map(|(k, v)| (k.clone(), normalized(v))).collect())
            }
            _ => v.clone(),
        }
    }
    let mut checked = 0;
    for report in oracle["reports"].as_array().unwrap() {
        let case = cases.iter().find(|c| c["name"] == report["name"]).unwrap();
        with_build_context(|ctx| {
            let (state, events, log, direction) = fixture(case);
            let root = Rect::build(ctx).unwrap();
            let model = Model::new(ctx, root.as_ref(), StateCell::new(direction)).unwrap();
            model.configure(ctx, &state, events).unwrap();
            for phase in report["phases"].as_array().unwrap().iter().take(5) {
                let op = phase["op"].as_str().unwrap();
                match op {
                    "right" => {
                        model
                            .key(0, SliderKey::Right, false, model.control_direction())
                            .unwrap();
                    }
                    "large-up" => {
                        model
                            .key(0, SliderKey::Up, true, model.control_direction())
                            .unwrap();
                    }
                    "end" => {
                        model
                            .key(0, SliderKey::End, false, model.control_direction())
                            .unwrap();
                    }
                    "home-last" => {
                        let count = model.snapshot().unwrap().thumb_count;
                        if count > 0 {
                            model
                                .key(count - 1, SliderKey::Home, false, model.control_direction())
                                .unwrap();
                        }
                    }
                    _ => {}
                }
                let s = model.snapshot().unwrap();
                let values: Vec<_> = (0..s.thumb_count)
                    .map(|i| {
                        s.values[if matches!(s.value, SliderValue::Array(_)) {
                            i
                        } else {
                            0
                        }]
                    })
                    .collect();
                let expected: Vec<_> = phase["state"]["thumbs"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v["now"].as_f64().unwrap())
                    .collect();
                assert_eq!(values, expected, "{} {op}", report["name"]);
                assert_eq!(
                    normalized(&Value::Array(log.borrow().clone())),
                    normalized(&phase["state"]["events"]),
                    "{} {op} callback order",
                    report["name"]
                );
                checked += 1;
            }
        });
    }
    assert_eq!(checked, 500);
}

#[test]
fn overlapping_maxima_rewind_only_a_direct_thumb_press_not_a_track_tie() {
    for direct in [false, true] {
        with_build_context(|ctx| {
            let state = SliderState::new(SliderValue::Array(vec![100., 100.]));
            let (_root, model) = configured(ctx, &state, SliderEvents::default());
            model.press(1, direct, 60.).unwrap();
            assert_eq!(model.active_index(), Some(if direct { 0 } else { 1 }));
            if direct {
                model.move_to(60.).unwrap();
            }
            assert_eq!(
                state.value(),
                Some(SliderValue::Array(if direct {
                    vec![60., 100.]
                } else {
                    vec![60., 60.]
                }))
            );
            model.release(false).unwrap();
        });
    }
}

#[test]
fn host_publications_retain_signed_zero_without_emitting_numeric_change_callbacks() {
    for scalar in [false, true] {
        for controlled in [false, true] {
            with_build_context(|ctx| {
                let number = |n| {
                    if scalar {
                        SliderValue::Scalar(n)
                    } else {
                        SliderValue::Array(vec![n, 70.])
                    }
                };
                let state = if controlled {
                    SliderState::controlled(State::new(number(-0.)))
                } else {
                    SliderState::new(number(-0.))
                };
                let changes = Rc::new(Cell::new(0));
                let count = changes.clone();
                let (_root, model) = configured(
                    ctx,
                    &state,
                    SliderEvents {
                        on_value_change: Some(Rc::new(move |_| {
                            count.set(count.get() + 1);
                            Ok(ChangeDecision::Accept)
                        })),
                        ..Default::default()
                    },
                );
                assert!(
                    !model.input(0, 0.).unwrap(),
                    "numeric proposals still use equality of numbers"
                );
                assert_eq!(changes.get(), 0);
                state.set_value(number(0.));
                let first = |v: SliderValue| match v {
                    SliderValue::Scalar(v) => v,
                    SliderValue::Array(v) => v[0],
                };
                assert_eq!(first(state.value().unwrap()).to_bits(), 0);
                assert_eq!(first(model.snapshot().unwrap().value).to_bits(), 0);
                assert_eq!(changes.get(), 0, "host publications are not user proposals");
            });
        }
    }
}
#[test]
fn direct_controlled_publications_refresh_snapshot_number_identity() {
    for scalar in [false, true] {
        with_build_context(|ctx| {
            let number = |n| {
                if scalar {
                    SliderValue::Scalar(n)
                } else {
                    SliderValue::Array(vec![n, 70.])
                }
            };
            let raw = State::new(number(-0.));
            let state = SliderState::controlled(raw.clone());
            let (_root, model) = configured(ctx, &state, SliderEvents::default());
            raw.set(number(0.));
            let snapshot = model.snapshot().unwrap();
            let first = match snapshot.value {
                SliderValue::Scalar(v) => v,
                SliderValue::Array(v) => v[0],
            };
            assert_eq!(
                first.to_bits(),
                0,
                "the native view cache must retain the newly published property"
            );
            assert_eq!(snapshot.values[0].to_bits(), 0);
        });
    }
}

#[test]
fn rejected_candidates_cannot_replace_a_committed_slider_configuration() {
    use gfx_ui::{elements::DynChildren, testing::semantic_snapshot};
    with_build_context(|ctx| {
        let original = SliderState::new(SliderValue::Array(vec![20., 70.]));
        let (_root, model) = configured(ctx, &original, SliderEvents::default());
        let candidate = model.clone();
        let mut host = DynChildren::build(ctx).unwrap();
        host.handle()
            .push_with::<Rect, _>(move |_, ctx| {
                candidate.configure(
                    ctx,
                    &SliderState::new(SliderValue::Scalar(90.)),
                    SliderEvents::default(),
                )?;
                Err(anyhow::anyhow!("Reject after attempting to reconfigure another owner").into())
            })
            .unwrap();
        assert!(semantic_snapshot(host.as_mut(), ctx, (100., 100.)).is_err());
        assert_eq!(
            model.snapshot().unwrap().value,
            SliderValue::Array(vec![20., 70.])
        );
        assert!(
            model
                .key(0, SliderKey::Right, false, model.control_direction())
                .unwrap()
        );
        assert_eq!(original.value(), Some(SliderValue::Array(vec![21., 70.])));
    });
}

#[test]
fn retained_single_value_thumbs_share_the_official_logical_index_in_every_path() {
    with_build_context(|ctx| {
        for action in ["key", "input", "press", "form"] {
            let state = SliderState::new(SliderValue::Array(vec![10., 80.]));
            let events = Rc::new(RefCell::new(Vec::new()));
            let output = events.clone();
            let (_root, model) = configured(
                ctx,
                &state,
                SliderEvents {
                    on_value_change: Some(Rc::new(move |change| {
                        output.borrow_mut().push(change.clone());
                        Ok(ChangeDecision::Accept)
                    })),
                    ..Default::default()
                },
            );
            state.set_value(SliderValue::Array(vec![25.]));
            assert_eq!(model.snapshot().unwrap().thumb_count, 2);
            let expected = match action {
                "key" => {
                    assert!(
                        model
                            .key(1, SliderKey::Right, false, model.control_direction())
                            .unwrap()
                    );
                    Some(SliderValue::Array(vec![26.]))
                }
                "input" => {
                    assert!(model.input(1, 27.).unwrap());
                    Some(SliderValue::Array(vec![27.]))
                }
                "press" => {
                    // A blank-track tie still refers to a physical ordinal. Only a direct
                    // thumb's own event publishes its shared logical index.
                    assert!(!model.press(1, false, 30.).unwrap());
                    assert!(model.press(1, true, 25.).unwrap());
                    assert_eq!(model.active_index(), Some(0));
                    assert!(model.move_to(30.).unwrap());
                    model.release(false).unwrap();
                    Some(SliderValue::Scalar(30.))
                }
                "form" => {
                    let form = model.context().form_snapshot(Some("allocation")).unwrap();
                    assert_eq!(form.input_values, ["25", "25"]);
                    assert_eq!(
                        form.entries,
                        [
                            ("allocation".into(), "25".into()),
                            ("allocation".into(), "25".into())
                        ]
                    );
                    None
                }
                _ => unreachable!(),
            };
            if let Some(value) = expected {
                assert_eq!(state.value().unwrap(), value, "{action}: callback shape");
                assert_eq!(events.borrow().len(), 1);
                assert_eq!(events.borrow()[0].active_thumb_index, 0);
            } else {
                assert!(events.borrow().is_empty());
            }
        }
    });
}
