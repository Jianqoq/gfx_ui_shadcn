//! Retargetable CSS-style transitions. One paused native timeline per bound value, no remounts.
use crate::{
    bindings::Bindings,
    style::ControlColors,
    theme::{from_oklab, oklab},
};
use gfx_ui::{
    Color,
    build::BuildContext,
    ids::ElementId,
    motion::{
        Ease, MotionPolicy,
        binding::{BindingId, NumberMotionUpdate, property::Keyframe},
    },
    var::StateCell,
};
use std::{cell::Cell, rc::Rc, time::Duration};

mod shadows;
pub(crate) use shadows::RingShadows;

/// Authored CSS curves, executed by Motion's f64 easing implementation.
pub(crate) const STANDARD: Ease = Ease::CubicBezier(0.4, 0.0, 0.2, 1.0);
pub(crate) const CSS_EASE: Ease = Ease::CubicBezier(0.25, 0.1, 0.25, 1.0);
#[cfg(test)]
pub(crate) fn standard(time: f32) -> f32 {
    sample_curve(STANDARD, time)
}
pub(crate) fn ease(time: f32, first: f64, second: f64) -> f32 {
    sample_curve(Ease::CubicBezier(first, 0.0, second, 1.0), time)
}
#[cfg(test)]
pub(crate) fn css_ease(time: f32) -> f32 {
    sample_curve(CSS_EASE, time)
}
pub(crate) fn sample_curve(curve: Ease, time: f32) -> f32 {
    curve
        .sample(f64::from(time))
        .expect("finite CSS progress and valid authored curve") as f32
}

pub(crate) trait Value: Copy + PartialEq + 'static {
    type Ramp: Copy;
    fn prepare(start: Self, end: Self) -> Self::Ramp;
    fn sample(ramp: Self::Ramp, progress: f32) -> Self;
}
impl Value for f32 {
    type Ramp = (f32, f32);
    fn prepare(start: Self, end: Self) -> Self::Ramp {
        (start, end)
    }
    fn sample((start, end): Self::Ramp, progress: f32) -> Self {
        ((1.0 - f64::from(progress)) * f64::from(start) + f64::from(progress) * f64::from(end))
            as f32
    }
}
impl Value for (f32, f32) {
    type Ramp = (<f32 as Value>::Ramp, <f32 as Value>::Ramp);
    fn prepare(start: Self, end: Self) -> Self::Ramp {
        (f32::prepare(start.0, end.0), f32::prepare(start.1, end.1))
    }
    fn sample((x, y): Self::Ramp, progress: f32) -> Self {
        (f32::sample(x, progress), f32::sample(y, progress))
    }
}
#[derive(Clone, Copy)]
pub(crate) struct ColorRamp {
    start: Color,
    end: Color,
    left: [f64; 3],
    right: [f64; 3],
    a: f64,
    b: f64,
}
impl Value for Color {
    type Ramp = ColorRamp;
    fn prepare(start: Self, end: Self) -> Self::Ramp {
        ColorRamp {
            start,
            end,
            left: oklab(start),
            right: oklab(end),
            a: f64::from(start.a) / 255.0,
            b: f64::from(end.a) / 255.0,
        }
    }
    fn sample(r: Self::Ramp, progress: f32) -> Self {
        if progress <= 0.0 {
            return r.start;
        }
        if progress >= 1.0 {
            return r.end;
        }
        let t = f64::from(progress);
        let alpha = r.a * (1.0 - t) + r.b * t;
        if alpha == 0.0 {
            return Color::TRANSPARENT;
        }
        let mut lab = [0.0; 3];
        for (i, value) in lab.iter_mut().enumerate() {
            *value = (r.left[i] * r.a * (1.0 - t) + r.right[i] * r.b * t) / alpha;
        }
        from_oklab(lab, alpha)
    }
}
impl Value for ControlColors {
    type Ramp = [ColorRamp; 4];
    fn prepare(start: Self, end: Self) -> Self::Ramp {
        [
            Color::prepare(start.background, end.background),
            Color::prepare(start.foreground, end.foreground),
            Color::prepare(start.border, end.border),
            Color::prepare(start.ring, end.ring),
        ]
    }
    fn sample(r: Self::Ramp, progress: f32) -> Self {
        Self {
            background: Color::sample(r[0], progress),
            foreground: Color::sample(r[1], progress),
            border: Color::sample(r[2], progress),
            ring: Color::sample(r[3], progress),
        }
    }
}
#[derive(Clone, Copy)]
struct PendingTarget<T> {
    value: T,
    policy: MotionPolicy,
    easing: Ease,
    snapped: bool,
}

pub(crate) struct Track<T: Value> {
    value: StateCell<T>,
    target: Cell<T>,
    adjusted_start: Cell<T>,
    factor: Cell<f32>,
    progress: Cell<f32>,
    ramp: Cell<T::Ramp>,
    pending: Cell<Option<PendingTarget<T>>>,
}
impl<T: Value> Track<T> {
    fn new(value: T) -> Self {
        Self::for_value(StateCell::new(value))
    }
    pub(crate) fn for_value(value: StateCell<T>) -> Self {
        let start = value.get_val();
        Self {
            value,
            target: Cell::new(start),
            adjusted_start: Cell::new(start),
            factor: Cell::new(1.0),
            progress: Cell::new(1.0),
            ramp: Cell::new(T::prepare(start, start)),
            pending: Cell::new(None),
        }
    }
    fn commit_target(&self) -> NumberMotionUpdate {
        let Some(pending) = self.pending.take() else {
            return NumberMotionUpdate::Keep;
        };
        // Browser computed styles can coalesce several writes before the next style sample.
        // Compare the final target with the last committed one before touching reversal state.
        if pending.value == self.target.get() {
            return if pending.snapped {
                NumberMotionUpdate::Cancel
            } else {
                NumberMotionUpdate::Keep
            };
        }
        match self.retarget(pending.value, pending.policy) {
            Some(duration) => NumberMotionUpdate::Restart {
                easing: pending.easing,
                duration,
                delay: Duration::ZERO,
            },
            None => NumberMotionUpdate::Cancel,
        }
    }
    pub(crate) fn target(&self) -> T {
        self.target.get()
    }
    pub(crate) fn sample(&self, progress: f32) {
        self.progress.set(progress);
        self.value
            .set_if_changed(T::sample(self.ramp.get(), progress));
    }
    pub(crate) fn retarget(&self, next: T, transition: MotionPolicy) -> Option<Duration> {
        let current = self.value.get_val();
        let factor = if next == self.adjusted_start.get() {
            (self.progress.get() * self.factor.get() + 1.0 - self.factor.get())
                .abs()
                .clamp(0.0, 1.0)
        } else {
            1.0
        };
        let adjusted_start = if next == self.adjusted_start.get() {
            self.target.get()
        } else {
            current
        };
        self.target.set(next);
        self.adjusted_start.set(adjusted_start);
        self.factor.set(factor);
        self.ramp.set(T::prepare(current, next));
        let duration = transition.duration().map(|d| d.mul_f64(f64::from(factor)));
        if current == next || duration.is_none_or(|d| d.is_zero()) {
            self.progress.set(1.0);
            self.factor.set(1.0);
            self.adjusted_start.set(next);
            self.value.set_if_changed(next);
            return None;
        }
        self.progress.set(0.0);
        duration
    }
}

pub(crate) fn bind<T: Value>(
    ctx: &mut BuildContext,
    owner: ElementId,
    scope: &Bindings,
    source: &StateCell<T>,
    transition: &StateCell<MotionPolicy>,
) -> StateCell<T> {
    bind_with_easing(ctx, owner, scope, source, transition, STANDARD)
}
pub(crate) fn bind_with_easing<T: Value>(
    ctx: &mut BuildContext,
    owner: ElementId,
    scope: &Bindings,
    source: &StateCell<T>,
    transition: &StateCell<MotionPolicy>,
    easing: Ease,
) -> StateCell<T> {
    let inputs = scope.cell([source.dependency(), transition.dependency()], {
        let source = source.clone();
        let transition = transition.clone();
        move || (source.get_val(), transition.get_val(), easing)
    });
    bind_target(ctx, owner, scope, inputs.as_state())
}

/// The target selects its authored easing and timing atomically with its value.
pub(crate) fn bind_target<T: Value>(
    ctx: &mut BuildContext,
    owner: ElementId,
    scope: &Bindings,
    source: &StateCell<(T, MotionPolicy, Ease)>,
) -> StateCell<T> {
    bind_target_with_id(ctx, owner, scope, source).0
}

/// Layout-dependent consumers can couple their lifetime to the same Motion binding.
pub(crate) fn bind_target_with_id<T: Value>(
    ctx: &mut BuildContext,
    owner: ElementId,
    scope: &Bindings,
    source: &StateCell<(T, MotionPolicy, Ease)>,
) -> (StateCell<T>, BindingId) {
    let track = Rc::new(Track::new(source.get_val().0));
    let frame = track.clone();
    let (id, trigger) = ctx
        .motion_manager
        .binding(owner, Duration::ZERO)
        .property(
            [
                Keyframe {
                    time: 0.0,
                    value: 0.0.into(),
                },
                Keyframe {
                    time: 1.0,
                    value: 1.0.into(),
                },
            ],
            move |p| frame.sample(p),
        )
        .build_with_trigger();
    // Reactive motion can be enabled later; the reusable slot stays paused until a target changes.
    ctx.motion_manager.pause_animation(id);
    let output = track.value.clone();
    let watcher = trigger.clone();
    let resolve = {
        let track = track.clone();
        Rc::new(move || track.commit_target())
    };
    scope.watch(source, move |(next, policy, easing)| {
        let instant = policy.duration().is_none();
        let pending = track.pending.get();
        if pending.is_none()
            && next == track.target.get()
            && (!instant || track.progress.get() == 1.0)
        {
            return;
        }
        track.pending.set(Some(PendingTarget {
            value: next,
            policy,
            easing,
            snapped: instant || pending.is_some_and(|target| target.snapped),
        }));
        watcher.retarget_with(resolve.clone());
        if instant {
            track.retarget(next, policy);
        }
    });
    scope.on_retire(move || {
        trigger.cancel();
    });
    (output, id)
}

#[cfg(test)]
mod tests;
