//! Author Embla's fixed-step responses as finite Motion keyframes.
use super::{CarouselOptions, geometry::Geometry};
use gfx_ui::motion::binding::property::Keyframe;
use std::time::{Duration, Instant};

const SAMPLE_RATE: f64 = 60.0;
pub(super) const BASE_FRICTION: f64 = 0.68;
const SETTLE_DISTANCE: f64 = 0.001;

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Sample {
    pub position: f64,
    pub velocity: f64,
}

#[derive(Clone, Copy)]
pub(super) struct Response {
    pub target: f64,
    pub duration: f64,
    pub friction: f64,
    pub dragging: bool,
}

pub(super) struct Path {
    pub duration: Duration,
    pub position: Vec<Keyframe>,
    pub velocity: Vec<Keyframe>,
    pub end: f64,
}

impl Path {
    pub fn author(start: Sample, mut response: Response, geometry: &Geometry) -> Self {
        let mut sample = start;
        let mut frames = vec![sample];
        for _ in 0..4096 {
            if !geometry.looping {
                resist(&mut response, sample.position, geometry);
            }
            let remaining = response.target - sample.position;
            if remaining.abs() < SETTLE_DISTANCE && sample.velocity.abs() < SETTLE_DISTANCE {
                break;
            }
            if response.duration == 0.0 {
                break;
            }
            sample.velocity = (sample.velocity + remaining / response.duration) * response.friction;
            sample.position += sample.velocity;
            frames.push(sample);
        }
        let end = if !geometry.looping && !response.dragging {
            geometry.constrain(response.target)
        } else {
            response.target
        };
        frames.push(Sample {
            position: end,
            velocity: 0.0,
        });
        let count = (frames.len() - 1) as f64;
        let (position, velocity) = frames
            .into_iter()
            .enumerate()
            .map(|(i, sample)| {
                let time = i as f64 / count;
                (
                    Keyframe {
                        time,
                        value: (sample.position as f32).into(),
                    },
                    Keyframe {
                        time,
                        value: (sample.velocity as f32).into(),
                    },
                )
            })
            .unzip();
        Self {
            duration: Duration::from_secs_f64(count / SAMPLE_RATE),
            position,
            velocity,
            end,
        }
    }
}

fn resist(response: &mut Response, position: f64, geometry: &Geometry) {
    let outside = |value| value < geometry.min || value > geometry.max;
    if !outside(position) || !outside(response.target) {
        return;
    }
    let edge = if position < geometry.min {
        geometry.min
    } else {
        geometry.max
    };
    let distance = (edge - position).abs();
    let displacement = response.target - position;
    let friction = (distance / (geometry.measurement.track * 0.5)).clamp(0.1, 0.99);
    response.target -= displacement * friction;
    if !response.dragging && displacement.abs() < geometry.measurement.track * 0.1 {
        response.target = geometry.constrain(response.target);
        response.duration = 25.0;
        response.friction = BASE_FRICTION;
    }
}

#[derive(Clone, Copy)]
enum DragAxis {
    Mouse,
    UndecidedTouch(f64),
    Touch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DragUpdate {
    Moved,
    StationaryTouch,
    CrossAxisTouch,
}

#[derive(Clone, Copy)]
pub(super) struct Drag {
    origin: f64,
    axis: DragAxis,
    start: (f64, Instant),
    last: (f64, Instant),
    pub target: f64,
}
impl Drag {
    pub fn new((point, cross): (f64, f64), position: f64, now: Instant, touch: bool) -> Self {
        Self {
            origin: point,
            axis: if touch {
                DragAxis::UndecidedTouch(cross)
            } else {
                DragAxis::Mouse
            },
            start: (point, now),
            last: (point, now),
            target: position,
        }
    }

    pub fn update(&mut self, (point, cross): (f64, f64), sign: f64, now: Instant) -> DragUpdate {
        const MAX_HISTORY: Duration = Duration::from_millis(170);
        if let DragAxis::UndecidedTouch(cross_origin) = self.axis {
            let main_distance = (point - self.origin).abs();
            let cross_distance = (cross - cross_origin).abs();
            // Win32 can promote a mouse move at exactly the touch-down position.
            if main_distance == 0.0 && cross_distance == 0.0 {
                return DragUpdate::StationaryTouch;
            }
            if main_distance <= cross_distance {
                return DragUpdate::CrossAxisTouch;
            }
            self.axis = DragAxis::Touch;
        }
        self.target += (point - self.last.0) * sign;
        self.last = (point, now);
        if now.saturating_duration_since(self.start.1) > MAX_HISTORY {
            self.start = self.last;
        }
        DragUpdate::Moved
    }

    pub fn moved(&self, threshold: f64) -> bool {
        (self.last.0 - self.origin).abs() > threshold
    }
    pub fn force(&self, now: Instant, options: CarouselOptions, sign: f64) -> f64 {
        let elapsed = now.saturating_duration_since(self.start.1).as_secs_f64() * 1000.0;
        if elapsed == 0.0 || now.saturating_duration_since(self.last.1) > Duration::from_millis(170)
        {
            return 0.0;
        }
        let velocity = (self.last.0 - self.start.0) / elapsed;
        if velocity.abs() <= 0.1 {
            return 0.0;
        }
        let boost = match (matches!(self.axis, DragAxis::Mouse), options.drag_free) {
            (true, false) => 300.0,
            (true, true) => 500.0,
            (false, false) => 400.0,
            (false, true) => 600.0,
        };
        velocity * sign * boost
    }
}

pub(super) fn release(
    geometry: &Geometry,
    options: CarouselOptions,
    selected: usize,
    target: f64,
    force: f64,
) -> (usize, Response) {
    let free = options.drag_free;
    let predicted = target + force;
    let nearest = geometry.nearest(predicted);
    let bounded = !geometry.looping && predicted != geometry.constrain(predicted);
    let base = if free || bounded {
        predicted
    } else {
        geometry.target(nearest, predicted, 0)
    };
    let threshold = (geometry.measurement.track * 0.2).clamp(50.0, 225.0);
    let next = geometry.index(selected as isize - force.signum() as isize);
    let desired = if free || force.abs() < threshold {
        base
    } else if options.skip_snaps && geometry.nearest(target) != selected {
        target + (base - target) * 0.5
    } else {
        geometry.target(next, target, 0)
    };
    let allowed = desired - target;
    let factor = if force == 0.0 || allowed == 0.0 || force.abs() <= allowed.abs() {
        0.0
    } else {
        (force.abs() - allowed.abs()) / force.abs()
    };
    let index = geometry.nearest(desired);
    let desired = if free || !geometry.looping && desired != geometry.constrain(desired) {
        desired
    } else {
        geometry.target(index, desired, 0)
    };
    (
        index,
        Response {
            target: desired,
            duration: (if free { 43.0 } else { 25.0 }) - 10.0 * factor,
            friction: BASE_FRICTION + factor / 50.0,
            dragging: false,
        },
    )
}
