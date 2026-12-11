use gfx_ui::{lib::peniko::kurbo::Vec2, motion::Ease};
use std::time::Duration;

const CAPACITY: usize = 20;
const HORIZON: Duration = Duration::from_millis(100);
const MOVE_GAP: Duration = Duration::from_millis(40);
const RELEASE_GAP: Duration = Duration::from_millis(80);
const MIN_SPEED: f64 = 30.;
const MAX_SPEED: f64 = 17_000.;

#[derive(Clone, Copy, Default)]
struct Sample {
    time: Duration,
    position: Vec2,
}

/// Keep hardware-timed samples in the contact, independent of rendering or dispatch latency.
pub(crate) struct VelocitySamples {
    samples: [Sample; CAPACITY],
    next: usize,
    len: usize,
}

impl Default for VelocitySamples {
    fn default() -> Self {
        Self {
            samples: [Sample::default(); CAPACITY],
            next: 0,
            len: 0,
        }
    }
}

impl VelocitySamples {
    fn recent(&self) -> impl Iterator<Item = Sample> + '_ {
        (1..=self.len).map(|age| self.samples[(self.next + CAPACITY - age) % CAPACITY])
    }

    pub fn record(&mut self, time: Option<Duration>, position: Vec2) {
        let Some(time) = time else {
            self.len = 0;
            return;
        };
        let sample = Sample { time, position };
        let last = self.recent().next();
        if let Some(last) = last
            && time
                .checked_sub(last.time)
                .is_none_or(|gap| gap >= MOVE_GAP)
        {
            self.len = 0;
        }
        // Distinct pointer notifications can share a hardware timestamp. Keep
        // each position, including the earlier positions of peers in that frame.
        self.samples[self.next] = sample;
        self.next = (self.next + 1) % CAPACITY;
        self.len = (self.len + 1).min(CAPACITY);
    }

    pub fn release(&self, time: Option<Duration>) -> Option<Vec2> {
        let last = self.recent().next()?;
        if time?.checked_sub(last.time)? >= RELEASE_GAP {
            return None;
        }
        let recent = || self.recent().take_while(|s| last.time - s.time <= HORIZON);
        let span = (last.time - recent().last()?.time).as_secs_f64();
        if span == 0. {
            return None;
        }
        // Fit the linear and quadratic terms at the latest move, where normalized time is zero.
        // Centering the two predictors eliminates the intercept from the normal equations.
        let predictors = || {
            recent().map(|s| {
                let t = -(last.time - s.time).as_secs_f64() / span;
                (t, t * t, s.position - last.position)
            })
        };
        let (sum_t, sum_squared, count) = predictors()
            .fold((0., 0., 0_u32), |(st, sq, n), (t, q, _)| {
                (st + t, sq + q, n + 1)
            });
        let mean_t = sum_t / f64::from(count);
        let mean_squared = sum_squared / f64::from(count);
        let (mut a, mut b, mut c) = (0., 0., 0.);
        let (mut x, mut y) = (Vec2::ZERO, Vec2::ZERO);
        for (t, q, position) in predictors() {
            let t = t - mean_t;
            let q = q - mean_squared;
            a += t * t;
            b += t * q;
            c += q * q;
            x += position * t;
            y += position * q;
        }
        let determinant = a * c - b * b;
        let rate = if count >= 3 && determinant > 1e-10 * a * c {
            (x * c - y * b) / determinant
        } else {
            x / a
        } / span;
        Some(Vec2::new(
            rate.x.clamp(-MAX_SPEED, MAX_SPEED),
            rate.y.clamp(-MAX_SPEED, MAX_SPEED),
        ))
    }
}

pub(crate) struct Fling {
    pub distance: [f64; 2],
    pub duration: Duration,
    pub easing: Ease,
}

impl Fling {
    pub fn from_velocity(velocity: [f64; 2], window: (f32, f32)) -> Option<Self> {
        // Chromium's Windows desktop curve, in logical pixels at the 96 DPI reference scale.
        const DECELERATION: f64 = 2_645.664;
        let axis = usize::from(velocity[0].abs() <= velocity[1].abs());
        let speed = velocity[axis].abs();
        if speed <= MIN_SPEED || window.0 <= 0. || window.1 <= 0. {
            return None;
        }
        let bounds = [f64::from(window.0) * 3., f64::from(window.1) * 3.];
        let distance = std::array::from_fn(|i| {
            let v = velocity[i];
            (v * v / (2. * DECELERATION)).min(bounds[i]).copysign(v)
        });
        let seconds = (speed / 2300.).min(2.);
        let slope = (velocity[axis] * seconds / distance[axis]).abs();
        let control_x = 0.2_f64.min(slope.recip());
        Some(Self {
            distance,
            duration: Duration::from_secs_f64(seconds),
            easing: Ease::CubicBezier(control_x, (control_x * slope).min(1.), 0.55, 1.),
        })
    }
}

/// Consume a Motion sample before filtering out subpixel movement and the terminal sample.
pub(crate) fn step(distance: f64, progress: f64, previous: &mut f64) -> Option<f64> {
    let step = progress - *previous;
    if step <= 0. {
        return None;
    }
    *previous = progress;
    (progress < 1. && (distance * step).abs() > 0.1).then_some(step)
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn ms(value: u64) -> Duration {
        Duration::from_millis(value)
    }

    #[test]
    fn hardware_time_recovers_two_axes_and_excludes_the_up_event() {
        let mut samples = VelocitySamples::default();
        for t in [0, 8, 22, 37, 60] {
            let seconds = ms(t).as_secs_f64();
            samples.record(
                Some(ms(t)),
                Vec2::new(1000. * seconds + 2500. * seconds * seconds, -500. * seconds),
            );
        }
        let rate = samples.release(Some(ms(75))).unwrap();
        assert!((rate.x - 1300.).abs() < 1e-8);
        assert!((rate.y + 500.).abs() < 1e-8);
    }

    #[test]
    fn velocity_retains_distinct_samples_at_the_same_time_and_expires_on_stale_input() {
        let mut samples = VelocitySamples::default();
        samples.record(Some(ms(0)), Vec2::ZERO);
        samples.record(Some(ms(12)), Vec2::new(60., 0.));
        samples.record(Some(ms(12)), Vec2::new(12., 0.));
        assert!((samples.release(Some(ms(91))).unwrap().x - 3000.).abs() < 1e-8);
        assert_eq!(samples.release(Some(ms(92))), None);
        assert_eq!(samples.release(None), None);
        samples.record(Some(ms(52)), Vec2::new(52., 0.));
        assert_eq!(samples.release(Some(ms(53))), None);
        samples.record(None, Vec2::new(53., 0.));
        samples.record(Some(ms(55)), Vec2::new(55., 0.));
        assert_eq!(samples.release(Some(ms(56))), None);
    }

    #[test]
    fn fitted_history_is_bounded_and_rejects_a_reversed_timestamp() {
        let mut samples = VelocitySamples::default();
        for t in 0..60 {
            samples.record(Some(ms(t)), Vec2::new(f64::from(t as u32), 0.));
        }
        assert_eq!(samples.len, CAPACITY);
        assert!((samples.release(Some(ms(60))).unwrap().x - 1000.).abs() < 1e-8);
        samples.record(Some(ms(58)), Vec2::ZERO);
        assert_eq!(samples.release(Some(ms(61))), None);
    }

    #[test]
    fn curve_caps_screen_travel_and_duration_without_clipping_to_content() {
        let window = (540., 320.);
        let low = Fling::from_velocity([0., 1000.], window).unwrap();
        assert!((low.distance[1] - 188.988).abs() < 0.002);
        assert_eq!(low.duration.as_millis(), 434);
        let fast = Fling::from_velocity([-10_000., 17_000.], window).unwrap();
        assert_eq!(fast.distance, [-1620., 960.]);
        assert_eq!(fast.duration, Duration::from_secs(2));
        assert!(Fling::from_velocity([0., MIN_SPEED], window).is_none());
        assert!(Fling::from_velocity([1000., 0.], (0., 320.)).is_none());
    }
}
