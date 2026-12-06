#[path = "../examples/support/collapsible_fixture.rs"]
mod fixture;
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    collapsible::{
        Collapsible, CollapsibleChangeReason, CollapsibleContent, CollapsibleContentProps,
        CollapsibleContentStatus, CollapsibleEvents, CollapsibleState, CollapsibleTrigger,
        CollapsibleTriggerProps,
    },
    gfx_ui::{
        self,
        build::Widget,
        elements::{Rect, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        testing::{settled_semantic_snapshot, with_build_context},
        var::{State, StateCell},
    },
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};
#[component(hierarchy:root {trigger panel})]
struct Scene {
    #[child]
    root: Collapsible,
    #[child]
    trigger: CollapsibleTrigger,
    #[child]
    panel: CollapsibleContent,
}
fn frame(scene: &mut Scene, ctx: &mut gfx_ui::build::BuildContext) {
    frames::idle(scene, ctx, (300.0, 400.0)).unwrap();
}

#[test]
fn an_overshooting_height_curve_keeps_the_panel_until_motion_finishes() {
    use gfx_ui::motion::{Ease, MotionPolicy};

    let browser: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/collapsible-motion-browser.json")).unwrap();
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        let state = CollapsibleState::new(true);
        scene
            .root
            .configure(ctx, &state, Default::default())
            .unwrap();
        let duration = Duration::from_millis(600);
        let policy = StateCell::new(MotionPolicy::Animated(duration));
        let easing = Ease::CubicBezier(0.3, 1.6, 0.6, 1.6);
        assert!(easing.sample(0.5).unwrap() > 1.0);
        scene
            .panel
            .width(px(180.0))
            .pad_top(px(6.0))
            .pad_bottom(px(10.0));
        scene
            .panel
            .configure_height_transition(ctx, &policy, duration, easing)
            .unwrap();
        scene
            .panel
            .configure::<Rect, _>(ctx, &scene.root.context(), Default::default(), |body, _| {
                body.height(px(48.0));
                Ok(())
            })
            .unwrap();
        frame(&mut scene, ctx);
        let panel = scene.panel.context();
        let body = panel.body_id().unwrap();
        state.open.set(false);
        ctx.motion_manager.update_animations().unwrap();
        let track = ctx
            .motion_manager
            .get_component_animations(&scene.panel.id())[0];
        ctx.motion_manager.pause_animation(track);
        ctx.motion_manager
            .get_mut(track)
            .unwrap()
            .seek(duration / 2);
        ctx.motion_manager.update_animations().unwrap();
        frame(&mut scene, ctx);
        assert_eq!(
            ctx.tree.size(scene.panel.id()).unwrap().1,
            browser["overshoot"]["displayed"].as_f64().unwrap() as f32
        );
        assert_eq!(panel.status(), CollapsibleContentStatus::Exiting);
        assert_eq!(panel.body_id(), Some(body));

        ctx.motion_manager.get_mut(track).unwrap().seek(duration);
        ctx.motion_manager.update_animations().unwrap();
        frame(&mut scene, ctx);
        assert_eq!(panel.status(), CollapsibleContentStatus::Unmounted);
        assert!(panel.body_id().is_none());
    });
}
#[test]
fn open_proposals_preserve_cancel_errors_controlled_and_explicit_publications() {
    with_build_context(|ctx| {
        let mut root = Collapsible::build(ctx).unwrap();
        let state = CollapsibleState::default();
        root.configure(
            ctx,
            &state,
            CollapsibleEvents::new(|_, e| {
                e.cancel();
                Ok(())
            }),
        )
        .unwrap();
        assert!(!root.context().request_open(true).unwrap());
        assert!(!state.open.get_val());
        root.configure(
            ctx,
            &state,
            CollapsibleEvents::new(|_, _| anyhow::bail!("veto error")),
        )
        .unwrap();
        assert!(root.context().request_open(true).is_err());
        assert!(!state.open.get_val());
        let controlled = CollapsibleState::controlled(StateCell::new(false));
        let calls = Rc::new(Cell::new(0));
        let count = calls.clone();
        root.configure(
            ctx,
            &controlled,
            CollapsibleEvents::new(move |next, _| {
                assert!(next);
                count.set(count.get() + 1);
                Ok(())
            }),
        )
        .unwrap();
        assert!(root.context().request_open(true).unwrap());
        assert_eq!(calls.get(), 1);
        assert!(!controlled.open.get_val());
        let explicit = state.open.clone();
        root.configure(
            ctx,
            &state,
            CollapsibleEvents::new(move |_, _| {
                explicit.set(false);
                Ok(())
            }),
        )
        .unwrap();
        root.context().request_open(true).unwrap();
        assert!(!state.open.get_val());
        root.configure(ctx, &state, CollapsibleEvents::default())
            .unwrap();
        root.context().request_open(true).unwrap();
        assert!(state.open.get_val());
    });
}
#[test]
fn reentrant_requests_and_retired_sources_cannot_overwrite_the_current_root() {
    with_build_context(|ctx| {
        let mut root = Collapsible::build(ctx).unwrap();
        let state = CollapsibleState::default();
        let nested = root.context();
        root.configure(
            ctx,
            &state,
            CollapsibleEvents::new(move |next, _| {
                if next {
                    nested.request_open(false)?;
                }
                Ok(())
            }),
        )
        .unwrap();
        assert!(!root.context().request_open(true).unwrap());
        assert!(!state.open.get_val());
        let replacement = CollapsibleState::new(true);
        root.configure(ctx, &replacement, CollapsibleEvents::default())
            .unwrap();
        state.open.set(true);
        state.open.set(false);
        assert!(root.context().snapshot().unwrap().open);
        let context = root.context();
        ctx.remove(root.id()).unwrap();
        assert!(context.request_open(false).is_err());
    });
}
#[test]
fn default_closed_content_is_not_constructed_and_close_releases_its_state() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        let state = CollapsibleState::default();
        scene
            .root
            .configure(ctx, &state, CollapsibleEvents::default())
            .unwrap();
        let calls = Rc::new(Cell::new(0));
        let count = calls.clone();
        let current = Rc::new(RefCell::new(None::<State<String>>));
        let body = current.clone();
        scene
            .panel
            .configure::<Text, _>(
                ctx,
                &scene.root.context(),
                CollapsibleContentProps::default(),
                move |text, _| {
                    count.set(count.get() + 1);
                    let value = State::new("fresh".to_owned());
                    text.text(&value).accessible_name(&value);
                    *body.borrow_mut() = Some(value);
                    Ok(())
                },
            )
            .unwrap();
        frame(&mut scene, ctx);
        assert_eq!(calls.get(), 0);
        assert_eq!(scene.panel.context().body_id(), None);
        state.open.set(true);
        frame(&mut scene, ctx);
        let first = scene.panel.context().body_id().unwrap();
        assert_eq!(calls.get(), 1);
        current.borrow().as_ref().unwrap().set("edited".to_owned());
        assert_eq!(
            ctx.tree
                .node(scene.panel.id())
                .unwrap()
                .child_ids()
                .collect::<Vec<_>>(),
            vec![first],
            "body alias added a layout wrapper"
        );
        state.open.set(false);
        frame(&mut scene, ctx);
        assert!(!ctx.tree.has_node(first));
        assert_eq!(scene.panel.context().body_id(), None);
        state.open.set(true);
        frame(&mut scene, ctx);
        assert_eq!(calls.get(), 2);
        assert_ne!(scene.panel.context().body_id(), Some(first));
        assert_eq!(*current.borrow().as_ref().unwrap().get_ref(), "fresh");
    });
}
#[test]
fn keep_mounted_retains_local_state_and_live_retention_can_release_it() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        let state = CollapsibleState::default();
        scene
            .root
            .configure(ctx, &state, CollapsibleEvents::default())
            .unwrap();
        let keep = StateCell::new(true);
        let calls = Rc::new(Cell::new(0));
        let count = calls.clone();
        scene
            .panel
            .configure::<Rect, _>(
                ctx,
                &scene.root.context(),
                CollapsibleContentProps {
                    keep_mounted_source: Some(&keep),
                    ..Default::default()
                },
                move |body, _| {
                    count.set(count.get() + 1);
                    body.width(px(60.0)).height(px(20.0));
                    Ok(())
                },
            )
            .unwrap();
        frame(&mut scene, ctx);
        let id = scene.panel.context().body_id().unwrap();
        assert_eq!(
            scene.panel.context().status(),
            CollapsibleContentStatus::Retained
        );
        assert!(!scene.panel.is_visible());
        state.open.set(true);
        frame(&mut scene, ctx);
        assert!(scene.panel.is_visible());
        state.open.set(false);
        frame(&mut scene, ctx);
        state.open.set(true);
        frame(&mut scene, ctx);
        assert_eq!(calls.get(), 1);
        assert_eq!(scene.panel.context().body_id(), Some(id));
        state.open.set(false);
        keep.set(false);
        frame(&mut scene, ctx);
        assert_eq!(scene.panel.context().body_id(), None);
        assert!(!ctx.tree.has_node(id));
    });
}
#[test]
fn hidden_until_found_keeps_own_padding_but_skips_children_and_can_reveal_disabled_roots() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        let state = CollapsibleState::default();
        state.disabled.set(true);
        let reason = Rc::new(Cell::new(CollapsibleChangeReason::TriggerPress));
        let received = reason.clone();
        scene
            .root
            .configure(
                ctx,
                &state,
                CollapsibleEvents::new(move |_, e| {
                    received.set(e.reason);
                    Ok(())
                }),
            )
            .unwrap();
        scene.panel.pad(px(8.0));
        scene
            .panel
            .configure::<Rect, _>(
                ctx,
                &scene.root.context(),
                CollapsibleContentProps {
                    hidden_until_found: true,
                    ..Default::default()
                },
                |body, _| {
                    body.width(px(60.0)).height(px(20.0));
                    Ok(())
                },
            )
            .unwrap();
        frame(&mut scene, ctx);
        let id = scene.panel.context().body_id().unwrap();
        assert_eq!(scene.panel.get_base().get_size().1, 16.0);
        assert!(scene.panel.context().reveal().unwrap());
        frame(&mut scene, ctx);
        assert!(state.open.get_val());
        assert_eq!(reason.get(), CollapsibleChangeReason::None);
        assert_eq!(scene.panel.context().body_id(), Some(id));
        assert_eq!(scene.panel.get_base().get_size().1, 36.0);
    });
}
#[test]
fn trigger_disabled_override_and_expanded_relationships_follow_the_primitive() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        let state = CollapsibleState::new(true);
        state.disabled.set(true);
        scene
            .root
            .configure(ctx, &state, CollapsibleEvents::default())
            .unwrap();
        scene
            .trigger
            .configure(
                ctx,
                &scene.root.context(),
                CollapsibleTriggerProps {
                    accessible_name: Some("Details"),
                    ..Default::default()
                },
            )
            .unwrap();
        scene.trigger.automation_id("toggle");
        scene.panel.automation_id("panel");
        scene
            .trigger
            .content_mut()
            .handle()
            .push_with::<Text, _>(|text, _| {
                text.text("Details".to_owned());
                Ok(())
            })
            .unwrap();
        scene
            .panel
            .configure::<Rect, _>(
                ctx,
                &scene.root.context(),
                CollapsibleContentProps::default(),
                |body, _| {
                    body.height(px(20.0));
                    Ok(())
                },
            )
            .unwrap();
        let snapshot = frames::idle(&mut *scene, ctx, (300.0, 400.0)).unwrap();
        let node = snapshot.unique_node_by_automation_id("toggle").unwrap();
        assert!(node.disabled && node.focusable);
        assert!(!node.expandable);
        assert_eq!(node.expanded, Some(true));
        assert_eq!(
            node.controls,
            vec![snapshot.unique_node_by_automation_id("panel").unwrap().id]
        );
        scene
            .trigger
            .configure(
                ctx,
                &scene.root.context(),
                CollapsibleTriggerProps {
                    accessible_name: Some("Details"),
                    disabled: Some(false),
                    ..Default::default()
                },
            )
            .unwrap();
        let snapshot = frames::idle(&mut *scene, ctx, (300.0, 400.0)).unwrap();
        let node = snapshot.unique_node_by_automation_id("toggle").unwrap();
        assert!(!node.disabled && node.expandable);
        state.open.set(false);
        let snapshot = frames::idle(&mut *scene, ctx, (300.0, 400.0)).unwrap();
        let node = snapshot.unique_node_by_automation_id("toggle").unwrap();
        assert_eq!(node.expanded, Some(false));
        assert!(node.expandable);
        assert!(node.controls.is_empty());
    });
}
#[test]
fn rejected_body_factory_is_not_retried_every_frame_and_reconfiguration_recovers() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        scene
            .root
            .configure(
                ctx,
                &CollapsibleState::new(true),
                CollapsibleEvents::default(),
            )
            .unwrap();
        let calls = Rc::new(Cell::new(0));
        let count = calls.clone();
        scene
            .panel
            .configure::<Rect, _>(
                ctx,
                &scene.root.context(),
                CollapsibleContentProps::default(),
                move |_, _| {
                    count.set(count.get() + 1);
                    Err(anyhow::anyhow!("rejected content").into())
                },
            )
            .unwrap();
        let mut failed = false;
        for _ in 0..4 {
            if settled_semantic_snapshot(&mut *scene, ctx, (300.0, 400.0)).is_err() {
                failed = true;
                break;
            }
        }
        assert!(failed);
        frame(&mut scene, ctx);
        assert_eq!(calls.get(), 1);
        assert_eq!(
            scene.panel.context().status(),
            CollapsibleContentStatus::Failed
        );
        scene
            .panel
            .configure::<Rect, _>(
                ctx,
                &scene.root.context(),
                CollapsibleContentProps::default(),
                |body, _| {
                    body.height(px(20.0));
                    Ok(())
                },
            )
            .unwrap();
        frame(&mut scene, ctx);
        assert!(scene.panel.context().body_id().is_some());
    });
}
#[test]
fn foreign_reconfiguration_is_atomic_and_window_teardown_releases_factories() {
    let released = Rc::new(Cell::new(false));
    struct Released(Rc<Cell<bool>>);
    impl Drop for Released {
        fn drop(&mut self) {
            self.0.set(true);
        }
    }
    let retained = with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        scene
            .root
            .configure(
                ctx,
                &CollapsibleState::default(),
                CollapsibleEvents::default(),
            )
            .unwrap();
        let resource = Released(released.clone());
        scene
            .panel
            .configure::<Rect, _>(
                ctx,
                &scene.root.context(),
                CollapsibleContentProps::default(),
                move |_, _| {
                    let _ = &resource;
                    Ok(())
                },
            )
            .unwrap();
        with_build_context(|other| {
            assert!(
                scene
                    .panel
                    .configure::<Rect, _>(
                        other,
                        &scene.root.context(),
                        CollapsibleContentProps::default(),
                        |_, _| Ok(())
                    )
                    .is_err()
            )
        });
        assert!(!released.get());
        scene
    });
    assert!(released.get());
    assert_eq!(
        retained.panel.context().status(),
        CollapsibleContentStatus::Unmounted
    );
}

#[test]
fn retained_visibility_does_not_overwrite_a_callers_hidden_body() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        let state = CollapsibleState::new(true);
        scene
            .root
            .configure(ctx, &state, CollapsibleEvents::default())
            .unwrap();
        scene.panel.pad(px(8.0));
        scene
            .panel
            .configure::<Rect, _>(
                ctx,
                &scene.root.context(),
                CollapsibleContentProps {
                    hidden_until_found: true,
                    ..Default::default()
                },
                |body, _| {
                    body.height(px(20.0)).visible(false);
                    Ok(())
                },
            )
            .unwrap();
        frame(&mut scene, ctx);
        let id = scene.panel.context().body_id().unwrap();
        assert_eq!(scene.panel.get_base().get_size().1, 16.0);
        state.open.set(false);
        frame(&mut scene, ctx);
        scene.panel.context().reveal().unwrap();
        frame(&mut scene, ctx);
        assert_eq!(scene.panel.context().body_id(), Some(id));
        assert_eq!(scene.panel.get_base().get_size().1, 16.0);
    });
}
#[test]
fn body_type_replacement_remounts_only_content_and_preserves_the_panel_identity() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        scene
            .root
            .configure(
                ctx,
                &CollapsibleState::new(true),
                CollapsibleEvents::default(),
            )
            .unwrap();
        let panel_id = scene.panel.id();
        scene
            .panel
            .configure::<Text, _>(
                ctx,
                &scene.root.context(),
                CollapsibleContentProps::default(),
                |text, _| {
                    text.text("Original".to_owned());
                    Ok(())
                },
            )
            .unwrap();
        frame(&mut scene, ctx);
        let original = scene.panel.context().body_id().unwrap();
        scene
            .panel
            .configure::<Rect, _>(
                ctx,
                &scene.root.context(),
                CollapsibleContentProps::default(),
                |body, _| {
                    body.height(px(30.0));
                    Ok(())
                },
            )
            .unwrap();
        frame(&mut scene, ctx);
        assert_eq!(scene.panel.id(), panel_id);
        assert_ne!(scene.panel.context().body_id(), Some(original));
        assert!(!ctx.tree.has_node(original));
        assert_eq!(scene.panel.get_base().get_size().1, 30.0);
    });
}
#[test]
fn closing_from_the_content_factory_never_publishes_a_visible_closed_body() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        let state = CollapsibleState::new(true);
        scene
            .root
            .configure(ctx, &state, CollapsibleEvents::default())
            .unwrap();
        let called = Rc::new(Cell::new(false));
        let invoked = called.clone();
        let open = state.open.clone();
        scene
            .panel
            .configure::<Text, _>(
                ctx,
                &scene.root.context(),
                CollapsibleContentProps::default(),
                move |text, _| {
                    invoked.set(true);
                    text.text("Stale body".to_owned())
                        .automation_id("stale-body");
                    open.set(false);
                    Ok(())
                },
            )
            .unwrap();
        for _ in 0..4 {
            let snapshot = settled_semantic_snapshot(&mut *scene, ctx, (300.0, 400.0)).unwrap();
            if called.get() {
                assert!(
                    !snapshot
                        .nodes
                        .iter()
                        .any(|n| n.automation_id.as_deref() == Some("stale-body")),
                    "closed body flashed during factory commit"
                );
                break;
            }
        }
        assert!(called.get());
        frame(&mut scene, ctx);
        assert_eq!(scene.panel.context().body_id(), None);
    });
}

#[test]
fn native_collapsible_composition_matches_the_official_browser_without_geometry_offsets() {
    use gfx_ui_shadcn::{style::Style, theme::FONT_INTER};
    let source: serde_json::Value =
        serde_json::from_str(include_str!("../docs/screenshots/browser-collapsible.json")).unwrap();
    for style in [Style::Nova, Style::Vega] {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let mut root = gfx_ui::elements::DynChildren::build(ctx).unwrap();
            fixture::populate(&mut root, style, &fixture::Story::default()).unwrap();
            let snapshot = frames::idle(&mut *root, ctx, (920.0, 900.0)).unwrap();
            let name = if style == Style::Nova { "nova" } else { "vega" };
            let reference = source
                .as_array()
                .unwrap()
                .iter()
                .find(|s| s["style"] == name)
                .unwrap();
            let mut count = 0;
            for row in reference["rows"].as_array().unwrap() {
                if row["hiddenAncestor"] == true
                    || row["box"]["width"] == 0.0
                    || row["box"]["height"] == 0.0
                {
                    continue;
                }
                let id = row["id"].as_str().unwrap();
                let actual = snapshot.unique_node_by_automation_id(id).unwrap().bounds;
                for (key, value) in [
                    ("x", actual.x),
                    ("y", actual.y),
                    ("width", actual.width),
                    ("height", actual.height),
                ] {
                    assert!(
                        (f64::from(value) - row["box"][key].as_f64().unwrap()).abs() < 0.03,
                        "{name}/{id}/{key}"
                    );
                }
                count += 1;
            }
            assert_eq!(count, 44);
        });
    }
}
