use super::*;
use crate::data::{Attributes, DataAttributes, Reading};
use gfx_ui::{
    build::Widget,
    elements::Rect,
    layout::StyleExt,
    lib::taffy::{Dimension, LengthPercentage},
    motion::{Ease, MotionPolicy},
    testing::{settled_semantic_snapshot, with_build_context},
    var::{State, StateCell},
};
use serde_json::{Value, json};
use std::{rc::Rc, time::Duration};

mod keyframe_dimensions;
mod keyframes;
mod phases;
mod presence;
mod render;
mod width;

#[component(hierarchy:root {trigger panel})]
struct Disclosure {
    #[child]
    root: Collapsible,
    #[child]
    trigger: DataAttributes<CollapsibleTrigger>,
    #[child]
    panel: DataAttributes<CollapsibleContent>,
}

#[test]
fn height_transition_measures_the_expanded_panel_including_its_padding() {
    let browser: Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/collapsible-motion-browser.json"
    ))
    .unwrap();
    with_build_context(|ctx| {
        let mut disclosure = Disclosure::build(ctx).unwrap();
        let state = CollapsibleState::default();
        let duration = Duration::from_millis(600);
        let animated = StateCell::new(MotionPolicy::Animated(duration));
        disclosure
            .root
            .configure(ctx, &state, Default::default())
            .unwrap();
        let root = disclosure.root.context();
        disclosure
            .panel
            .root
            .width(Dimension::length(180.0))
            .pad_top(LengthPercentage::length(6.0))
            .pad_right(LengthPercentage::length(8.0))
            .pad_bottom(LengthPercentage::length(10.0))
            .pad_left(LengthPercentage::length(12.0));
        disclosure
            .panel
            .root
            .configure_height_transition(ctx, &animated, duration, Ease::Linear)
            .unwrap();
        let body_height = StateCell::new(Dimension::length(48.0));
        let height = body_height.clone();
        let found = StateCell::new(false);
        disclosure
            .panel
            .root
            .configure::<Rect, _>(
                ctx,
                &root,
                CollapsibleContentProps {
                    hidden_until_found_source: Some(&found),
                    ..Default::default()
                },
                move |body, _| {
                    body.width(Dimension::length(140.0)).height(&height);
                    Ok(())
                },
            )
            .unwrap();
        let index = Reading::new(
            ctx,
            Rc::downgrade(&disclosure.get_base().get_redraw_signal()),
        );
        let panel = disclosure.panel.root.context();
        let id = disclosure.panel.id();
        let size = (240.0, 200.0);
        let frame =
            |disclosure: &mut Disclosure, ctx: &mut gfx_ui::build::BuildContext, time: Duration| {
                let track = ctx.motion_manager.get_component_animations(&id)[0];
                ctx.motion_manager.pause_animation(track);
                ctx.motion_manager.get_mut(track).unwrap().seek(time);
                ctx.motion_manager.update_animations().unwrap();
                settled_semantic_snapshot(disclosure, ctx, size).unwrap();
            };
        let check = |ctx: &gfx_ui::build::BuildContext, step: &str| {
            let expected = &browser[step];
            let css_length = |key| {
                expected[key]
                    .as_str()
                    .unwrap()
                    .strip_suffix("px")
                    .map(|px| px.parse::<f32>().unwrap())
            };
            let dimensions = panel.transition_dimensions();
            assert_eq!(
                dimensions.map(|size| size.width),
                css_length("width"),
                "{step} width variable"
            );
            assert_eq!(
                dimensions.map(|size| size.height),
                css_length("height"),
                "{step} height variable"
            );
            for phase in ["starting", "ending"] {
                assert_eq!(
                    index.contains(ctx, id, &format!("{phase}-style")),
                    expected[phase].as_bool().unwrap(),
                    "{step} {phase}"
                );
            }
            let height = ctx.tree.size(id).unwrap().1;
            let browser_height = expected["displayed"].as_f64().unwrap() as f32;
            assert!(
                (height - browser_height).abs() < 0.03,
                "{step}: height {height}, expected {browser_height}"
            );
        };

        crate::test_frames::idle(disclosure.as_mut(), ctx, size).unwrap();
        state.open.set(true);
        assert!(index.contains(ctx, id, "starting-style"));
        crate::test_frames::idle(disclosure.as_mut(), ctx, size).unwrap();
        let body = panel.body_id().unwrap();
        ctx.motion_manager.update_animations().unwrap();
        frame(disclosure.as_mut(), ctx, duration / 2);
        check(ctx, "opening");
        frame(disclosure.as_mut(), ctx, duration);
        check(ctx, "open");

        body_height.set(Dimension::length(65.0));
        crate::test_frames::idle(disclosure.as_mut(), ctx, size).unwrap();
        check(ctx, "resized");
        assert_eq!(panel.body_id(), Some(body));

        state.open.set(false);
        ctx.motion_manager.update_animations().unwrap();
        frame(disclosure.as_mut(), ctx, duration / 2);
        check(ctx, "closing");
        assert_eq!(panel.body_id(), Some(body));
        frame(disclosure.as_mut(), ctx, duration);
        crate::test_frames::idle(disclosure.as_mut(), ctx, size).unwrap();
        assert!(panel.body_id().is_none());
        assert!(panel.transition_dimensions().is_none());
        assert!(!index.is_mounted(ctx, id));

        found.set(true);
        crate::test_frames::idle(disclosure.as_mut(), ctx, size).unwrap();
        assert_eq!(
            index.contains(ctx, id, "starting-style"),
            browser["found"]["starting"].as_bool().unwrap()
        );
        assert!(panel.reveal().unwrap());
        crate::test_frames::idle(disclosure.as_mut(), ctx, size).unwrap();
        ctx.motion_manager.update_animations().unwrap();
        assert!(panel.transition_dimensions().is_none());
        assert!(!index.contains(ctx, id, "starting-style"));
        assert!(!ctx.motion_manager.has_running_animations());
    });
}

#[test]
fn an_already_mounted_panel_can_configure_or_disable_its_height_transition() {
    with_build_context(|ctx| {
        let mut disclosure = Disclosure::build(ctx).unwrap();
        let state = CollapsibleState::new(true);
        disclosure
            .root
            .configure(ctx, &state, Default::default())
            .unwrap();
        disclosure
            .panel
            .root
            .configure::<Rect, _>(
                ctx,
                &disclosure.root.context(),
                Default::default(),
                |body, _| {
                    body.height(Dimension::length(40.0));
                    Ok(())
                },
            )
            .unwrap();
        let size = (240.0, 200.0);
        crate::test_frames::idle(disclosure.as_mut(), ctx, size).unwrap();
        let panel = disclosure.panel.root.context();
        let body = panel.body_id().unwrap();
        let policy = StateCell::new(MotionPolicy::Animated(Duration::from_secs(1)));
        disclosure
            .panel
            .root
            .configure_height_transition(ctx, &policy, Duration::from_secs(1), Ease::Linear)
            .unwrap();
        crate::test_frames::idle(disclosure.as_mut(), ctx, size).unwrap();
        assert_eq!(panel.body_id(), Some(body));
        let id = disclosure.panel.id();
        assert_eq!(ctx.tree.size(id).unwrap().1, 40.0);
        state.open.set(false);
        assert_eq!(panel.transition_dimensions().unwrap().height, 40.0);
        disclosure
            .panel
            .root
            .configure_height_transition(ctx, &policy, Duration::ZERO, Ease::Linear)
            .unwrap();
        crate::test_frames::idle(disclosure.as_mut(), ctx, size).unwrap();
        ctx.motion_manager.update_animations().unwrap();
        assert!(panel.body_id().is_none());
        assert!(panel.transition_dimensions().is_none());
        assert!(!ctx.motion_manager.has_running_animations());
    });
}

#[test]
fn collapsible_source_attributes_follow_root_state_and_panel_presence() {
    with_build_context(|ctx| {
        let mut disclosure = Disclosure::build(ctx).unwrap();
        let state = CollapsibleState::default();
        let own_disabled = StateCell::new(true);
        disclosure
            .root
            .configure(ctx, &state, Default::default())
            .unwrap();
        let root = disclosure.root.context();
        disclosure
            .trigger
            .root
            .configure(
                ctx,
                &root,
                CollapsibleTriggerProps {
                    disabled_source: Some(&own_disabled),
                    ..Default::default()
                },
            )
            .unwrap();
        let keep_mounted = StateCell::new(false);
        let hidden_until_found = StateCell::new(false);
        disclosure
            .panel
            .root
            .configure::<Rect, _>(
                ctx,
                &root,
                CollapsibleContentProps {
                    keep_mounted_source: Some(&keep_mounted),
                    hidden_until_found_source: Some(&hidden_until_found),
                    ..Default::default()
                },
                |_, _| Ok(()),
            )
            .unwrap();
        let authored = State::new(Attributes::default().with("caller", "content"));
        disclosure.panel.configure(ctx, &authored).unwrap();

        let index = Reading::new(
            ctx,
            Rc::downgrade(&disclosure.get_base().get_redraw_signal()),
        );
        let root_id = disclosure.root.id();
        let trigger = disclosure.trigger.id();
        let panel = disclosure.panel.id();
        let present = |id, key| index.matches(ctx, id, key, "");
        assert!(index.matches(ctx, root_id, "slot", "collapsible"));
        assert!(index.matches(ctx, trigger, "slot", "collapsible-trigger"));
        assert!(present(root_id, "closed"));
        assert!(!present(trigger, "disabled")); // Trigger-only disable is ARIA, not the data flag.
        assert!(!present(trigger, "panel-open"));
        assert_eq!(index.value(ctx, panel, "caller"), None);

        state.disabled.set(true);
        own_disabled.set(false);
        assert!(present(root_id, "disabled"));
        assert!(present(trigger, "disabled")); // Root disabled remains with an enabled Trigger.
        let revision = index.revision();
        own_disabled.set(true);
        own_disabled.set(false);
        assert_eq!(index.revision(), revision);
        state.open.set(true);
        assert!(present(root_id, "open"));
        assert!(!present(root_id, "closed"));
        assert!(present(trigger, "panel-open"));
        assert!(!present(trigger, "open"));
        assert!(index.matches(ctx, panel, "slot", "collapsible-content"));
        assert!(present(panel, "open"));
        assert!(present(panel, "disabled"));
        assert!(index.matches(ctx, panel, "caller", "content"));

        keep_mounted.set(true);
        state.open.set(false);
        assert!(present(panel, "closed"));
        assert!(!present(panel, "open"));
        assert!(!present(trigger, "panel-open"));
        assert!(index.matches(ctx, panel, "caller", "content"));
        hidden_until_found.set(true);
        keep_mounted.set(false);
        state.disabled.set(false);
        assert!(present(panel, "closed"));
        assert!(!present(panel, "disabled"));
        assert!(!present(trigger, "disabled"));
        hidden_until_found.set(false);
        assert_eq!(index.value(ctx, panel, "slot"), None);
        assert_eq!(index.value(ctx, panel, "caller"), None);

        authored.set(
            Attributes::default()
                .with("slot", "authored-panel")
                .without("open"),
        );
        state.open.set(true);
        assert!(index.matches(ctx, panel, "slot", "authored-panel"));
        assert!(!present(panel, "open"));
        authored.set(Attributes::default());
        assert!(index.matches(ctx, panel, "slot", "collapsible-content"));
        assert!(present(panel, "open"));

        let replacement = CollapsibleState::default();
        disclosure
            .root
            .configure(ctx, &replacement, Default::default())
            .unwrap();
        state.disabled.set(true);
        assert!(present(root_id, "closed"));
        assert!(!present(trigger, "disabled"));
        assert!(!index.is_mounted(ctx, panel));
    });
}

#[test]
fn collapsible_part_attributes_match_the_pinned_browser_states() {
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("../../tests/fixtures/collapsible-cases.json")).unwrap();
    let browser: Vec<Value> = serde_json::from_str(include_str!(
        "../../tests/fixtures/collapsible-attributes-browser.json"
    ))
    .unwrap();
    for case in cases {
        with_build_context(|ctx| {
            let mut disclosure = Disclosure::build(ctx).unwrap();
            let flag = |key: &str| case[key].as_bool().unwrap_or(false);
            let state = if flag("controlled") {
                CollapsibleState::controlled(StateCell::new(false))
            } else {
                CollapsibleState::new(flag("open"))
            };
            state.disabled.set(flag("disabled"));
            let veto = flag("veto");
            let events = CollapsibleEvents::new(move |_, event| {
                if veto {
                    event.cancel();
                }
                Ok(())
            });
            disclosure.root.configure(ctx, &state, events).unwrap();
            let root = disclosure.root.context();
            disclosure
                .trigger
                .root
                .configure(
                    ctx,
                    &root,
                    CollapsibleTriggerProps {
                        disabled: case["triggerDisabled"].as_bool(),
                        ..Default::default()
                    },
                )
                .unwrap();
            disclosure
                .panel
                .root
                .configure::<Rect, _>(
                    ctx,
                    &root,
                    CollapsibleContentProps {
                        keep_mounted: flag("keep"),
                        hidden_until_found: flag("found"),
                        ..Default::default()
                    },
                    |_, _| Ok(()),
                )
                .unwrap();
            let index = Reading::new(
                ctx,
                Rc::downgrade(&disclosure.get_base().get_redraw_signal()),
            );
            let name = &case["id"];
            for row in browser.iter().filter(|row| &row["name"] == name) {
                match row["step"].as_str().unwrap() {
                    "initial" => {}
                    "opened" | "unchanged" => {
                        root.request_open(true).unwrap();
                    }
                    "closed" => {
                        root.request_open(false).unwrap();
                    }
                    "revealed" => {
                        disclosure.panel.root.context().reveal().unwrap();
                    }
                    step => panic!("unknown browser fixture step {step}"),
                }
                for (part, id) in [
                    ("root", disclosure.root.id()),
                    ("trigger", disclosure.trigger.id()),
                    ("panel", disclosure.panel.id()),
                ] {
                    let expected = &row[part];
                    assert_eq!(
                        index.is_mounted(ctx, id),
                        !expected.is_null(),
                        "{name}/{part} source presence"
                    );
                    for key in ["slot", "open", "closed", "panel-open", "disabled"] {
                        assert_eq!(
                            json!(index.value(ctx, id, key)),
                            expected[format!("data-{key}")],
                            "{name}/{}/{part}/{key}",
                            row["step"]
                        );
                    }
                }
            }
        });
    }
}
