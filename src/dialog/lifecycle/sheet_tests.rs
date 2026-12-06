use super::*;
use gfx_ui::{build::Widget, elements::Rect, testing::with_build_context};

#[test]
fn sheet_reverses_from_the_chromium_samples_and_shortens_each_track() {
    use super::super::Presentation;

    for side in [
        Presentation::Top,
        Presentation::Right,
        Presentation::Bottom,
        Presentation::Left,
    ] {
        with_build_context(|ctx| {
            let owner = Rect::build(ctx).unwrap();
            let model = Model::<()>::default();
            model
                .0
                .theme
                .motion
                .set(MotionPolicy::Animated(Duration::from_millis(200)));
            model.init_timeline(ctx, owner.id());
            model.0.presentation.set(side);
            model.rebind_sheet_motion(ctx, owner.id(), false);
            let ids = ctx.motion_manager.get_component_animations(&owner.id());
            assert_eq!(ids.len(), 3);

            let seek = |ctx: &mut BuildContext, time: Duration| {
                for id in ids.iter().copied() {
                    ctx.motion_manager.pause_animation(id);
                    ctx.motion_manager.get_mut(id).unwrap().seek(time);
                }
                ctx.motion_manager.update_animations().unwrap();
            };
            let check_duration = |ctx: &BuildContext, expected_ms: [f64; 3]| {
                for (id, expected_ms) in ids.iter().copied().zip(expected_ms) {
                    let actual_ms =
                        ctx.motion_manager.get(id).unwrap().duration.as_secs_f64() * 1000.0;
                    assert!(
                        (actual_ms - expected_ms).abs() < 0.001,
                        "{side:?}: {actual_ms} vs {expected_ms}"
                    );
                }
            };
            let live = &model.0.lifecycle;
            let sample = || (live.progress.get_val(), live.overlay_progress.get_val());

            model.transition(true);
            ctx.motion_manager.update_animations().unwrap();
            check_duration(ctx, [200.0, 150.0, 200.0]);
            seek(ctx, Duration::from_millis(50));
            let entry = sample();
            assert!((entry.0 - 0.236_587).abs() < 0.000_002);
            assert!((entry.1 - 0.457_252).abs() < 0.000_002);

            model.transition(false);
            assert_eq!(
                sample(),
                entry,
                "{side:?}: exit starts at the displayed entry frame"
            );
            ctx.motion_manager.update_animations().unwrap();
            check_duration(
                ctx,
                [
                    47.317_445_713_741_34,
                    68.587_760_973_049_6,
                    47.317_445_713_741_34,
                ],
            );
            seek(ctx, Duration::from_millis(19));
            let exit = sample();
            assert!(
                (exit.0 - 0.090_677_8).abs() < 0.000_002,
                "{side:?}: {exit:?}"
            );
            assert!((exit.1 - 0.317_735).abs() < 0.000_002, "{side:?}: {exit:?}");

            model.transition(true);
            assert_eq!(
                sample(),
                exit,
                "{side:?}: reopening starts at the displayed exit frame"
            );
            ctx.motion_manager.update_animations().unwrap();
            check_duration(
                ctx,
                [
                    181.864_440_344_656_46,
                    102.339_792_203_600_5,
                    181.864_440_344_656_46,
                ],
            );
            seek(ctx, Duration::from_millis(150));
            assert!(sample().0 > exit.0 && sample().0 < 1.0);
            assert_eq!(
                sample().1,
                1.0,
                "{side:?}: backdrop can finish before the panel"
            );

            model.0.theme.motion.set(MotionPolicy::Instant);
            model.transition(false);
            assert_eq!(sample(), (0.0, 0.0));
            ctx.motion_manager.update_animations().unwrap();
            assert!(!ctx.motion_manager.has_running_animations());
            assert_eq!(live.animation_done.get(), Some(live.animation_serial.get()));
        });
    }
}

#[test]
fn sheet_exit_uses_panel_completion_even_with_an_in_progress_backdrop() {
    with_build_context(|ctx| {
        let owner = Rect::build(ctx).unwrap();
        let model = Model::<()>::default();
        model
            .0
            .theme
            .motion
            .set(MotionPolicy::Animated(Duration::from_millis(200)));
        model.init_timeline(ctx, owner.id());
        model.0.presentation.set(super::super::Presentation::Right);
        model.rebind_sheet_motion(ctx, owner.id(), false);
        let ids = ctx.motion_manager.get_component_animations(&owner.id());

        model.transition(true);
        ctx.motion_manager.update_animations().unwrap();
        for id in ids.iter().copied() {
            ctx.motion_manager.pause_animation(id);
            ctx.motion_manager
                .get_mut(id)
                .unwrap()
                .seek(Duration::from_millis(50));
        }
        ctx.motion_manager.update_animations().unwrap();

        model.transition(false);
        ctx.motion_manager.update_animations().unwrap();
        let live = &model.0.lifecycle;
        assert_eq!(live.animation_done.get(), None);
        // Keep the backdrop below its endpoint while allowing the panel's native finish callback.
        ctx.motion_manager.pause_animation(ids[1]);
        ctx.motion_manager
            .get_mut(ids[0])
            .unwrap()
            .seek(Duration::from_millis(48));
        ctx.motion_manager
            .get_mut(ids[1])
            .unwrap()
            .seek(Duration::from_millis(48));
        ctx.motion_manager
            .get_mut(ids[2])
            .unwrap()
            .seek(Duration::from_millis(48));
        ctx.motion_manager.update_animations().unwrap();

        assert_eq!(live.progress.get_val(), 0.0);
        assert!(live.overlay_progress.get_val() > 0.0);
        assert_eq!(live.animation_done.get(), Some(live.animation_serial.get()));
        live.keep_mounted.set(true);
        model.finish_transition(true).unwrap();
        assert_eq!(live.phase.get(), DialogStatus::Held);
    });
}

#[test]
fn changing_sheet_edge_during_entry_preserves_the_retained_screen_translation() {
    use crate::{
        sheet::{Sheet, SheetEvents, SheetProps, SheetSide, SheetState},
        theme::Theme,
    };
    use gfx_ui::{
        layout::StyleExt, prelude::px, semantics::SemanticRole, testing::semantic_snapshot,
    };

    with_build_context(|ctx| {
        let mut sheet: Box<Sheet> = Sheet::build(ctx).unwrap();
        let theme = Theme::default();
        theme
            .motion
            .set(MotionPolicy::Animated(Duration::from_millis(200)));
        let side = StateCell::new(SheetSide::Right);
        let state = SheetState::new(true);
        sheet
            .configure::<Rect, _>(
                ctx,
                &theme,
                &state,
                SheetProps {
                    side_source: Some(&side),
                    ..Default::default()
                },
                SheetEvents::default(),
                |body, _, _| {
                    body.height(px(120.0));
                    Ok(())
                },
            )
            .unwrap();
        for _ in 0..3 {
            semantic_snapshot(sheet.as_mut(), ctx, (960.0, 720.0)).unwrap();
        }
        let model = sheet.context().model().unwrap();
        model.transition(true);
        ctx.motion_manager.update_animations().unwrap();
        for id in ctx.motion_manager.get_component_animations(&sheet.id()) {
            ctx.motion_manager.pause_animation(id);
            ctx.motion_manager
                .get_mut(id)
                .unwrap()
                .seek(Duration::from_millis(50));
        }
        ctx.motion_manager.update_animations().unwrap();
        let get_panel = |sheet: &mut Sheet, ctx: &mut BuildContext| {
            semantic_snapshot(sheet, ctx, (960.0, 720.0))
                .unwrap()
                .nodes
                .into_iter()
                .find(|node| node.role == SemanticRole::Dialog)
                .unwrap()
        };
        let right = get_panel(sheet.as_mut(), ctx);
        assert!((right.bounds.x - 606.5365).abs() < 0.001, "{right:?}");

        side.set(SheetSide::Top);
        let top = get_panel(sheet.as_mut(), ctx);
        assert_eq!(top.id, right.id);
        assert_eq!(top.bounds.width, 960.0);
        assert!((top.bounds.x - 30.5365).abs() < 0.001, "{top:?}");
        assert_eq!(top.bounds.y, 0.0);
    });
}

#[test]
fn changing_the_exit_edge_retargets_only_translation_and_delays_panel_completion() {
    use super::super::Presentation;
    with_build_context(|ctx| {
        let owner = Rect::build(ctx).unwrap();
        let model = Model::<()>::default();
        model
            .0
            .theme
            .motion
            .set(MotionPolicy::Animated(Duration::from_millis(200)));
        model.init_timeline(ctx, owner.id());
        model.0.presentation.set(Presentation::Right);
        model.rebind_sheet_motion(ctx, owner.id(), false);
        let ids = ctx.motion_manager.get_component_animations(&owner.id());

        // Open at rest through the same track setup. Start a regular animated exit at 0ms.
        model.0.theme.motion.set(MotionPolicy::Instant);
        model.transition(true);
        ctx.motion_manager.update_animations().unwrap();
        model.finish_transition(true).unwrap();
        let live = &model.0.lifecycle;
        assert_eq!(live.phase.get(), DialogStatus::Open);
        model
            .0
            .theme
            .motion
            .set(MotionPolicy::Animated(Duration::from_millis(200)));
        model.transition(false);
        ctx.motion_manager.update_animations().unwrap();
        for id in ids.iter().copied() {
            ctx.motion_manager.pause_animation(id);
            ctx.motion_manager
                .get_mut(id)
                .unwrap()
                .seek(Duration::from_millis(50));
        }
        ctx.motion_manager.update_animations().unwrap();
        let opacity = live.progress.get_val();
        let backdrop = live.overlay_progress.get_val();
        let before = live.sheet_translation.get_val();
        assert!((opacity - 0.763_413).abs() < 0.000_002);
        assert!((before.0 - 9.463_49).abs() < 0.0001);
        assert_eq!(before.1, 0.0);

        model.0.presentation.set(Presentation::Top);
        live.keep_mounted.set(true);
        model.prepare(ctx).unwrap();
        assert_eq!(
            (live.progress.get_val(), live.overlay_progress.get_val()),
            (opacity, backdrop)
        );
        assert_eq!(live.sheet_translation.get_val(), before);
        ctx.motion_manager.update_animations().unwrap();
        assert_eq!(
            ctx.motion_manager.get(ids[2]).unwrap().duration,
            Duration::from_millis(200)
        );
        assert_eq!(live.progress.get_val(), opacity);
        assert_eq!(live.overlay_progress.get_val(), backdrop);

        // Opacity and backdrop finish after their original intervals. The retargeted
        // translation still has 50ms left and owns a share of the exit barrier.
        for (id, millis) in [(ids[0], 200), (ids[1], 200), (ids[2], 150)] {
            ctx.motion_manager.resume_animation(id);
            ctx.motion_manager
                .get_mut(id)
                .unwrap()
                .seek(Duration::from_millis(millis));
        }
        ctx.motion_manager.update_animations().unwrap();
        assert_eq!(live.progress.get_val(), 0.0);
        assert_eq!(live.overlay_progress.get_val(), 0.0);
        let moving = live.sheet_translation.get_val();
        assert!(moving.0 > 0.0 && moving.0 < before.0);
        assert!(moving.1 < 0.0 && moving.1 > -40.0);
        assert_eq!(live.animation_done.get(), None);
        model.finish_transition(true).unwrap();
        assert_eq!(live.phase.get(), DialogStatus::Exiting);

        ctx.motion_manager
            .get_mut(ids[2])
            .unwrap()
            .seek(Duration::from_millis(201));
        ctx.motion_manager.update_animations().unwrap();
        assert_eq!(live.sheet_translation.get_val(), (0.0, -40.0));
        model.finish_transition(true).unwrap();
        assert_eq!(live.phase.get(), DialogStatus::Held);
    });
}
