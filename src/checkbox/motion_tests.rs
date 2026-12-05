use super::*;
use crate::{
    style::{Interaction, Style},
    theme::Mode,
};
use gfx_ui::{
    Brush,
    motion::MotionPolicy,
    testing::{settled_semantic_snapshot, with_build_context},
};
use std::time::Duration;

fn seek(checkbox: &Checkbox, ctx: &mut BuildContext, time: Duration) -> Vec<Duration> {
    let mut durations = Vec::new();
    for id in ctx.motion_manager.get_component_animations(&checkbox.id()) {
        let duration = ctx.motion_manager.get(id).unwrap().duration;
        if !duration.is_zero() {
            durations.push(duration);
            ctx.motion_manager.pause_animation(id);
            ctx.motion_manager.get_mut(id).unwrap().seek(time);
        }
    }
    ctx.motion_manager.update_animations().unwrap();
    durations
}

fn configured(ctx: &mut BuildContext, theme: &Theme, state: &CheckableState) -> Box<Checkbox> {
    let mut checkbox = Checkbox::build(ctx).unwrap();
    checkbox
        .configure(
            ctx,
            theme,
            state,
            CheckboxProps::default(),
            CheckableEvents::default(),
        )
        .unwrap();
    settled_semantic_snapshot(checkbox.as_mut(), ctx, (64.0, 64.0)).unwrap();
    checkbox
}

#[test]
fn nova_checked_colors_retarget_independently_of_the_instant_focus_ring() {
    with_build_context(|ctx| {
        let theme = Theme::new(Mode::Light, Style::Nova);
        let state = CheckableState::default();
        let checkbox = configured(ctx, &theme, &state);
        let size = ctx.tree.node(checkbox.id()).unwrap().size();

        state.checked.set(true);
        ctx.motion_manager.update_animations().unwrap();
        let midpoint = Duration::from_millis(75);
        let authored = Duration::from_millis(150);
        assert_eq!(seek(&checkbox, ctx, midpoint), [authored; 3]);
        assert!(checkbox.surface.get_shadows().is_empty());

        checkbox.control.state.set(Interaction {
            focused: true,
            ..Default::default()
        });
        ctx.motion_manager.update_animations().unwrap();
        let shadows = checkbox.surface.get_shadows();
        assert_eq!(shadows.len(), 1);
        assert_eq!(shadows[0].shadow.spread, 3.0);
        assert_eq!(seek(&checkbox, ctx, midpoint), [authored; 3]);
        assert!(!ctx.tree.node(checkbox.id()).unwrap().is_dirty());
        assert_eq!(ctx.tree.node(checkbox.id()).unwrap().size(), size);
    });
}

#[test]
fn vega_focus_reverses_only_the_ring_and_instant_mode_keeps_elevation() {
    with_build_context(|ctx| {
        let theme = Theme::new(Mode::Dark, Style::Vega);
        let state = CheckableState::default();
        let checkbox = configured(ctx, &theme, &state);
        let elevation = checkbox.surface.get_shadows();
        assert_eq!(elevation.len(), 1);
        assert_eq!(elevation[0].shadow.offset_y, 1.0);
        assert_eq!(elevation[0].shadow.std_dev, 1.0);

        state.checked.set(true);
        ctx.motion_manager.update_animations().unwrap();
        let midpoint = Duration::from_millis(75);
        assert!(seek(&checkbox, ctx, midpoint).is_empty());

        checkbox.control.state.set(Interaction {
            focused: true,
            ..Default::default()
        });
        ctx.motion_manager.update_animations().unwrap();
        assert_eq!(seek(&checkbox, ctx, midpoint), [Duration::from_millis(150)]);
        let shadows = checkbox.surface.get_shadows();
        assert_eq!(shadows.len(), 2);
        assert_eq!(shadows[1], elevation[0]);
        // Frozen Chromium midpoint for the pinned 150 ms transition.
        assert!((shadows[0].shadow.spread - 2.32668).abs() < 0.00002);
        let Brush::Solid(ring) = shadows[0].color else {
            panic!("expected solid focus ring")
        };
        assert!(ring.a.abs_diff(99) <= 1);

        state.checked.set(false);
        ctx.motion_manager.update_animations().unwrap();
        assert_eq!(checkbox.surface.get_shadows(), shadows);
        assert_eq!(seek(&checkbox, ctx, midpoint), [Duration::from_millis(150)]);

        checkbox.control.state.set(Interaction::default());
        ctx.motion_manager.update_animations().unwrap();
        let reverse = seek(&checkbox, ctx, Duration::ZERO);
        assert_eq!(reverse.len(), 1);
        assert!((reverse[0].as_secs_f64() - 0.116334).abs() < 0.000002);
        assert_eq!(checkbox.surface.get_shadows(), shadows);
        theme.motion.set(MotionPolicy::Instant);
        ctx.motion_manager.update_animations().unwrap();
        assert_eq!(checkbox.surface.get_shadows(), elevation);
        assert!(!ctx.motion_manager.has_running_animations());
    });
}
