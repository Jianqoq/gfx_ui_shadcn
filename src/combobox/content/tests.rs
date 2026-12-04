use super::{animation::Frame, *};
use crate::{
    combobox::{
        Combobox, ComboboxChangeReason, ComboboxEvents, ComboboxInput, ComboboxItem,
        ComboboxItemProps, ComboboxList, ComboboxState,
    },
    test_frames::idle,
    theme::FONT_INTER,
};
use gfx_ui::{
    hit_test::result::BoxHitTestResult, ids::ElementId, motion::MotionPolicy,
    testing::with_build_context,
};
use serde_json::Value;
use std::{cell::RefCell, rc::Rc, time::Duration};

#[component(hierarchy:root {combo editor})]
struct Host {
    #[child]
    root: Rect,
    #[child]
    combo: Combobox,
    #[child]
    editor: ComboboxInput,
}

#[derive(Clone)]
struct PopupProbe {
    id: ElementId,
    placement: StateCell<Option<Placement>>,
    frame: StateCell<Frame>,
}

const VIEWPORT: (f32, f32) = (980., 660.);

fn build(
    ctx: &mut BuildContext,
    theme: &Theme,
    side: Side,
    state: &ComboboxState<String>,
    events: ComboboxEvents<String>,
) -> (Box<Host>, Rc<RefCell<Option<PopupProbe>>>) {
    ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
    theme.provide_window_text_style(ctx).unwrap();
    let items = State::new(vec![
        "Apple".to_owned(),
        "Banana".to_owned(),
        "Cherry".to_owned(),
    ]);
    let mut host = Host::build(ctx).unwrap();
    host.root.width(px(VIEWPORT.0)).height(px(VIEWPORT.1));
    host.combo
        .configure(ctx, state, events, Some(&items), Some("en-US"))
        .unwrap();
    let combo = host.combo.context();
    host.editor
        .configure(ctx, theme, &combo, Default::default())
        .unwrap();
    host.editor.editor_mut().automation_id("motion-editor");
    host.editor
        .position(absolute())
        .inset_left(px(390.))
        .inset_top(px(280.))
        .width(px(170.));
    let observed = Rc::new(RefCell::new(None));
    let parent = observed.clone();
    let popup_theme = theme.clone();
    host.combo
        .set_content::<ComboboxList, _>(
            ctx,
            theme,
            ComboboxContentProps {
                position: Position {
                    side,
                    ..ComboboxContentProps::default().position
                },
                ..Default::default()
            },
            move |popup, ctx, combo| {
                parent.replace(Some(PopupProbe {
                    id: popup.popup_id(),
                    placement: popup.placement(),
                    frame: popup.motion.frame(),
                }));
                let list = popup.body_mut();
                list.configure(ctx, &popup_theme, combo)?;
                for label in ["Apple", "Banana", "Cherry"] {
                    let combo = combo.clone();
                    let theme = popup_theme.clone();
                    list.body_mut()
                        .handle()
                        .push_with::<ComboboxItem, _>(move |item, ctx| {
                            item.configure(
                                ctx,
                                &theme,
                                &combo,
                                ComboboxItemProps::new(label.to_owned(), label),
                            )
                        })
                        .expect("queue a real popup option");
                }
                Ok(())
            },
        )
        .unwrap();
    (host, observed)
}

#[test]
fn closed_combobox_keeps_its_anchored_geometry_during_the_exit() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let (mut host, observed) = build(
            ctx,
            &theme,
            Side::Bottom,
            &ComboboxState::new(None),
            Default::default(),
        );
        let combo = host.combo.context();
        combo.open().unwrap();
        idle(host.as_mut(), ctx, VIEWPORT).unwrap();
        let popup = observed.borrow().clone().unwrap();
        let opened = popup.placement.get_val();
        assert!(opened.is_some());

        theme
            .motion
            .set(MotionPolicy::Animated(Duration::from_millis(180)));
        combo.close().unwrap();
        idle(host.as_mut(), ctx, VIEWPORT).unwrap();
        assert_eq!(
            popup.placement.get_val(),
            opened,
            "the source paints the exit at its measured origin"
        );
        assert!(ctx.tree.has_node(popup.id));

        theme.motion.set(MotionPolicy::Instant);
        idle(host.as_mut(), ctx, VIEWPORT).unwrap();
        assert!(popup.placement.get_val().is_none());
        assert!(!ctx.tree.has_node(popup.id));
    });
}

fn script_samples(ctx: &mut BuildContext, native: &PopupProbe, expected: &Value, side: Side) {
    ctx.motion_manager.update_animations().unwrap();
    let ids = ctx.motion_manager.get_component_animations(&native.id);
    assert_eq!(ids.len(), 1);
    let id = ids[0];
    assert_eq!(
        ctx.motion_manager.get(id).unwrap().duration,
        Duration::from_millis(expected["duration"].as_u64().unwrap())
    );
    assert_eq!(
        ctx.motion_manager.get(id).unwrap().easing,
        crate::motion::CSS_EASE
    );
    ctx.motion_manager.pause_animation(id);
    for sample in expected["samples"].as_array().unwrap() {
        let time = Duration::from_millis(sample["time"].as_u64().unwrap());
        ctx.motion_manager.get_mut(id).unwrap().seek(time);
        ctx.motion_manager.update_animations().unwrap();
        let phase = expected["phase"].as_str().unwrap();
        let placement = native.placement.get_val().unwrap();
        let frame = native.frame.get_val();
        assert!(
            (f64::from(frame.opacity) - sample["opacity"].as_f64().unwrap()).abs() < 0.0001,
            "{side:?} {phase} {time:?}"
        );
        let css = sample["transform"].as_str().unwrap();
        let parts: Vec<f64> = css
            .split_once('(')
            .unwrap()
            .1
            .trim_end_matches(')')
            .split(',')
            .map(|part| part.trim().parse().unwrap())
            .collect();
        let scale = parts[0];
        let (x, y) = if parts.len() == 16 {
            (parts[12], parts[13])
        } else {
            (parts[4], parts[5])
        };
        let paint = frame.transform(placement, side, Direction::Ltr).as_coeffs();
        let expected = [
            scale,
            0.,
            0.,
            scale,
            x + (1. - scale) * placement.origin.0,
            y + (1. - scale) * placement.origin.1,
        ];
        for (actual, wanted) in paint.into_iter().zip(expected) {
            assert!(
                (actual - wanted).abs() < 0.0002,
                "{side:?} {phase} {time:?} {paint:?} {expected:?}"
            );
        }
    }
}

fn complete(ctx: &mut BuildContext, id: ElementId) {
    ctx.motion_manager.update_animations().unwrap();
    let binding = ctx.motion_manager.get_component_animations(&id)[0];
    // The samples above pause the track. A paused seek publishes geometry but
    // deliberately does not fire a completion notification.
    ctx.motion_manager.resume_animation(binding);
    ctx.motion_manager
        .get_mut(binding)
        .unwrap()
        .seek(Duration::from_millis(100));
    ctx.motion_manager.update_animations().unwrap();
}

#[test]
fn native_popup_matches_the_browser_keyframes_and_interrupted_exit_lifetime() {
    let profiles: Vec<Value> = serde_json::from_str(include_str!(
        "../../../tests/fixtures/combobox-motion-browser.json"
    ))
    .unwrap();
    for profile in profiles {
        with_build_context(|ctx| {
            let side = match profile["side"].as_str().unwrap() {
                "top" => Side::Top,
                "bottom" => Side::Bottom,
                "left" => Side::Left,
                "right" => Side::Right,
                _ => unreachable!(),
            };
            let callbacks = Rc::new(RefCell::new(Vec::new()));
            let notify = callbacks.clone();
            let (mut host, observed) = build(
                ctx,
                &Theme::default(),
                side,
                &ComboboxState::new(None),
                ComboboxEvents {
                    on_open_change_complete: Some(Rc::new(move |open| {
                        notify.borrow_mut().push(open);
                        Ok(())
                    })),
                    ..Default::default()
                },
            );
            let combo = host.combo.context();
            combo.open().unwrap();
            idle(host.as_mut(), ctx, VIEWPORT).unwrap();
            let popup = observed.borrow().clone().unwrap();
            script_samples(ctx, &popup, &profile["opening"], side);
            let compare_completions = |key: &str| {
                assert_eq!(serde_json::json!(*callbacks.borrow()), profile[key]);
            };
            compare_completions("openingCompletions");
            complete(ctx, popup.id);
            let open = idle(host.as_mut(), ctx, VIEWPORT).unwrap();
            assert_eq!(*callbacks.borrow(), [true]);
            let point = open
                .nodes
                .iter()
                .find(|node| node.name.as_deref() == Some("Apple"))
                .unwrap()
                .bounds
                .center()
                .unwrap();
            assert!(
                host.hit_test_portals(&mut BoxHitTestResult::new(), point)
                    .unwrap()
            );

            combo.close().unwrap();
            let closed = idle(host.as_mut(), ctx, VIEWPORT).unwrap();
            assert_eq!(
                closed
                    .unique_node_by_automation_id("motion-editor")
                    .unwrap()
                    .expanded,
                profile["closing"]["expanded"]
                    .as_str()
                    .map(|value| value == "true")
            );
            assert!(
                !host
                    .hit_test_portals(&mut BoxHitTestResult::new(), point)
                    .unwrap(),
                "an exiting popup must let pointer input pass through"
            );
            script_samples(ctx, &popup, &profile["closing"], side);
            compare_completions("reopenCompletions");
            combo.open().unwrap();
            idle(host.as_mut(), ctx, VIEWPORT).unwrap();
            assert_eq!(
                observed.borrow().as_ref().unwrap().id == popup.id,
                profile["kept"].as_bool().unwrap()
            );
            script_samples(ctx, &popup, &profile["reenter"], side);
            complete(ctx, popup.id);
            idle(host.as_mut(), ctx, VIEWPORT).unwrap();
            assert_eq!(*callbacks.borrow(), [true, true]);

            combo.close().unwrap();
            idle(host.as_mut(), ctx, VIEWPORT).unwrap();
            complete(ctx, popup.id);
            idle(host.as_mut(), ctx, VIEWPORT).unwrap();
            compare_completions("completions");
            assert_eq!(
                !ctx.tree.has_node(popup.id),
                profile["removed"].as_bool().unwrap()
            );
        });
    }
}

#[test]
fn multiple_input_clears_without_replacing_the_exiting_options() {
    let source: Vec<Value> = serde_json::from_str(include_str!(
        "../../../tests/fixtures/combobox-motion-query-browser.json"
    ))
    .unwrap();
    with_build_context(|ctx| {
        let theme = Theme::default();
        let state = ComboboxState::multiple_values(vec![]);
        let (mut host, observed) = build(ctx, &theme, Side::Bottom, &state, Default::default());
        let combo = host.combo.context();
        let model = combo.model().unwrap();
        idle(host.as_mut(), ctx, VIEWPORT).unwrap();
        model.insert_editor_text("Ba").unwrap();
        for expected in source {
            let phase = expected["action"].as_str().unwrap();
            match phase {
                "filtered" => {}
                "closing" => {
                    model
                        .request_open(false, ComboboxChangeReason::EscapeKey, None)
                        .unwrap();
                }
                "reopened-during-exit" => {
                    model
                        .request_open(true, ComboboxChangeReason::Keyboard, None)
                        .unwrap();
                }
                "reopened-after-exit" => {
                    model
                        .request_open(false, ComboboxChangeReason::EscapeKey, None)
                        .unwrap();
                    idle(host.as_mut(), ctx, VIEWPORT).unwrap();
                    let popup = observed.borrow().clone().unwrap();
                    complete(ctx, popup.id);
                    idle(host.as_mut(), ctx, VIEWPORT).unwrap();
                    assert!(!ctx.tree.has_node(popup.id));
                    model
                        .request_open(true, ComboboxChangeReason::Keyboard, None)
                        .unwrap();
                }
                _ => unreachable!(),
            }
            idle(host.as_mut(), ctx, VIEWPORT).unwrap();
            let rows = model
                .members()
                .iter()
                .filter_map(super::super::model::Node::value)
                .collect::<Vec<_>>();
            assert_eq!(
                serde_json::json!(*state.input_value.get_ref()),
                expected["editor"],
                "{phase}"
            );
            assert_eq!(serde_json::json!(rows), expected["options"], "{phase}");
        }
    });
}

mod manual_unmount;
mod portal;
