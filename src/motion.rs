//! Retargetable CSS-style transitions. One paused native timeline per bound value, no remounts.
use crate::{
    bindings::Bindings,
    style::ControlColors,
    theme::{from_oklab, oklab},
};
use gfx_ui::{
    Color,
    animation::{VisualTransition, property::Keyframe},
    build::BuildContext,
    ids::ElementId,
    var::StateCell,
};
use std::{cell::Cell, rc::Rc, time::Duration};

/// Tailwind's default cubic-bezier(.4, 0, .2, 1), solved in time rather than treating x as its parameter.
pub(crate) fn standard(time: f32) -> f32 {
    ease(time, 0.4, 0.2)
}

/// Cubic timing with horizontal endpoint tangents and the supplied x control points.
pub(crate) fn ease(time: f32, first: f64, second: f64) -> f32 {
    if !time.is_finite() {
        return time;
    }
    if time <= 0.0 {
        return 0.0;
    }
    if time >= 1.0 {
        return 1.0;
    }
    let time = f64::from(time);
    let (mut lo, mut hi) = (0.0_f64, 1.0_f64);
    for _ in 0..24 {
        let u = (lo + hi) * 0.5;
        let x = 3.0 * first * (1.0 - u).powi(2) * u + 3.0 * second * (1.0 - u) * u * u + u * u * u;
        if x < time {
            lo = u;
        } else {
            hi = u;
        }
    }
    let u = (lo + hi) * 0.5;
    (3.0 * (1.0 - u) * u * u + u * u * u) as f32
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
struct Track<T: Value> {
    value: StateCell<T>,
    target: Cell<T>,
    adjusted_start: Cell<T>,
    factor: Cell<f32>,
    progress: Cell<f32>,
    ramp: Cell<T::Ramp>,
}
impl<T: Value> Track<T> {
    fn new(value: T) -> Self {
        Self {
            value: StateCell::new(value),
            target: Cell::new(value),
            adjusted_start: Cell::new(value),
            factor: Cell::new(1.0),
            progress: Cell::new(1.0),
            ramp: Cell::new(T::prepare(value, value)),
        }
    }
    fn sample(&self, progress: f32) {
        self.progress.set(progress);
        self.value
            .set_if_changed(T::sample(self.ramp.get(), progress));
    }
    fn retarget(&self, next: T, transition: VisualTransition) -> Option<Duration> {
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
    transition: &StateCell<VisualTransition>,
) -> StateCell<T> {
    let track = Rc::new(Track::new(source.get_val()));
    let frame = track.clone();
    let (id, trigger) = ctx
        .animation_manager
        .builder(owner, Duration::ZERO)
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
    ctx.animation_manager.pause_animation(id);
    let inputs = scope.cell([source.dependency(), transition.dependency()], {
        let source = source.clone();
        let transition = transition.clone();
        move || (source.get_val(), transition.get_val())
    });
    let output = track.value.clone();
    let watcher = trigger.clone();
    scope.watch(inputs.as_state(), move |(next, policy)| {
        if let Some(duration) = track.retarget(next, policy) {
            watcher.animate(
                standard,
                duration,
                Duration::ZERO,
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
            );
        } else {
            watcher.cancel();
        }
    });
    scope.on_retire(move || {
        trigger.cancel();
    });
    output
}

#[cfg(test)]
mod tests {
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
        let policy = VisualTransition::Animated(Duration::from_millis(100));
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
        assert_eq!(track.retarget(20.0, VisualTransition::Instant), None);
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
            let policy = StateCell::new(VisualTransition::Animated(Duration::from_millis(100)));
            let output = bind(ctx, root.id(), &scope, &source, &policy);
            source.set(10.0);
            assert_eq!(output.get_val(), 0.0);
            policy.set(VisualTransition::Instant);
            assert_eq!(output.get_val(), 10.0);
            ctx.animation_manager.update_animations().unwrap();
            assert_eq!(output.get_val(), 10.0);
            scope.clear();
            source.set(20.0);
            assert_eq!(output.get_val(), 10.0);
        });
    }
}
