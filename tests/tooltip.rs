//! Public native composition/state contracts. Actual OS input sequences have a separate example.
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    gfx_ui::{
        self,
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::component,
        motion::MotionPolicy,
        prelude::*,
        testing::with_build_context,
        var::{State, StateCell},
    },
    theme::{FONT_INTER, Theme},
    tooltip::*,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};
#[component(hierarchy:root {trigger tip})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    trigger: TooltipTrigger,
    #[child]
    tip: Tooltip,
}

#[component(hierarchy:root {clip {trigger} tooltip})]
struct ClippedTooltip {
    #[child]
    root: Rect,
    #[child]
    clip: Rect,
    #[child]
    trigger: TooltipTrigger,
    #[child]
    tooltip: Tooltip,
}

#[test]
fn ancestor_clipping_updates_the_reference_status_and_retains_the_popup() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut scene = ClippedTooltip::build(ctx).unwrap();
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        scene.root.width(pct(100.0)).height(pct(100.0));
        scene
            .clip
            .position(absolute())
            .inset_top(px(50.0))
            .width(px(360.0))
            .height(px(130.0));
        scene.clip.clip_children(true);
        let state = TooltipState::new(true);
        let viewport = StateCell::new((640.0, 480.0));
        let placement = Rc::new(RefCell::new(None));
        let published = placement.clone();
        let calls = Rc::new(Cell::new(0));
        let counted = calls.clone();
        let offsets = State::new(PositionOffsets::default().with_side(move |_| {
            counted.set(counted.get() + 1);
            4.0
        }));
        scene
            .tooltip
            .configure::<Text, _>(
                ctx,
                &theme,
                &state,
                TooltipProps {
                    offsets: Some(&offsets),
                    viewport: Some(&viewport),
                    ..Default::default()
                },
                TooltipEvents::default(),
                move |content, _, _| {
                    published.replace(Some(content.placement()));
                    content.inner.popup.automation_id("clipped-tooltip");
                    content.body_mut().text("Retained tooltip".to_owned());
                    Ok(())
                },
            )
            .unwrap();
        scene
            .trigger
            .configure(
                ctx,
                &theme,
                &scene.tooltip.context(),
                TooltipTriggerProps::new(TooltipButtonProps {
                    label: "Trigger",
                    ..Default::default()
                }),
                TooltipActionEvents::default(),
            )
            .unwrap();
        scene
            .trigger
            .position(absolute())
            .inset_top(px(30.0))
            .width(px(120.0))
            .height(px(32.0));
        scene.clip.inset_left(px(80.0));
        scene.trigger.inset_left(px(60.0));
        let snapshot = frames::idle(scene.as_mut(), ctx, (640.0, 480.0)).unwrap();
        let popup = snapshot
            .unique_node_by_automation_id("clipped-tooltip")
            .unwrap();
        let placement = placement.borrow().clone().unwrap();
        let placed = placement.get_val().unwrap();
        let initial_calls = calls.get();
        assert!(initial_calls > 0);
        assert!(!placed.anchor_hidden);

        // The positioned reference stays put while its ancestor moves past its right edge.
        for (edge, hidden) in [(210.0, false), (260.0, true), (280.0, true), (80.0, false)] {
            scene.clip.inset_left(px(edge));
            scene.trigger.inset_left(px(140.0 - edge));
            let snapshot = frames::idle(scene.as_mut(), ctx, (640.0, 480.0)).unwrap();
            let current_popup = snapshot
                .unique_node_by_automation_id("clipped-tooltip")
                .unwrap();
            assert_eq!(current_popup.id, popup.id);
            assert_eq!(current_popup.bounds, popup.bounds);
            assert_eq!(
                placement.get_val(),
                Some(Placement {
                    anchor_hidden: hidden,
                    ..placed
                })
            );
            assert_eq!(
                calls.get(),
                initial_calls,
                "the clip should not run offsets"
            );
        }
        viewport.set((50.0, 50.0));
        assert!(
            frames::idle(scene.as_mut(), ctx, (640.0, 480.0))
                .unwrap()
                .unique_node_by_automation_id("clipped-tooltip")
                .is_none()
        );
        viewport.set((640.0, 480.0));
        assert_eq!(
            frames::idle(scene.as_mut(), ctx, (640.0, 480.0))
                .unwrap()
                .unique_node_by_automation_id("clipped-tooltip")
                .unwrap()
                .id,
            popup.id
        );
    });
}

fn configure(
    scene: &mut Scene,
    ctx: &mut BuildContext,
    state: &TooltipState,
    events: TooltipEvents,
) -> gfx_ui::errors::Result<()> {
    let theme = Theme::default();
    theme.motion.set(MotionPolicy::Instant);
    scene.root.width(px(640.0)).height(px(480.0));
    scene.tip.configure::<Text, _>(
        ctx,
        &theme,
        state,
        TooltipProps::default(),
        events,
        |body, _, _| {
            body.inner.popup.automation_id("popup");
            body.body_mut()
                .text("Tooltip".to_owned())
                .automation_id("body");
            Ok(())
        },
    )?;
    scene.trigger.configure(
        ctx,
        &theme,
        &scene.tip.context(),
        TooltipTriggerProps::new(TooltipButtonProps {
            label: "Trigger",
            ..Default::default()
        }),
        TooltipActionEvents::default(),
    )?;
    scene
        .trigger
        .position(absolute())
        .inset_left(px(100.0))
        .inset_top(px(80.0))
        .automation_id("trigger");
    Ok(())
}
#[test]
fn disabled_tooltips_do_not_disable_the_native_trigger_or_mutate_controlled_open() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut scene = Scene::build(ctx).unwrap();
        let source = StateCell::new(true);
        let state = TooltipState::controlled(source.clone());
        state.disabled.set(true);
        let events = Rc::new(RefCell::new(Vec::new()));
        let out = events.clone();
        configure(
            scene.as_mut(),
            ctx,
            &state,
            TooltipEvents::new(move |open, e| {
                out.borrow_mut().push((open, e.reason));
                Ok(())
            }),
        )
        .unwrap();
        let snapshot = frames::idle(scene.as_mut(), ctx, (640.0, 480.0)).unwrap();
        let trigger = snapshot.unique_node_by_automation_id("trigger").unwrap();
        assert!(!trigger.disabled && trigger.focusable && trigger.invokable);
        assert_eq!(trigger.expanded, None);
        assert!(!trigger.expandable);
        assert!(trigger.controls.is_empty() && trigger.described_by.is_empty());
        assert!(source.get_val());
        assert!(!scene.tip.context().is_open());
        assert!(scene.tip.context().popup_id().is_none());
        assert_eq!(&*events.borrow(), &[(false, TooltipChangeReason::Disabled)]);
        state.disabled.set(false);
        frames::idle(scene.as_mut(), ctx, (640.0, 480.0)).unwrap();
        assert!(scene.tip.context().is_open());
        assert!(source.get_val());
        assert!(scene.tip.context().popup_id().is_some());
        assert_eq!(events.borrow().len(), 1);
    });
}
#[test]
fn untriggered_factories_are_lazy_and_live_anchor_updates_keep_the_authored_body() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut scene = Scene::build(ctx).unwrap();
        let state = TooltipState::default();
        let count = Rc::new(Cell::new(0));
        let seen = count.clone();
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        scene.root.width(px(640.0)).height(px(480.0));
        scene
            .tip
            .configure::<Text, _>(
                ctx,
                &theme,
                &state,
                TooltipProps::default(),
                TooltipEvents::default(),
                move |body, _, _| {
                    seen.set(seen.get() + 1);
                    body.body_mut()
                        .text("Retained".to_owned())
                        .automation_id("body");
                    Ok(())
                },
            )
            .unwrap();
        scene
            .trigger
            .configure(
                ctx,
                &theme,
                &scene.tip.context(),
                TooltipTriggerProps::new(TooltipButtonProps {
                    label: "Trigger",
                    ..Default::default()
                }),
                TooltipActionEvents::default(),
            )
            .unwrap();
        frames::idle(scene.as_mut(), ctx, (640.0, 480.0)).unwrap();
        assert_eq!(count.get(), 0);
        scene.tip.context().open(Some(scene.trigger.id())).unwrap();
        let snapshot = frames::idle(scene.as_mut(), ctx, (640.0, 480.0)).unwrap();
        assert_eq!(count.get(), 1);
        let body = snapshot.unique_node_by_automation_id("body").unwrap().id;
        scene
            .trigger
            .position(absolute())
            .inset_left(px(300.0))
            .inset_top(px(200.0));
        let moved = frames::idle(scene.as_mut(), ctx, (640.0, 480.0)).unwrap();
        assert_eq!(moved.unique_node_by_automation_id("body").unwrap().id, body);
        assert_eq!(count.get(), 1);
        assert!(!moved.nodes.iter().any(|n| n.focused));
    });
}
#[test]
fn foreign_and_retired_roots_cannot_replace_a_working_trigger_and_invalid_delays_are_rejected() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        configure(
            scene.as_mut(),
            ctx,
            &TooltipState::default(),
            TooltipEvents::default(),
        )
        .unwrap();
        let context = scene.tip.context();
        let props = || {
            TooltipTriggerProps::new(TooltipButtonProps {
                label: "Trigger",
                ..Default::default()
            })
        };
        let mut invalid = props();
        invalid.options.delay = Some(Duration::MAX);
        assert!(
            scene
                .trigger
                .configure(
                    ctx,
                    &Theme::default(),
                    &context,
                    invalid,
                    TooltipActionEvents::default()
                )
                .is_err()
        );
        with_build_context(|other| {
            let mut collision = Scene::build(other).unwrap();
            assert!(
                collision
                    .trigger
                    .configure(
                        other,
                        &Theme::default(),
                        &context,
                        props(),
                        TooltipActionEvents::default()
                    )
                    .is_err()
            );
        });
        assert!(context.open(Some(scene.trigger.id())).unwrap());
        assert!(context.is_open());
        ctx.remove(scene.tip.id()).unwrap();
        assert!(context.open(None).is_err());
        assert!(context.close().is_err());
        assert!(context.state().is_err());
        assert!(
            scene
                .trigger
                .configure(
                    ctx,
                    &Theme::default(),
                    &context,
                    props(),
                    TooltipActionEvents::default()
                )
                .is_err()
        );
    });
}
#[component(hierarchy:root {a b})]
struct GroupScene {
    #[child]
    root: Rect,
    #[child]
    a: Scene,
    #[child]
    b: Scene,
}
#[test]
fn provider_alias_groups_actual_native_roots_and_new_owners_close_peers_without_focus_stealing() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut provider = TooltipProvider::<GroupScene>::build(ctx).unwrap();
        let a = TooltipState::new(true);
        let b = TooltipState::new(true);
        let events = Rc::new(RefCell::new(Vec::new()));
        let out = events.clone();
        configure(
            provider.root.a.as_mut(),
            ctx,
            &a,
            TooltipEvents::new(move |open, e| {
                out.borrow_mut().push((open, e.reason));
                Ok(())
            }),
        )
        .unwrap();
        configure(provider.root.b.as_mut(), ctx, &b, TooltipEvents::default()).unwrap();
        let snapshot = frames::idle(provider.as_mut(), ctx, (640.0, 480.0)).unwrap();
        assert!(!a.open.get_val());
        assert!(b.open.get_val());
        assert_eq!(&*events.borrow(), &[(false, TooltipChangeReason::None)]);
        assert!(!snapshot.nodes.iter().any(|n| n.focused));
        assert_eq!(provider.id(), provider.root.id());
    });
}

#[test]
fn nonhoverable_tooltip_portals_keep_their_text_and_focus_semantics_without_intercepting_pointers()
{
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut scene = Scene::build(ctx).unwrap();
        let state = TooltipState::new(true);
        let no_hover = StateCell::new(false);
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        configure(scene.as_mut(), ctx, &state, TooltipEvents::default()).unwrap();
        scene
            .tip
            .configure::<Text, _>(
                ctx,
                &theme,
                &state,
                TooltipProps {
                    disable_hoverable_popup_source: Some(&no_hover),
                    ..Default::default()
                },
                TooltipEvents::default(),
                |content, _, _| {
                    content.inner.popup.automation_id("popup");
                    content
                        .body_mut()
                        .text("Readable".to_owned())
                        .automation_id("text");
                    Ok(())
                },
            )
            .unwrap();
        let snapshot = frames::idle(scene.as_mut(), ctx, (640.0, 480.0)).unwrap();
        let popup = snapshot.unique_node_by_automation_id("popup").unwrap();
        let b = popup.bounds;
        let point = (b.x + b.width / 2.0, b.y + b.height / 2.0);
        let mut hits = gfx_ui::hit_test::result::BoxHitTestResult::default();
        assert!(scene.hit_test_portals(&mut hits, point).unwrap());
        no_hover.set(true);
        let snapshot = frames::idle(scene.as_mut(), ctx, (640.0, 480.0)).unwrap();
        assert!(snapshot.unique_node_by_automation_id("text").is_some());
        assert!(
            snapshot
                .unique_node_by_automation_id("popup")
                .unwrap()
                .focusable
        );
        let mut hits = gfx_ui::hit_test::result::BoxHitTestResult::default();
        assert!(
            !scene.hit_test_portals(&mut hits, point).unwrap(),
            "source pointer-events:none must reach the real portal hit path"
        );
        no_hover.set(false);
        let mut hits = gfx_ui::hit_test::result::BoxHitTestResult::default();
        assert!(scene.hit_test_portals(&mut hits, point).unwrap());
    });
}

#[test]
fn a_controlled_open_transition_resolves_the_single_registered_native_trigger() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut scene = Scene::build(ctx).unwrap();
        let open = StateCell::new(false);
        let state = TooltipState::controlled(open.clone());
        configure(scene.as_mut(), ctx, &state, TooltipEvents::default()).unwrap();
        frames::idle(scene.as_mut(), ctx, (640.0, 480.0)).unwrap();
        assert_eq!(state.trigger.get_val(), None);
        open.set(true);
        let snapshot = frames::idle(scene.as_mut(), ctx, (640.0, 480.0)).unwrap();
        assert_eq!(
            state.trigger.get_val(),
            Some(scene.trigger.id()),
            "source implicit ownership follows a new open value, not only trigger registration"
        );
        assert!(snapshot.unique_node_by_automation_id("body").is_some());
        assert!(!snapshot.nodes.iter().any(|node| node.focused));
    });
}

#[test]
fn implicit_trigger_selection_forwards_its_payload_on_a_later_controlled_open() {
    with_build_context(|ctx| {
        let mut tip = Tooltip::<String>::build(ctx).unwrap();
        let mut trigger = TooltipTrigger::<TooltipButton, String>::build(ctx).unwrap();
        let open = StateCell::new(false);
        let state = TooltipState::controlled(open.clone());
        tip.configure::<Text, _>(
            ctx,
            &Theme::default(),
            &state,
            TooltipProps::default(),
            TooltipEvents::default(),
            |_, _, _| Ok(()),
        )
        .unwrap();
        let mut props = TooltipTriggerProps::new(TooltipButtonProps {
            label: "Trigger",
            ..Default::default()
        });
        props.payload = Some("payload".to_owned());
        trigger
            .configure(
                ctx,
                &Theme::default(),
                &tip.context(),
                props,
                TooltipActionEvents::default(),
            )
            .unwrap();
        assert!(state.payload.get_ref().is_none());
        open.set(true);
        assert_eq!(&*state.payload.get_ref(), &Some("payload".to_owned()));
    });
}

#[test]
fn a_closed_default_trigger_is_preserved_until_its_first_open() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        let state = TooltipState::default();
        state.trigger.set(Some(scene.trigger.id()));
        configure(scene.as_mut(), ctx, &state, TooltipEvents::default()).unwrap();
        frames::idle(scene.as_mut(), ctx, (640.0, 480.0)).unwrap();
        assert_eq!(
            state.trigger.get_val(),
            Some(scene.trigger.id()),
            "a closed preset is not a completed popup unmount"
        );
    });
}
#[test]
fn retained_tooltip_roots_rebind_position_and_optional_viewport_without_recreating_the_body() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut scene = Scene::build(ctx).unwrap();
        let state = TooltipState::new(true);
        configure(scene.as_mut(), ctx, &state, TooltipEvents::default()).unwrap();
        let before = frames::idle(scene.as_mut(), ctx, (640.0, 480.0)).unwrap();
        let old = before.unique_node_by_automation_id("popup").unwrap();
        let bounds = old.bounds;
        let popup = old.id;
        let body = before.unique_node_by_automation_id("body").unwrap().id;
        let count = Rc::new(Cell::new(0));
        let calls = count.clone();
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        scene
            .tip
            .configure::<Text, _>(
                ctx,
                &theme,
                &state,
                TooltipProps {
                    position: Position {
                        side: Side::Right,
                        ..Default::default()
                    },
                    ..Default::default()
                },
                TooltipEvents::default(),
                move |_, _, _| {
                    calls.set(calls.get() + 1);
                    Ok(())
                },
            )
            .unwrap();
        let after = frames::idle(scene.as_mut(), ctx, (640.0, 480.0)).unwrap();
        let moved = after.unique_node_by_automation_id("popup").unwrap();
        assert_eq!(moved.id, popup);
        assert_ne!(
            (moved.bounds.x, moved.bounds.y),
            (bounds.x, bounds.y),
            "retained content must observe new root configuration"
        );
        assert_eq!(after.unique_node_by_automation_id("body").unwrap().id, body);
        assert_eq!(count.get(), 0);
        let small = StateCell::new((50.0, 50.0));
        scene
            .tip
            .configure::<Text, _>(
                ctx,
                &theme,
                &state,
                TooltipProps {
                    viewport: Some(&small),
                    ..Default::default()
                },
                TooltipEvents::default(),
                |_, _, _| Ok(()),
            )
            .unwrap();
        assert!(
            frames::idle(scene.as_mut(), ctx, (640.0, 480.0))
                .unwrap()
                .unique_node_by_automation_id("body")
                .is_none()
        );
        scene
            .tip
            .configure::<Text, _>(
                ctx,
                &theme,
                &state,
                TooltipProps::default(),
                TooltipEvents::default(),
                |_, _, _| Ok(()),
            )
            .unwrap();
        assert_eq!(
            frames::idle(scene.as_mut(), ctx, (640.0, 480.0))
                .unwrap()
                .unique_node_by_automation_id("body")
                .unwrap()
                .id,
            body
        );
    });
}

#[test]
fn an_open_tooltip_closes_when_its_active_trigger_moves_to_another_root() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        let state = TooltipState::new(true);
        let changes = Rc::new(RefCell::new(Vec::new()));
        let out = changes.clone();
        configure(
            scene.as_mut(),
            ctx,
            &state,
            TooltipEvents::new(move |open, e| {
                out.borrow_mut().push((open, e.reason));
                Ok(())
            }),
        )
        .unwrap();
        frames::idle(scene.as_mut(), ctx, (640.0, 480.0)).unwrap();
        let mut other = Tooltip::build(ctx).unwrap();
        other
            .configure::<Text, _>(
                ctx,
                &Theme::default(),
                &TooltipState::default(),
                TooltipProps::default(),
                TooltipEvents::default(),
                |_, _, _| Ok(()),
            )
            .unwrap();
        scene
            .trigger
            .configure(
                ctx,
                &Theme::default(),
                &other.context(),
                TooltipTriggerProps::new(TooltipButtonProps {
                    label: "Moved",
                    ..Default::default()
                }),
                TooltipActionEvents::default(),
            )
            .unwrap();
        assert!(
            state.open.get_val(),
            "allow same-input replacement before closing"
        );
        frames::idle(scene.as_mut(), ctx, (640.0, 480.0)).unwrap();
        assert!(
            !state.open.get_val(),
            "an unregistered active reference cannot leave an orphaned Tooltip open"
        );
        assert_eq!(&*changes.borrow(), &[(false, TooltipChangeReason::None)]);
    });
}
#[test]
fn replacing_a_trigger_registration_within_one_input_does_not_close_the_same_open_tooltip() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        let state = TooltipState::new(true);
        let count = Rc::new(Cell::new(0));
        let out = count.clone();
        configure(
            scene.as_mut(),
            ctx,
            &state,
            TooltipEvents::new(move |_, _| {
                out.set(out.get() + 1);
                Ok(())
            }),
        )
        .unwrap();
        let before = frames::idle(scene.as_mut(), ctx, (640.0, 480.0)).unwrap();
        let body = before.unique_node_by_automation_id("body").unwrap().id;
        scene
            .trigger
            .configure(
                ctx,
                &Theme::default(),
                &scene.tip.context(),
                TooltipTriggerProps::new(TooltipButtonProps {
                    label: "Replacement",
                    ..Default::default()
                }),
                TooltipActionEvents::default(),
            )
            .unwrap();
        let after = frames::idle(scene.as_mut(), ctx, (640.0, 480.0)).unwrap();
        assert!(state.open.get_val());
        assert_eq!(count.get(), 0);
        assert_eq!(after.unique_node_by_automation_id("body").unwrap().id, body);
    });
}

#[test]
fn missing_reference_closure_preserves_vetoed_ownership_and_controlled_open_values() {
    for veto in [false, true] {
        with_build_context(|ctx| {
            let mut scene = Scene::build(ctx).unwrap();
            let state = if veto {
                TooltipState::new(true)
            } else {
                TooltipState::controlled(StateCell::new(true))
            };
            let count = Rc::new(Cell::new(0));
            let out = count.clone();
            configure(
                scene.as_mut(),
                ctx,
                &state,
                TooltipEvents::new(move |open, e| {
                    assert!(!open);
                    assert_eq!(e.reason, TooltipChangeReason::None);
                    out.set(out.get() + 1);
                    if veto {
                        e.cancel();
                    }
                    Ok(())
                }),
            )
            .unwrap();
            frames::idle(scene.as_mut(), ctx, (640.0, 480.0)).unwrap();
            let id = scene.trigger.id();
            let mut other = Tooltip::build(ctx).unwrap();
            other
                .configure::<Text, _>(
                    ctx,
                    &Theme::default(),
                    &TooltipState::default(),
                    TooltipProps::default(),
                    TooltipEvents::default(),
                    |_, _, _| Ok(()),
                )
                .unwrap();
            scene
                .trigger
                .configure(
                    ctx,
                    &Theme::default(),
                    &other.context(),
                    TooltipTriggerProps::new(TooltipButtonProps {
                        label: "Moved",
                        ..Default::default()
                    }),
                    TooltipActionEvents::default(),
                )
                .unwrap();
            frames::idle(scene.as_mut(), ctx, (640.0, 480.0)).unwrap();
            assert!(state.open.get_val());
            assert_eq!(state.trigger.get_val(), if veto { Some(id) } else { None });
            frames::idle(scene.as_mut(), ctx, (640.0, 480.0)).unwrap();
            assert_eq!(
                count.get(),
                1,
                "unchanged topology must not repeat a rejected close every frame"
            );
        });
    }
}

#[test]
fn cursor_both_excludes_actual_portal_hits_and_live_axis_changes_retain_content() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut scene = Scene::build(ctx).unwrap();
        let state = TooltipState::new(true);
        let axis = StateCell::new(TooltipCursorAxis::None);
        let mounts = Rc::new(Cell::new(0));
        let seen = mounts.clone();
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        configure(scene.as_mut(), ctx, &state, TooltipEvents::default()).unwrap();
        scene
            .tip
            .configure::<Text, _>(
                ctx,
                &theme,
                &state,
                TooltipProps {
                    track_cursor_axis_source: Some(&axis),
                    ..Default::default()
                },
                TooltipEvents::default(),
                move |content, _, _| {
                    seen.set(seen.get() + 1);
                    content.inner.popup.automation_id("popup");
                    content
                        .body_mut()
                        .text("Retained".to_owned())
                        .automation_id("retained");
                    Ok(())
                },
            )
            .unwrap();
        let snapshot = frames::idle(scene.as_mut(), ctx, (640., 480.)).unwrap();
        let popup = snapshot.unique_node_by_automation_id("popup").unwrap();
        let id = popup.id;
        let child = snapshot
            .unique_node_by_automation_id("retained")
            .unwrap()
            .id;
        let b = popup.bounds;
        let point = (b.x + b.width / 2., b.y + b.height / 2.);
        let mut hits = gfx_ui::hit_test::result::BoxHitTestResult::default();
        assert!(scene.hit_test_portals(&mut hits, point).unwrap());
        axis.set(TooltipCursorAxis::Both);
        let snapshot = frames::idle(scene.as_mut(), ctx, (640., 480.)).unwrap();
        assert_eq!(
            snapshot.unique_node_by_automation_id("popup").unwrap().id,
            id
        );
        assert_eq!(
            snapshot
                .unique_node_by_automation_id("retained")
                .unwrap()
                .id,
            child
        );
        assert!(
            snapshot
                .unique_node_by_automation_id("popup")
                .unwrap()
                .focusable
        );
        let mut hits = gfx_ui::hit_test::result::BoxHitTestResult::default();
        assert!(
            !scene.hit_test_portals(&mut hits, point).unwrap(),
            "tracking both axes must exclude the actual portal hit path"
        );
        axis.set(TooltipCursorAxis::X);
        let mut hits = gfx_ui::hit_test::result::BoxHitTestResult::default();
        assert!(scene.hit_test_portals(&mut hits, point).unwrap());
        assert_eq!(mounts.get(), 1);
    });
}
