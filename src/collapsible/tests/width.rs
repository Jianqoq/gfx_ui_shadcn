use super::*;
use gfx_ui::{build::BuildContext, motion::binding::BindingId};

const VIEWPORT: (f32, f32) = (320.0, 200.0);
const DURATION: Duration = Duration::from_millis(600);

fn sample(disclosure: &mut Disclosure, ctx: &mut BuildContext, track: BindingId, time: Duration) {
    ctx.motion_manager.pause_animation(track);
    ctx.motion_manager.get_mut(track).unwrap().seek(time);
    ctx.motion_manager.update_animations().unwrap();
    settled_semantic_snapshot(disclosure, ctx, VIEWPORT).unwrap();
}

#[test]
fn width_transition_matches_browser_and_returns_to_container_layout() {
    let browser: Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/collapsible-width-browser.json"
    ))
    .unwrap();
    with_build_context(|ctx| {
        let mut disclosure = Disclosure::build(ctx).unwrap();
        let state = CollapsibleState::default();
        let policy = StateCell::new(MotionPolicy::Animated(DURATION));
        let container_width = StateCell::new(Dimension::length(240.0));
        disclosure.root.width(&container_width);
        disclosure
            .root
            .configure(ctx, &state, Default::default())
            .unwrap();
        disclosure
            .panel
            .root
            .pad_top(LengthPercentage::length(6.0))
            .pad_right(LengthPercentage::length(8.0))
            .pad_bottom(LengthPercentage::length(10.0))
            .pad_left(LengthPercentage::length(12.0));
        disclosure
            .panel
            .root
            .configure_width_transition(ctx, Dimension::auto(), &policy, DURATION, Ease::Linear)
            .unwrap();
        disclosure
            .panel
            .root
            .configure::<Rect, _>(
                ctx,
                &disclosure.root.context(),
                Default::default(),
                |body, _| {
                    body.height(Dimension::length(48.0));
                    Ok(())
                },
            )
            .unwrap();

        let id = disclosure.panel.id();
        let panel = disclosure.panel.root.context();
        let index = Reading::new(
            ctx,
            Rc::downgrade(&disclosure.get_base().get_redraw_signal()),
        );
        let check = |ctx: &BuildContext, step: &str| {
            let official = &browser[step];
            let css_length = |key| {
                official[key]
                    .as_str()
                    .unwrap()
                    .strip_suffix("px")
                    .map(|px| px.parse::<f32>().unwrap())
            };
            assert_eq!(
                panel.transition_dimensions().map(|d| d.width),
                css_length("width"),
                "{step} scroll width"
            );
            assert_eq!(
                panel.transition_dimensions().map(|d| d.height),
                css_length("height"),
                "{step} scroll height"
            );
            let actual = ctx.tree.size(id).unwrap().0;
            let expected = official["displayed"].as_f64().unwrap() as f32;
            assert!(
                (actual - expected).abs() < 0.03,
                "{step}: width {actual}, expected {expected}"
            );
            assert_eq!(
                index.contains(ctx, id, "ending-style"),
                official["ending"].as_bool().unwrap(),
                "{step} ending"
            );
        };
        crate::test_frames::idle(disclosure.as_mut(), ctx, VIEWPORT).unwrap();
        let track = ctx.motion_manager.get_component_animations(&id)[0];
        state.open.set(true);
        crate::test_frames::idle(disclosure.as_mut(), ctx, VIEWPORT).unwrap();
        let body = panel.body_id().unwrap();
        assert_eq!(
            ctx.tree.size(id).unwrap().0,
            20.0,
            "expanded measurement was never presented"
        );
        ctx.motion_manager.update_animations().unwrap();
        sample(disclosure.as_mut(), ctx, track, DURATION / 2);
        check(ctx, "opening");
        sample(disclosure.as_mut(), ctx, track, DURATION);
        check(ctx, "open");

        container_width.set(Dimension::length(180.0));
        crate::test_frames::idle(disclosure.as_mut(), ctx, VIEWPORT).unwrap();
        check(ctx, "resized");
        state.open.set(false);
        ctx.motion_manager.update_animations().unwrap();
        sample(disclosure.as_mut(), ctx, track, DURATION / 2);
        check(ctx, "closing");
        assert_eq!(panel.body_id(), Some(body));
        sample(disclosure.as_mut(), ctx, track, DURATION);
        crate::test_frames::idle(disclosure.as_mut(), ctx, VIEWPORT).unwrap();
        assert!(panel.body_id().is_none());
    });
}

#[test]
fn reversing_a_close_remeasures_the_expanded_width_without_remounting() {
    with_build_context(|ctx| {
        let mut disclosure = Disclosure::build(ctx).unwrap();
        let state = CollapsibleState::new(true);
        let policy = StateCell::new(MotionPolicy::Animated(DURATION));
        let expanded = StateCell::new(Dimension::length(200.0));
        disclosure
            .root
            .configure(ctx, &state, Default::default())
            .unwrap();
        disclosure
            .panel
            .root
            .configure_width_transition(ctx, &expanded, &policy, DURATION, Ease::Linear)
            .unwrap();
        disclosure
            .panel
            .root
            .configure::<Rect, _>(
                ctx,
                &disclosure.root.context(),
                Default::default(),
                |body, _| {
                    body.height(Dimension::length(30.0));
                    Ok(())
                },
            )
            .unwrap();
        let id = disclosure.panel.id();
        let panel = disclosure.panel.root.context();
        crate::test_frames::idle(disclosure.as_mut(), ctx, VIEWPORT).unwrap();
        let body = panel.body_id().unwrap();
        assert_eq!(ctx.tree.size(id).unwrap().0, 200.0);
        let track = ctx.motion_manager.get_component_animations(&id)[0];
        state.open.set(false);
        ctx.motion_manager.update_animations().unwrap();
        sample(disclosure.as_mut(), ctx, track, DURATION / 2);
        assert_eq!(ctx.tree.size(id).unwrap().0, 100.0);
        expanded.set(Dimension::length(260.0));
        state.open.set(true);
        crate::test_frames::idle(disclosure.as_mut(), ctx, VIEWPORT).unwrap();
        let displayed_at_reversal = ctx.tree.size(id).unwrap().0;
        assert!((displayed_at_reversal - 100.0).abs() < 0.03);
        assert_eq!(panel.body_id(), Some(body));
        assert_eq!(panel.transition_dimensions().unwrap().width, 260.0);
        ctx.motion_manager.update_animations().unwrap();
        sample(disclosure.as_mut(), ctx, track, DURATION);
        assert_eq!(ctx.tree.size(id).unwrap().0, 260.0);
        assert!(panel.transition_dimensions().is_none());

        expanded.set(Dimension::length(190.0));
        crate::test_frames::idle(disclosure.as_mut(), ctx, VIEWPORT).unwrap();
        assert_eq!(ctx.tree.size(id).unwrap().0, 190.0);
        assert!(panel.transition_dimensions().is_none());
    });
}

#[test]
fn paired_size_tracks_return_to_layout_and_unmount_only_after_the_longer_track() {
    with_build_context(|ctx| {
        let mut disclosure = Disclosure::build(ctx).unwrap();
        let state = CollapsibleState::default();
        let policy = StateCell::new(MotionPolicy::Animated(DURATION));
        let expanded = StateCell::new(Dimension::length(200.0));
        disclosure
            .root
            .configure(ctx, &state, Default::default())
            .unwrap();
        disclosure
            .panel
            .root
            .configure_width_transition(ctx, &expanded, &policy, DURATION / 2, Ease::Linear)
            .unwrap();
        disclosure
            .panel
            .root
            .configure_height_transition(ctx, &policy, DURATION, Ease::Linear)
            .unwrap();
        disclosure
            .panel
            .root
            .configure::<Rect, _>(
                ctx,
                &disclosure.root.context(),
                Default::default(),
                |body, _| {
                    body.width(Dimension::length(500.0))
                        .height(Dimension::length(48.0));
                    Ok(())
                },
            )
            .unwrap();
        let id = disclosure.panel.id();
        let panel = disclosure.panel.root.context();
        let tracks = ctx.motion_manager.get_component_animations(&id);
        let [width, height] = tracks.as_slice() else {
            panic!("expected two Motion tracks");
        };
        crate::test_frames::idle(disclosure.as_mut(), ctx, VIEWPORT).unwrap();
        state.open.set(true);
        crate::test_frames::idle(disclosure.as_mut(), ctx, VIEWPORT).unwrap();
        ctx.motion_manager.update_animations().unwrap();
        sample(disclosure.as_mut(), ctx, *width, DURATION / 2);
        sample(disclosure.as_mut(), ctx, *height, DURATION / 2);
        expanded.set(Dimension::length(180.0));
        crate::test_frames::idle(disclosure.as_mut(), ctx, VIEWPORT).unwrap();
        assert_eq!(ctx.tree.size(id).unwrap(), (200.0, 24.0));
        assert_eq!(panel.transition_dimensions().unwrap().width, 500.0);
        sample(disclosure.as_mut(), ctx, *height, DURATION);
        assert_eq!(ctx.tree.size(id).unwrap(), (180.0, 48.0));
        assert!(panel.transition_dimensions().is_none());

        state.open.set(false);
        ctx.motion_manager.update_animations().unwrap();
        sample(disclosure.as_mut(), ctx, *width, DURATION / 2);
        sample(disclosure.as_mut(), ctx, *height, DURATION / 2);
        assert_eq!(panel.status(), CollapsibleContentStatus::Exiting);
        assert!(panel.body_id().is_some());
        sample(disclosure.as_mut(), ctx, *height, DURATION);
        crate::test_frames::idle(disclosure.as_mut(), ctx, VIEWPORT).unwrap();
        assert!(panel.body_id().is_none());
    });
}

#[test]
fn hidden_body_width_entry_honors_reduced_motion_without_a_stale_exit() {
    with_build_context(|ctx| {
        let mut disclosure = Disclosure::build(ctx).unwrap();
        let state = CollapsibleState::default();
        let policy = StateCell::new(MotionPolicy::Animated(DURATION));
        disclosure
            .root
            .configure(ctx, &state, Default::default())
            .unwrap();
        disclosure
            .panel
            .root
            .configure_width_transition(
                ctx,
                Dimension::length(140.0),
                &policy,
                DURATION,
                Ease::Linear,
            )
            .unwrap();
        disclosure
            .panel
            .root
            .configure::<Rect, _>(
                ctx,
                &disclosure.root.context(),
                Default::default(),
                |body, _| {
                    body.visible(false)
                        .width(Dimension::length(500.0))
                        .height(Dimension::length(48.0));
                    Ok(())
                },
            )
            .unwrap();
        let id = disclosure.panel.id();
        let panel = disclosure.panel.root.context();
        let track = ctx.motion_manager.get_component_animations(&id)[0];
        crate::test_frames::idle(disclosure.as_mut(), ctx, VIEWPORT).unwrap();
        state.open.set(true);
        crate::test_frames::idle(disclosure.as_mut(), ctx, VIEWPORT).unwrap();
        ctx.motion_manager.update_animations().unwrap();
        sample(disclosure.as_mut(), ctx, track, DURATION / 2);
        assert_eq!(ctx.tree.size(id).unwrap(), (70.0, 0.0));
        assert_eq!(panel.transition_dimensions().unwrap().width, 140.0);
        policy.set(MotionPolicy::Instant);
        crate::test_frames::idle(disclosure.as_mut(), ctx, VIEWPORT).unwrap();
        assert_eq!(ctx.tree.size(id).unwrap(), (140.0, 0.0));
        state.open.set(false);
        crate::test_frames::idle(disclosure.as_mut(), ctx, VIEWPORT).unwrap();
        assert!(panel.body_id().is_none());
        ctx.motion_manager.update_animations().unwrap();
        assert!(!ctx.motion_manager.has_running_animations());
    });
}
