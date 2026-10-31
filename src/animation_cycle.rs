//! Reusable decorative timelines; hidden/reduced-motion widgets must not keep animating.
use crate::bindings::Bindings;
use gfx_ui::{
    animation::{RepeatMode, VisualTransition, property::Keyframe},
    build::{BuildContext, Widget},
    layout::StyleExt,
    var::StateCell,
};
use std::time::Duration;
fn keyframes() -> [Keyframe; 2] {
    [
        Keyframe {
            time: 0.0,
            value: 0.0.into(),
        },
        Keyframe {
            time: 1.0,
            value: 1.0.into(),
        },
    ]
}
pub(crate) fn bind<W: Widget + StyleExt>(
    ctx: &mut BuildContext,
    widget: &mut W,
    scope: &Bindings,
    policy: &StateCell<VisualTransition>,
    period: Duration,
) -> StateCell<f32> {
    bind_restarting(ctx, widget, scope, policy, period, None)
}
pub(crate) fn bind_restarting<W: Widget + StyleExt>(
    ctx: &mut BuildContext,
    widget: &mut W,
    scope: &Bindings,
    policy: &StateCell<VisualTransition>,
    period: Duration,
    restart: Option<&StateCell<u64>>,
) -> StateCell<f32> {
    let phase = StateCell::new(0.0);
    let frame = phase.clone();
    let (id, trigger) = ctx
        .animation_manager
        .builder(widget.id(), period)
        .repeat(RepeatMode::Repeat, None)
        .easing(gfx_ui::animation::easing::linear)
        .property(keyframes(), move |value| {
            frame.set_if_changed(value);
        })
        .build_with_trigger();
    ctx.animation_manager.pause_animation(id);
    let visible = StateCell::new(widget.is_visible());
    let state = visible.clone();
    widget.on_visible(ctx, move |e| {
        state.set_if_changed(e.event.visible);
        Ok(())
    });
    let motion = policy.clone();
    let restart = restart.cloned().unwrap_or_else(|| StateCell::new(0));
    let enabled = scope.cell(
        [
            policy.dependency(),
            visible.dependency(),
            restart.dependency(),
        ],
        move || {
            (
                motion.get_val().duration().is_some() && visible.get_val(),
                restart.get_val(),
            )
        },
    );
    let reset = phase.clone();
    let command = trigger.clone();
    scope.watch(enabled.as_state(), move |(enabled, _)| {
        reset.set_if_changed(0.0);
        if enabled {
            command.animate(
                gfx_ui::animation::easing::linear,
                period,
                Duration::ZERO,
                keyframes(),
            );
        } else {
            command.cancel();
        }
    });
    scope.on_retire(move || {
        trigger.cancel();
    });
    phase
}
#[cfg(test)]
mod tests {
    use super::*;
    use gfx_ui::{animation::AnimationState, elements::Rect, testing::with_build_context};
    #[test]
    fn decorative_cycle_reuses_one_timeline_and_stops_when_policy_or_scope_ends() {
        with_build_context(|ctx| {
            let mut root = Rect::build(ctx).unwrap();
            let scope = Bindings::default();
            let policy = StateCell::new(VisualTransition::Instant);
            let phase = bind(ctx, root.as_mut(), &scope, &policy, Duration::from_secs(2));
            ctx.animation_manager.update_animations().unwrap();
            let ids = ctx.animation_manager.get_component_animations(&root.id());
            assert_eq!(ids.len(), 1);
            let id = ids[0];
            assert_eq!(phase.get_val(), 0.0);
            assert_eq!(
                ctx.animation_manager.get(id).unwrap().state,
                AnimationState::Pending
            );
            for _ in 0..3 {
                policy.set(VisualTransition::Animated(Duration::from_millis(150)));
                ctx.animation_manager.update_animations().unwrap();
                assert_eq!(
                    ctx.animation_manager.get(id).unwrap().repeat_mode,
                    RepeatMode::Repeat
                );
                assert_eq!(
                    ctx.animation_manager.get(id).unwrap().state,
                    AnimationState::Running
                );
                policy.set(VisualTransition::Instant);
                ctx.animation_manager.update_animations().unwrap();
                assert_eq!(phase.get_val(), 0.0);
                assert_eq!(
                    ctx.animation_manager.get_component_animations(&root.id()),
                    ids
                );
            }
            policy.set(VisualTransition::Animated(Duration::from_millis(100)));
            ctx.animation_manager.update_animations().unwrap();
            // Effective visibility events are verified by the real-window loading scene.
            scope.clear();
            policy.set(VisualTransition::Animated(Duration::from_secs(1)));
            ctx.animation_manager.update_animations().unwrap();
            assert_eq!(
                ctx.animation_manager.get(id).unwrap().state,
                AnimationState::Pending
            );
        });
    }
    #[test]
    fn caret_restart_resets_the_phase_without_allocating_a_second_timeline() {
        with_build_context(|ctx| {
            let mut root = Rect::build(ctx).unwrap();
            let scope = Bindings::default();
            let policy = StateCell::new(VisualTransition::Animated(Duration::from_millis(150)));
            let revision = StateCell::new(0);
            let phase = bind_restarting(
                ctx,
                root.as_mut(),
                &scope,
                &policy,
                Duration::from_secs(1),
                Some(&revision),
            );
            ctx.animation_manager.update_animations().unwrap();
            let ids = ctx.animation_manager.get_component_animations(&root.id());
            for value in 1..4 {
                phase.set(0.75);
                revision.set(value);
                assert_eq!(phase.get_val(), 0.0);
                ctx.animation_manager.update_animations().unwrap();
                assert_eq!(
                    ctx.animation_manager.get_component_animations(&root.id()),
                    ids
                );
                assert_eq!(
                    ctx.animation_manager.get(ids[0]).unwrap().state,
                    AnimationState::Running
                );
            }
            scope.clear();
            ctx.animation_manager.update_animations().unwrap();
            revision.set(5);
            ctx.animation_manager.update_animations().unwrap();
            assert_eq!(
                ctx.animation_manager.get(ids[0]).unwrap().state,
                AnimationState::Pending
            );
        });
    }
}
