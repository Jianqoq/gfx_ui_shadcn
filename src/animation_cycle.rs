//! Reusable decorative timelines; hidden/reduced-motion widgets must not keep animating.
use crate::bindings::Bindings;
use gfx_ui::{
    build::{BuildContext, Widget},
    layout::StyleExt,
    motion::{
        Ease, MotionPolicy,
        binding::{BindingRepeat, property::Keyframe},
    },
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
    policy: &StateCell<MotionPolicy>,
    period: Duration,
) -> StateCell<f32> {
    bind_restarting(ctx, widget, scope, policy, period, None)
}
pub(crate) fn bind_restarting<W: Widget + StyleExt>(
    ctx: &mut BuildContext,
    widget: &mut W,
    scope: &Bindings,
    policy: &StateCell<MotionPolicy>,
    period: Duration,
    restart: Option<&StateCell<u64>>,
) -> StateCell<f32> {
    let phase = StateCell::new(0.0);
    let frame = phase.clone();
    let (id, trigger) = ctx
        .motion_manager
        .binding(widget.id(), period)
        .repeat(BindingRepeat::Repeat, None)
        .easing(Ease::Linear)
        .property(keyframes(), move |value| {
            frame.set_if_changed(value);
        })
        .build_with_trigger();
    ctx.motion_manager.pause_animation(id);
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
            command.animate(Ease::Linear, period, Duration::ZERO, keyframes());
        } else {
            command.cancel();
        }
    });
    scope.on_retire(move || {
        trigger.cancel();
    });
    phase
}
/// An owner-bound cycle whose policy can be rebound without discarding its animation or
/// caller-owned input and animation registrations.
pub(crate) struct RetainedCycle {
    pub phase: StateCell<f32>,
    pub bindings: Bindings,
    policy: StateCell<MotionPolicy>,
}

impl RetainedCycle {
    pub fn new<W: Widget + StyleExt>(
        ctx: &mut BuildContext,
        widget: &mut W,
        period: Duration,
    ) -> gfx_ui::errors::Result<Self> {
        let bindings = Bindings::default();
        bindings.attach(ctx, widget.id())?;
        let policy = StateCell::new(MotionPolicy::Instant);
        let phase = bind(ctx, widget, &bindings, &policy, period);
        Ok(Self {
            phase,
            bindings,
            policy,
        })
    }

    pub fn bind_policy(&self, scope: &Bindings, policy: &StateCell<MotionPolicy>) {
        let output = self.policy.clone();
        scope.watch(policy, move |value| output.set_if_changed(value));
    }
}

impl Drop for RetainedCycle {
    fn drop(&mut self) {
        self.bindings.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gfx_ui::{elements::Rect, motion::binding::BindingState, testing::with_build_context};
    #[test]
    fn decorative_cycle_reuses_one_timeline_and_stops_when_policy_or_scope_ends() {
        with_build_context(|ctx| {
            let mut root = Rect::build(ctx).unwrap();
            let scope = Bindings::default();
            let policy = StateCell::new(MotionPolicy::Instant);
            let phase = bind(ctx, root.as_mut(), &scope, &policy, Duration::from_secs(2));
            ctx.motion_manager.update_animations().unwrap();
            let ids = ctx.motion_manager.get_component_animations(&root.id());
            assert_eq!(ids.len(), 1);
            let id = ids[0];
            assert_eq!(phase.get_val(), 0.0);
            assert_eq!(
                ctx.motion_manager.get(id).unwrap().state(),
                BindingState::Pending
            );
            for _ in 0..3 {
                policy.set(MotionPolicy::Animated(Duration::from_millis(150)));
                ctx.motion_manager.update_animations().unwrap();
                assert_eq!(
                    ctx.motion_manager.get(id).unwrap().repeat_mode,
                    BindingRepeat::Repeat
                );
                assert_eq!(
                    ctx.motion_manager.get(id).unwrap().state(),
                    BindingState::Running
                );
                policy.set(MotionPolicy::Instant);
                ctx.motion_manager.update_animations().unwrap();
                assert_eq!(phase.get_val(), 0.0);
                assert_eq!(ctx.motion_manager.get_component_animations(&root.id()), ids);
            }
            policy.set(MotionPolicy::Animated(Duration::from_millis(100)));
            ctx.motion_manager.update_animations().unwrap();
            // Effective visibility events are verified by the real-window loading scene.
            scope.clear();
            policy.set(MotionPolicy::Animated(Duration::from_secs(1)));
            ctx.motion_manager.update_animations().unwrap();
            assert_eq!(
                ctx.motion_manager.get(id).unwrap().state(),
                BindingState::Pending
            );
        });
    }
    #[test]
    fn caret_restart_resets_the_phase_without_allocating_a_second_timeline() {
        with_build_context(|ctx| {
            let mut root = Rect::build(ctx).unwrap();
            let scope = Bindings::default();
            let policy = StateCell::new(MotionPolicy::Animated(Duration::from_millis(150)));
            let revision = StateCell::new(0);
            let phase = bind_restarting(
                ctx,
                root.as_mut(),
                &scope,
                &policy,
                Duration::from_secs(1),
                Some(&revision),
            );
            ctx.motion_manager.update_animations().unwrap();
            let ids = ctx.motion_manager.get_component_animations(&root.id());
            for value in 1..4 {
                phase.set(0.75);
                revision.set(value);
                assert_eq!(phase.get_val(), 0.0);
                ctx.motion_manager.update_animations().unwrap();
                assert_eq!(ctx.motion_manager.get_component_animations(&root.id()), ids);
                assert_eq!(
                    ctx.motion_manager.get(ids[0]).unwrap().state(),
                    BindingState::Running
                );
            }
            scope.clear();
            ctx.motion_manager.update_animations().unwrap();
            revision.set(5);
            ctx.motion_manager.update_animations().unwrap();
            assert_eq!(
                ctx.motion_manager.get(ids[0]).unwrap().state(),
                BindingState::Pending
            );
        });
    }
}
