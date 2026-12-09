use gfx_ui::motion::{Ease, binding::property::Keyframe};
use std::time::Duration;

pub(super) const SCROLL_EPSILON: f64 = 0.01;

/// Preserve the signed initial tangent. A same-direction retarget close to the end shortens
/// the segment, while a reversal can move briefly in the old direction before turning.
pub(super) fn retarget_timing(
    duration: Duration,
    displacement: f64,
    velocity: f64,
) -> (Duration, Ease) {
    let seconds = duration.as_secs_f64();
    let bound = (displacement / velocity) * 2.5;
    let seconds = if velocity.abs() >= SCROLL_EPSILON && bound > 0. {
        seconds.min(bound)
    } else {
        seconds
    };
    let slope = (velocity * seconds / displacement).clamp(-1000., 1000.);
    (
        Duration::from_secs_f64(seconds).max(Duration::from_nanos(1)),
        Ease::CubicBezier(0.42, 0.42 * slope, 0.58, 1.),
    )
}

pub(super) fn keyframes(start: f32, end: f32) -> [Keyframe; 2] {
    [
        Keyframe {
            time: 0.,
            value: start.into(),
        },
        Keyframe {
            time: 1.,
            value: end.into(),
        },
    ]
}
