//! Native HoverCard semantics and ownership, independent of the actual-window input scenarios.
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    gfx_ui::{
        self,
        build::{BuildContext, Widget},
        elements::{Rect, Text, TextSelection},
        layout::StyleExt,
        lib::cosmic_text::Cursor,
        macros::component,
        motion::MotionPolicy,
        prelude::*,
        semantics::SemanticRole,
        testing::with_build_context,
        var::{State, StateCell},
    },
    hover_card::*,
    theme::{FONT_INTER, Theme},
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};
#[component(hierarchy:root {trigger card})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    trigger: HoverCardTrigger,
    #[child]
    card: HoverCard,
}
fn configure(
    scene: &mut Scene,
    ctx: &mut BuildContext,
    state: &HoverCardState,
    calls: Rc<Cell<usize>>,
) -> gfx_ui::errors::Result<()> {
    let theme = Theme::default();
    theme.motion.set(MotionPolicy::Instant);
    scene.root.width(px(960.0)).height(px(720.0));
    scene.card.configure::<Text, _>(
        ctx,
        &theme,
        state,
        HoverCardProps::default(),
        HoverCardEvents::default(),
        move |content, _, _| {
            calls.set(calls.get() + 1);
            content.inner.popup.automation_id("popup");
            content
                .body_mut()
                .text("Preview".to_owned())
                .automation_id("body");
            Ok(())
        },
    )?;
    scene.trigger.configure(
        ctx,
        &theme,
        &scene.card.context(),
        HoverCardTriggerProps::new(HoverCardLinkProps {
            label: "Preview",
            href: Some("#preview"),
            ..Default::default()
        }),
        HoverCardActionEvents::default(),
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
fn source_defaults_keep_hover_entry_focus_and_close_delays_and_the_distinct_alignment_offset() {
    let props = HoverCardProps::default();
    assert_eq!(props.position.side, Side::Bottom);
    assert_eq!(props.position.side_offset, 4.0);
    assert_eq!(props.position.align_offset, 4.0);
    let options = HoverCardTriggerOptions::default();
    assert_eq!(options.delay, Duration::from_millis(600));
    assert_eq!(options.close_delay, Duration::from_millis(300));
    assert!(
        HoverCardTriggerOptions {
            delay: Duration::MAX,
            ..options
        }
        .validate()
        .is_err()
    );
}
#[test]
fn native_hover_card_is_a_generic_focus_target_and_its_trigger_retains_link_semantics() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut scene = Scene::build(ctx).unwrap();
        let state = HoverCardState::new(true);
        let calls = Rc::new(Cell::new(0));
        configure(scene.as_mut(), ctx, &state, calls.clone()).unwrap();
        let snapshot = frames::idle(scene.as_mut(), ctx, (960.0, 720.0)).unwrap();
        let popup = snapshot.unique_node_by_automation_id("popup").unwrap();
        assert_eq!(popup.role, SemanticRole::Generic);
        // The dry build fixture does not dispatch native mounted events: its opening paint
        // remains at 95%. Verify layout here; actual-window cases verify settled world bounds.
        assert_eq!(
            ctx.tree
                .layout(scene.card.context().popup_id().unwrap())
                .unwrap()
                .size
                .width,
            256.0
        );
        assert!(popup.focusable);
        let trigger = snapshot.unique_node_by_automation_id("trigger").unwrap();
        assert_eq!(trigger.role, SemanticRole::Link);
        assert!(trigger.focusable);
        assert_eq!(trigger.expanded, None);
        assert!(!snapshot.nodes.iter().any(|n| n.focused));
        assert_eq!(calls.get(), 1);
    });
}
#[test]
fn a_retained_open_card_updates_root_geometry_without_recreating_the_authored_body() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut scene = Scene::build(ctx).unwrap();
        let state = HoverCardState::new(true);
        let calls = Rc::new(Cell::new(0));
        configure(scene.as_mut(), ctx, &state, calls.clone()).unwrap();
        let before = frames::idle(scene.as_mut(), ctx, (960.0, 720.0)).unwrap();
        let body = before.unique_node_by_automation_id("body").unwrap().id;
        let popup = before.unique_node_by_automation_id("popup").unwrap().bounds;
        let offsets = gfx_ui_shadcn::gfx_ui::var::State::new(PositionOffsets::default());
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        scene
            .card
            .configure::<Text, _>(
                ctx,
                &theme,
                &state,
                HoverCardProps {
                    offsets: Some(&offsets),
                    position: Position {
                        side: Side::Right,
                        ..Default::default()
                    },
                    ..Default::default()
                },
                HoverCardEvents::default(),
                |_, _, _| panic!("retained geometry cannot call a new body factory"),
            )
            .unwrap();
        let after = frames::idle(scene.as_mut(), ctx, (960.0, 720.0)).unwrap();
        let moved = after.unique_node_by_automation_id("popup").unwrap().bounds;
        assert_ne!((popup.x, popup.y), (moved.x, moved.y));
        assert_eq!(after.unique_node_by_automation_id("body").unwrap().id, body);
        assert_eq!(calls.get(), 1);

        offsets.set(PositionOffsets::default().with_side(|_| 16.0));
        let updated = frames::idle(scene.as_mut(), ctx, (960.0, 720.0)).unwrap();
        let updated_popup = updated.unique_node_by_automation_id("popup").unwrap();
        let scale = moved.width
            / ctx
                .tree
                .layout(scene.card.context().popup_id().unwrap())
                .unwrap()
                .size
                .width;
        assert!((updated_popup.bounds.x - moved.x - 12.0 * scale).abs() < 0.02);
        assert_eq!(
            updated.unique_node_by_automation_id("body").unwrap().id,
            body
        );
        assert_eq!(calls.get(), 1);
    });
}
#[test]
fn only_a_real_open_cycle_mounts_and_remounts_the_lazy_content_factory() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        let state = HoverCardState::default();
        let calls = Rc::new(Cell::new(0));
        configure(scene.as_mut(), ctx, &state, calls.clone()).unwrap();
        frames::idle(scene.as_mut(), ctx, (960.0, 720.0)).unwrap();
        assert_eq!(calls.get(), 0);
        state.open.set(true);
        frames::idle(scene.as_mut(), ctx, (960.0, 720.0)).unwrap();
        assert_eq!(calls.get(), 1);
        state.open.set(false);
        frames::idle(scene.as_mut(), ctx, (960.0, 720.0)).unwrap();
        assert_eq!(calls.get(), 1);
        state.open.set(true);
        frames::idle(scene.as_mut(), ctx, (960.0, 720.0)).unwrap();
        assert_eq!(calls.get(), 2);
    });
}
#[test]
fn a_wrapped_native_link_uses_the_line_at_the_actual_placement_side() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut scene = Scene::build(ctx).unwrap();
        let state = HoverCardState::new(true);
        let calls = Rc::new(Cell::new(0));
        configure(scene.as_mut(), ctx, &state, calls.clone()).unwrap();
        let label = "Review the documentation for updates and fixes.";
        scene.trigger.width(px(145.0));
        scene
            .trigger
            .inner
            .label
            .width(px(145.0))
            .font_size(14.0)
            .text(label.to_owned());
        let seen = Rc::new(Cell::new(None));
        let measured = seen.clone();
        let offsets = State::new(PositionOffsets::default().with_side(move |placement| {
            measured.set(Some((placement.side, placement.anchor)));
            4.0
        }));
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        scene
            .card
            .configure::<Text, _>(
                ctx,
                &theme,
                &state,
                HoverCardProps {
                    offsets: Some(&offsets),
                    ..Default::default()
                },
                HoverCardEvents::default(),
                move |content, _, _| {
                    calls.set(calls.get() + 1);
                    content.inner.popup.automation_id("popup");
                    content.body_mut().text("Preview".to_owned());
                    Ok(())
                },
            )
            .unwrap();
        for (top, side) in [(80.0, Side::Bottom), (665.0, Side::Top)] {
            scene.trigger.inset_top(px(top));
            let snapshot = frames::idle(scene.as_mut(), ctx, (960.0, 720.0)).unwrap();
            assert!(snapshot.unique_node_by_automation_id("popup").is_some());
            let lines = scene
                .trigger
                .inner
                .label
                .inline_range_geometry(
                    TextSelection::new(Some(Cursor::new(0, 0)), Some(Cursor::new(0, label.len()))),
                    ctx.font_system,
                )
                .unwrap()
                .into_window_rects();
            assert!(lines.len() > 1, "fixture needs a wrapped link: {lines:?}");
            assert_ne!(lines.first().unwrap().2, lines.last().unwrap().2);
            let (placement_side, size) = seen.get().unwrap();
            assert_eq!(placement_side, side);
            let (first, last) = (lines.first().unwrap(), lines.last().unwrap());
            let expected = if side == Side::Top { first } else { last };
            assert!(
                (size.width - f64::from(expected.2)).abs() < 0.01,
                "{size:?}"
            );
            assert!((size.height - f64::from(last.1 + last.3 - first.1)).abs() < 0.01);
        }
    });
}

#[component(hierarchy:root {clip {trigger} card})]
struct ClippedScene {
    #[child]
    root: Rect,
    #[child]
    clip: Rect,
    #[child]
    trigger: HoverCardTrigger,
    #[child]
    card: HoverCard,
}

#[test]
fn a_portaled_hover_card_reports_only_its_placement_reference_clipped() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut scene = ClippedScene::build(ctx).unwrap();
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        scene.root.width(pct(100.0)).height(pct(100.0));
        scene
            .clip
            .position(absolute())
            .inset_top(px(140.0))
            .width(px(340.0))
            .height(px(210.0));
        scene.clip.clip_children(true);
        let state = HoverCardState::new(true);
        let position = StateCell::new(HoverCardProps::default().position);
        let placement = Rc::new(RefCell::new(None));
        let published = placement.clone();
        let calls = Rc::new(Cell::new(0));
        let counted = calls.clone();
        let offsets = State::new(PositionOffsets::default().with_side(move |_| {
            counted.set(counted.get() + 1);
            4.0
        }));
        scene
            .card
            .configure::<Text, _>(
                ctx,
                &theme,
                &state,
                HoverCardProps {
                    position_source: Some(&position),
                    offsets: Some(&offsets),
                    ..Default::default()
                },
                HoverCardEvents::default(),
                move |content, _, _| {
                    published.replace(Some(content.placement()));
                    content.inner.popup.automation_id("clipped-preview");
                    content.body_mut().text("Preview".to_owned());
                    Ok(())
                },
            )
            .unwrap();
        scene
            .trigger
            .configure(
                ctx,
                &theme,
                &scene.card.context(),
                HoverCardTriggerProps::new(HoverCardLinkProps {
                    label: "the strategy library for historical backtest configurations",
                    href: Some("#details"),
                    ..Default::default()
                }),
                HoverCardActionEvents::default(),
            )
            .unwrap();
        scene
            .trigger
            .position(absolute())
            .inset_top(px(20.0))
            .width(px(188.0));
        scene
            .trigger
            .inner
            .label
            .width(px(188.0))
            .font_size(14.0)
            .line_height(20.0);
        scene.clip.inset_left(px(260.0));
        scene.trigger.inset_left(px(20.0));
        let snapshot = frames::idle(scene.as_mut(), ctx, (960.0, 720.0)).unwrap();
        let popup = snapshot
            .unique_node_by_automation_id("clipped-preview")
            .unwrap();
        let placement = placement.borrow().clone().unwrap();
        let placed = placement.get_val().unwrap();
        let initial_calls = calls.get();
        assert!(initial_calls > 0);
        assert!(!placed.anchor_hidden);

        // Move only the clip in window space. At x=400 the first line remains visible
        // but the shorter last line, used by the Bottom placement, is outside the clip.
        for (edge, hidden) in [(350.0, false), (400.0, true), (440.0, true), (260.0, false)] {
            scene.clip.inset_left(px(edge));
            scene.trigger.inset_left(px(280.0 - edge));
            let snapshot = frames::idle(scene.as_mut(), ctx, (960.0, 720.0)).unwrap();
            let same_popup = snapshot
                .unique_node_by_automation_id("clipped-preview")
                .unwrap();
            assert_eq!(same_popup.id, popup.id);
            assert_eq!(same_popup.bounds, popup.bounds);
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
                "clip-only changes must not run offsets"
            );
        }
        scene.clip.inset_left(px(400.0));
        scene.trigger.inset_left(px(-120.0));
        position.set(Position {
            side: Side::Top,
            ..position.get_val()
        });
        frames::idle(scene.as_mut(), ctx, (960.0, 720.0)).unwrap();
        let top = placement.get_val().unwrap();
        assert_eq!(top.side, Side::Top);
        assert!(!top.anchor_hidden);
    });
}
#[test]
fn context_state_reads_do_not_republish_surface_policy() {
    with_build_context(|ctx| {
        let mut card = HoverCard::<()>::build(ctx).unwrap();
        card.configure::<Text, _>(
            ctx,
            &Theme::default(),
            &HoverCardState::default(),
            HoverCardProps::default(),
            HoverCardEvents::default(),
            |_, _, _| Ok(()),
        )
        .unwrap();
        let modal = card.root.context().state().unwrap().modal;
        let revision = modal.revision();
        card.context().state().unwrap();
        card.context().state().unwrap();
        assert_eq!(
            modal.revision(),
            revision,
            "reading a context is not a policy mutation"
        );
    });
}
#[test]
fn foreign_retired_and_invalid_trigger_configurations_leave_the_previous_registration_intact() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        let state = HoverCardState::new(true);
        configure(scene.as_mut(), ctx, &state, Rc::new(Cell::new(0))).unwrap();
        let context = scene.card.context();
        let owner = state.trigger.get_val();
        let mut props = HoverCardTriggerProps::new(HoverCardLinkProps {
            label: "Invalid",
            href: Some("#invalid"),
            ..Default::default()
        });
        props.options.delay = Duration::MAX;
        assert!(
            scene
                .trigger
                .configure(
                    ctx,
                    &Theme::default(),
                    &context,
                    props,
                    HoverCardActionEvents::default()
                )
                .is_err()
        );
        with_build_context(|foreign| {
            assert!(
                scene
                    .trigger
                    .configure(
                        foreign,
                        &Theme::default(),
                        &context,
                        HoverCardTriggerProps::new(HoverCardLinkProps {
                            label: "Foreign",
                            ..Default::default()
                        }),
                        HoverCardActionEvents::default()
                    )
                    .is_err()
            );
        });
        assert_eq!(state.trigger.get_val(), owner);
        ctx.remove(scene.card.id()).unwrap();
        assert!(context.state().is_err());
        assert!(context.open(None).is_err());
    });
}
#[test]
fn default_controlled_open_retains_application_ownership_and_payload_sources() {
    with_build_context(|ctx| {
        let open = StateCell::new(false);
        let state = HoverCardState::<String>::controlled(open.clone());
        let mut card = HoverCard::<String>::build(ctx).unwrap();
        card.configure::<Text, _>(
            ctx,
            &Theme::default(),
            &state,
            HoverCardProps::default(),
            HoverCardEvents::default(),
            |_, _, _| Ok(()),
        )
        .unwrap();
        assert!(
            card.context()
                .open_with_payload("payload".to_owned())
                .unwrap()
        );
        assert!(!open.get_val());
        assert_eq!(&*state.payload.get_ref(), &Some("payload".to_owned()));
    });
}

#[test]
fn a_placeholder_anchor_does_not_become_keyboard_focusable_when_wrappers_observe_focus() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        configure(
            scene.as_mut(),
            ctx,
            &HoverCardState::default(),
            Rc::new(Cell::new(0)),
        )
        .unwrap();
        scene
            .trigger
            .configure(
                ctx,
                &Theme::default(),
                &scene.card.context(),
                HoverCardTriggerProps::new(HoverCardLinkProps {
                    label: "Placeholder",
                    ..Default::default()
                }),
                HoverCardActionEvents::default(),
            )
            .unwrap();
        let snapshot = frames::idle(scene.as_mut(), ctx, (960.0, 720.0)).unwrap();
        assert!(
            !snapshot
                .unique_node_by_automation_id("trigger")
                .unwrap()
                .focusable,
            "subscribing to focus must not promote a non-focusable render anchor"
        );
    });
}
