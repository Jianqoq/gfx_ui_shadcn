use super::*;
use crate::select::{SelectChangeReason, SelectFocusInteraction, final_focus::CloseFocus};
use crate::style::Style;
use crate::theme::Mode;
use gfx_ui::{hit_test::result::BoxHitTestResult, ids::ElementId};

#[derive(Clone)]
struct Popup {
    owner: ElementId,
    id: ElementId,
    progress: StateCell<f32>,
    paint: StateCell<f32>,
}

#[test]
fn manual_release_keeps_warm_rows_and_retires_cold_rows_as_in_chromium() {
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/select-manual-unmount-browser.json"
    ))
    .unwrap();
    for case in cases.into_iter().filter(|c| c["preserve"] == true) {
        gfx_ui::testing::with_build_context(|ctx| {
            ctx.font_system
                .db_mut()
                .load_font_data(crate::theme::FONT_INTER.to_vec());
            let mut host = Host::build(ctx).unwrap();
            let viewport = (760., 640.);
            host.width(px(viewport.0)).height(px(viewport.1));
            let style = if case["style"] == "vega" {
                Style::Vega
            } else {
                Style::Nova
            };
            let theme = Theme::new(Mode::Light, style);
            theme.motion.set(MotionPolicy::Instant);
            let state = SelectState::single_with(Some("apple".to_owned()), Clone::clone)
                .with_manual_unmount();
            let callback = case["callback"].as_str().map(str::to_owned);
            let controlled = callback.is_some() && case["name"] != "callback-cold";
            let open = state.open.clone();
            let state = if controlled {
                state.with_controlled_open(open.clone())
            } else {
                state
            };
            state.modal.set(false);
            let owner = host.select.context();
            let requests = Rc::new(RefCell::new(Vec::new()));
            let observed_requests = requests.clone();
            let release = owner.clone();
            let completions = Rc::new(RefCell::new(Vec::new()));
            let output = completions.clone();
            host.select
                .configure(
                    ctx,
                    &state,
                    SelectEvents {
                        on_open_change: Some(Rc::new(move |next, event| {
                            if !next && let Some(callback) = callback.as_deref() {
                                assert_eq!(event.reason, SelectChangeReason::EscapeKey);
                                observed_requests.borrow_mut().push("escape-key");
                                release.unmount()?;
                                if callback == "cancel" {
                                    event.cancel();
                                } else if callback == "accept" && controlled {
                                    open.set(false);
                                }
                            }
                            Ok(())
                        })),
                        on_open_change_complete: Some(Rc::new(move |open| {
                            output.borrow_mut().push(open);
                            Ok(())
                        })),
                        ..Default::default()
                    },
                )
                .unwrap();
            host.trigger
                .configure(ctx, &theme, &owner, SelectTriggerProps::default())
                .unwrap();
            host.trigger
                .position(absolute())
                .inset_left(px(48.))
                .inset_top(px(48.));
            host.trigger
                .content_mut()
                .configure(ctx, &owner, "Choose")
                .unwrap();
            let current = Rc::new(RefCell::new(None));
            let capture = current.clone();
            let palette = theme.clone();
            host.select
                .set_content::<SelectItem, _>(
                    ctx,
                    &theme,
                    SelectContentProps {
                        align_item_with_trigger: false,
                        ..Default::default()
                    },
                    move |content, ctx, owner| {
                        content.set_final_focus(SelectFinalFocus::Preserve);
                        content.popup_mut().automation_id("manual-popup");
                        capture.replace(Some(Popup {
                            owner: content.id(),
                            id: content.popup_id(),
                            progress: content.progress.clone(),
                            paint: content.paint_progress.clone(),
                        }));
                        content.body_mut().configure(
                            ctx,
                            &palette,
                            owner,
                            SelectItemProps::new("apple".into(), "Apple"),
                        )
                    },
                )
                .unwrap();
            if case["warm"] == true {
                owner.model().unwrap().force_mount();
            }
            let mut mounted_ids = Vec::new();
            let reading = Reading::new(ctx, Rc::downgrade(&host.get_base().get_redraw_signal()));
            for (step, expected) in case["frames"].as_array().unwrap().iter().enumerate() {
                let action = expected["action"].as_str().unwrap();
                match action {
                    "initial" => (),
                    "open" | "close" => {
                        theme.motion.set(MotionPolicy::Instant);
                        state.open.set(action == "open");
                    }
                    "close-in-flight" => {
                        theme
                            .motion
                            .set(MotionPolicy::Animated(Duration::from_millis(100)));
                        state.open.set(false);
                        frames::idle(host.as_mut(), ctx, viewport).unwrap();
                        let popup = current.borrow().clone().unwrap();
                        ctx.motion_manager.update_animations().unwrap();
                        let binding = ctx.motion_manager.get_component_animations(&popup.owner)[0];
                        ctx.motion_manager.pause_animation(binding);
                        ctx.motion_manager
                            .seek_component_animations(&popup.owner, Duration::from_millis(40))
                            .unwrap();
                        ctx.motion_manager.update_animations().unwrap();
                        let progress = popup.progress.get_val();
                        assert!(progress > 0. && progress < 1.);
                    }
                    "release" => owner.unmount().unwrap(),
                    "escape" => {
                        owner
                            .model()
                            .unwrap()
                            .request_open_with_focus(
                                false,
                                SelectChangeReason::EscapeKey,
                                None,
                                Some(CloseFocus::new(Some(SelectFocusInteraction::Keyboard))),
                            )
                            .unwrap();
                        assert_eq!(serde_json::json!(*requests.borrow()), expected["requests"]);
                    }
                    _ => unreachable!(),
                }
                let snapshot = frames::idle(host.as_mut(), ctx, viewport).unwrap();
                let popup = current
                    .borrow()
                    .clone()
                    .filter(|popup| ctx.tree.has_node(popup.id));
                let identity = popup.as_ref().map(|popup| {
                    if !mounted_ids.contains(&popup.id) {
                        mounted_ids.push(popup.id);
                    }
                    mounted_ids.iter().position(|id| *id == popup.id).unwrap() + 1
                });
                let painted = popup
                    .as_ref()
                    .is_some_and(|popup| popup.paint.get_val() > 0.);
                let ending = popup
                    .as_ref()
                    .is_some_and(|popup| reading.contains(ctx, popup.id, "ending-style"));
                let observed = serde_json::json!({
                    "identity": identity,
                    "open": state.open.get_val(),
                    "painted": painted,
                    "ending": ending,
                    "value": *owner.displayed_value().unwrap().get_ref(),
                    "complete": *completions.borrow(),
                });
                for (key, value) in observed.as_object().unwrap() {
                    assert_eq!(
                        value, &expected[key],
                        "{} {} step {step} ({action}) {key}",
                        case["style"], case["name"]
                    );
                }
                assert_eq!(
                    snapshot
                        .unique_node_by_automation_id("manual-popup")
                        .is_some(),
                    painted,
                    "step {step} exposes the painted source popup",
                );
                if painted && expected["pointer"] == "none" {
                    let point = snapshot
                        .unique_node_by_automation_id("manual-popup")
                        .unwrap()
                        .bounds
                        .center()
                        .unwrap();
                    assert!(
                        !host
                            .hit_test_portals(&mut BoxHitTestResult::new(), point)
                            .unwrap()
                    );
                }
            }
        });
    }
}
