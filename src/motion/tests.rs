use super::*;
use gfx_ui::{build::Widget, elements::Rect, testing::with_build_context};
#[test]
fn timing_curve_matches_css_and_is_monotonic() {
    assert_eq!(standard(0.0), 0.0);
    assert_eq!(standard(1.0), 1.0);
    assert!((standard(0.5) - 0.7755613).abs() < 0.00001);
    for i in 0..100 {
        assert!(standard(i as f32 / 100.0) <= standard((i + 1) as f32 / 100.0));
    }
}
#[test]
fn retargeting_starts_from_current_paint_and_shortens_a_reversal() {
    let track = Track::new(0.0f32);
    let policy = MotionPolicy::Animated(Duration::from_millis(100));
    assert_eq!(
        track.retarget(10.0, policy),
        Some(Duration::from_millis(100))
    );
    track.sample(0.5);
    assert_eq!(track.value.get_val(), 5.0);
    assert_eq!(track.retarget(0.0, policy), Some(Duration::from_millis(50)));
    assert_eq!(track.value.get_val(), 5.0);
    track.sample(1.0);
    assert_eq!(track.value.get_val(), 0.0);
    assert_eq!(track.retarget(20.0, MotionPolicy::Instant), None);
    assert_eq!(track.value.get_val(), 20.0);
}
#[test]
fn color_interpolation_is_premultiplied_oklab_and_preserves_endpoints() {
    let start = Color::rgb(255, 0, 0);
    let end = Color::rgb(0, 0, 255);
    let ramp = Color::prepare(start, end);
    assert_eq!(Color::sample(ramp, 0.0), start);
    assert_eq!(Color::sample(ramp, 1.0), end);
    let mid = Color::sample(ramp, 0.5);
    assert!(
        (i16::from(mid.r) - 140).abs() <= 1
            && (i16::from(mid.g) - 83).abs() <= 1
            && (i16::from(mid.b) - 162).abs() <= 1
    );
    let fade = Color::sample(Color::prepare(Color::TRANSPARENT, end), 0.5);
    assert_eq!((fade.r, fade.g, fade.b), (0, 0, 255));
}
#[test]
fn reactive_instant_mode_and_retirement_cancel_pending_motion() {
    with_build_context(|ctx| {
        let root = Rect::build(ctx).unwrap();
        let scope = Bindings::default();
        let source = StateCell::new(0.0f32);
        let policy = StateCell::new(MotionPolicy::Animated(Duration::from_millis(100)));
        let output = bind(ctx, root.id(), &scope, &source, &policy);
        source.set(10.0);
        assert_eq!(output.get_val(), 0.0);
        policy.set(MotionPolicy::Instant);
        assert_eq!(output.get_val(), 10.0);
        ctx.motion_manager.update_animations().unwrap();
        assert_eq!(output.get_val(), 10.0);
        scope.clear();
        source.set(20.0);
        assert_eq!(output.get_val(), 10.0);
    });
}

#[test]
fn a_synchronous_policy_change_retires_the_old_animation_even_if_animated_policy_resumes() {
    with_build_context(|ctx| {
        let root = Rect::build(ctx).unwrap();
        let scope = Bindings::default();
        let source = StateCell::new(0.0f32);
        let animated = MotionPolicy::Animated(Duration::from_millis(100));
        let policy = StateCell::new(animated);
        let output = bind(ctx, root.id(), &scope, &source, &policy);

        source.set(10.0);
        ctx.motion_manager.update_animations().unwrap();
        let id = ctx.motion_manager.get_component_animations(&root.id())[0];
        ctx.motion_manager.pause_animation(id);
        ctx.motion_manager
            .get_mut(id)
            .unwrap()
            .seek(Duration::from_millis(25));
        ctx.motion_manager.update_animations().unwrap();
        assert!((0.0..10.0).contains(&output.get_val()));

        policy.set(MotionPolicy::Instant);
        source.set(20.0);
        assert_eq!(output.get_val(), 20.0);
        policy.set(animated);
        ctx.motion_manager.update_animations().unwrap();
        assert_eq!(output.get_val(), 20.0);
        assert_eq!(
            ctx.motion_manager.get(id).unwrap().state(),
            gfx_ui::motion::binding::BindingState::Pending,
        );
        assert!(!ctx.motion_manager.has_running_animations());
    });
}

#[test]
fn colors_match_the_actual_pinned_breadcrumb_browser_transition_curves() {
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!(
        "../../tests/fixtures/breadcrumb-color-transitions.json"
    ))
    .unwrap();
    assert_eq!(cases.len(), 8);
    let color = |value: &serde_json::Value| {
        assert_eq!(value[3], 255);
        Color::rgb(
            value[0].as_u64().unwrap() as u8,
            value[1].as_u64().unwrap() as u8,
            value[2].as_u64().unwrap() as u8,
        )
    };
    for (index, case) in cases.iter().enumerate() {
        assert_eq!(case["duration"], 150);
        assert_eq!(case["easing"], "cubic-bezier(0.4, 0, 0.2, 1)");
        let ramp = Color::prepare(color(&case["start"]), color(&case["end"]));
        for sample in case["samples"].as_array().unwrap() {
            let progress = sample["progress"].as_f64().unwrap() as f32;
            let actual = Color::sample(ramp, standard(progress));
            for (channel, expected) in [actual.r, actual.g, actual.b, actual.a]
                .into_iter()
                .zip(sample["color"].as_array().unwrap())
            {
                assert!(
                    (i16::from(channel) - expected.as_i64().unwrap() as i16).abs() <= 1,
                    "browser ramp {index} at {progress}: native {actual:?}, expected {}",
                    sample["color"]
                );
            }
        }
    }
}

#[test]
fn native_motion_uses_authored_css_retargets_displayed_paint_and_reuses_its_owner_slot() {
    with_build_context(|ctx| {
        let root = Rect::build(ctx).unwrap();
        let scope = Bindings::default();
        let source = StateCell::new(0.0_f32);
        let policy = StateCell::new(MotionPolicy::Animated(Duration::from_millis(100)));
        let output = bind(ctx, root.id(), &scope, &source, &policy);
        source.set(10.);
        ctx.motion_manager.update_animations().unwrap();
        let ids = ctx.motion_manager.get_component_animations(&root.id());
        assert_eq!(ids.len(), 1);
        let id = ids[0];
        assert_eq!(ctx.motion_manager.get(id).unwrap().easing, STANDARD);
        ctx.motion_manager.pause_animation(id);
        ctx.motion_manager
            .get_mut(id)
            .unwrap()
            .seek(Duration::from_millis(50));
        ctx.motion_manager.update_animations().unwrap();
        let displayed = output.get_val();
        assert!((displayed - 7.755_613).abs() < 0.000_1);
        source.set(0.);
        assert_eq!(output.get_val(), displayed);
        ctx.motion_manager.update_animations().unwrap();
        let duration = ctx.motion_manager.get(id).unwrap().duration;
        assert!((duration.as_secs_f64() - f64::from(displayed) / 100.).abs() < 0.000_01);
        ctx.motion_manager.get_mut(id).unwrap().seek(duration);
        ctx.motion_manager.update_animations().unwrap();
        assert_eq!(output.get_val(), 0.);
        assert!(!ctx.motion_manager.has_running_animations());
        assert_eq!(ctx.motion_manager.get_component_animations(&root.id()), ids);
    });
}

#[test]
fn native_owner_removal_cancels_running_motion_and_detaches_reactive_retargets() {
    with_build_context(|ctx| {
        let root = Rect::build(ctx).unwrap();
        let scope = Bindings::default();
        scope.attach(ctx, root.id()).unwrap();
        let source = StateCell::new(0.0_f32);
        let policy = StateCell::new(MotionPolicy::Animated(Duration::from_millis(100)));
        let output = bind(ctx, root.id(), &scope, &source, &policy);
        source.set(10.);
        ctx.motion_manager.update_animations().unwrap();
        assert!(ctx.motion_manager.has_running_animations());
        ctx.remove(root.id()).unwrap();
        let last = output.get_val();
        policy.set(MotionPolicy::Instant);
        source.set(20.);
        ctx.motion_manager.update_animations().unwrap();
        assert_eq!(output.get_val(), last);
        assert!(
            ctx.motion_manager
                .get_component_animations(&root.id())
                .is_empty()
        );
        assert!(!ctx.motion_manager.has_running_animations());
    });
}
