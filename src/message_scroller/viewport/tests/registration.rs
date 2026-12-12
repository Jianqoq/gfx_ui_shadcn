use super::*;

#[test]
fn duplicate_rows_use_the_registered_messages_visibility_in_source_order() {
    replay("states", 4);
}

#[test]
fn duplicate_registration_during_observation_preserves_threshold_history_until_disconnect() {
    replay("live", 17);
}

#[test]
fn removing_a_superseded_observed_row_keeps_the_newer_registration() {
    replay("removal", 6);
}

fn replay(scenario: &str, count: usize) {
    let oracle: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/message-scroller-registration-browser.json"
    ))
    .unwrap();

    with_build_context(|ctx| {
        let mut case = Case::build(ctx).unwrap();
        let viewport_size = (260., 100.);
        case.root
            .width(px(viewport_size.0))
            .height(px(viewport_size.1));
        let provider = MessageScrollerProvider::new(
            ctx,
            case.root.as_ref(),
            Options {
                opening: Opening::Start,
                previous_item_peek: 0.,
                ..Default::default()
            },
        )
        .unwrap();
        case.viewport
            .apply(ctx, &Theme::default(), &provider)
            .unwrap();
        let content = case.viewport.content_mut();
        content.apply(ctx, &provider).unwrap();
        content.root.pad(px(0.)).gap(px(0.));
        let handle = content.root.handle();
        let old = add_row(&handle, &provider, "shared", 56., 0.);
        add_row(&handle, &provider, "middle", 216., 0.);
        let append = || add_row(&handle, &provider, "shared", 56., 0.);
        let mut extra = (scenario == "states").then(append);
        let mut reading = provider.visibility().unwrap();
        let states = oracle[scenario].as_array().unwrap();
        assert_eq!(states.len(), count);
        for state in states {
            let phase = state["phase"].as_str().unwrap();
            match phase {
                "default" | "initial" => {}
                "register" | "rejoin" => extra = Some(append()),
                "remove" => {
                    handle.remove(extra.take().unwrap()).unwrap();
                }
                "resubscribe" => {
                    drop(reading);
                    reading = provider.visibility().unwrap();
                }
                "remove-old" => {
                    handle.remove(old).unwrap();
                }
                _ if state["scrollTo"].is_number() => {
                    case.viewport
                        .inner
                        .rail
                        .controller()
                        .set_offset(state["scrollTo"].as_f64().unwrap() as f32)
                        .unwrap();
                }
                "end" => assert!(provider.scroll_to_end(Behavior::Instant).unwrap()),
                "start" => assert!(provider.scroll_to_start(Behavior::Instant).unwrap()),
                "id-jump" => assert!(
                    provider
                        .scroll_to_message(
                            "shared",
                            ScrollOptions {
                                behavior: Behavior::Instant,
                                ..Default::default()
                            }
                        )
                        .unwrap()
                ),
                _ => panic!("Unexpected registration phase {phase}"),
            }
            settled_semantic_snapshot(case.as_mut(), ctx, viewport_size).unwrap();
            let current = reading.snapshot().unwrap();
            if phase == "below-half" {
                // The older element can re-enter the visible set without becoming a
                // scroll command target after removal of the last registration.
                assert!(
                    !provider
                        .scroll_to_message("shared", ScrollOptions::default())
                        .unwrap()
                );
            } else if phase == "remove-old" {
                let model = provider.0.model.borrow();
                let newest = model.layout().unwrap().rows.last().unwrap();
                assert_eq!(model.registered_key("shared"), Some(&newest.key));
            } else if phase == "partial" {
                // Transferring observation between readers without a gap keeps the history.
                let next = provider.visibility().unwrap();
                assert_eq!(next.snapshot().unwrap(), current);
                reading = next;
            }
            assert_eq!(
                f64::from(case.viewport.position()),
                state["position"].as_f64().unwrap(),
                "{phase}"
            );
            assert_eq!(
                current.current_anchor_id.as_deref(),
                state["currentAnchorId"].as_str(),
                "{phase}"
            );
            assert_eq!(
                serde_json::json!(current.visible_message_ids),
                state["visibleMessageIds"],
                "{phase}"
            );
        }
    });
}
