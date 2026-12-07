//! Scrollbar presses retain their original part across pointer moves. Motion owns repeat playback.
use super::{Drag, THICKNESS};
use crate::scroll_area::bar::Data;
use gfx_ui::{
    build::{BuildContext, FrameCallbackTrigger},
    errors::FrameErrorReporter,
    ids::ElementId,
    input::MouseButton,
    interaction::PointerObserver,
    motion::{
        Ease,
        binding::{NumberMotion, property::Keyframe},
    },
};
use std::{cell::Cell, rc::Rc, time::Duration};

const HOLD_DELAY: Duration = Duration::from_millis(250);
const REPEAT_STEPS_PER_SECOND: f64 = 20.;
const SCROLL_EPSILON: f64 = 0.01;

// Chromium's pixel-scroll curve uses 200 ms up to 120 px, then decreases
// linearly to 100 ms at 480 px. gfx_motion samples the authored easing.
fn step_duration(distance: f64) -> Duration {
    let fraction = ((distance - 120.0) / 360.0).clamp(0.0, 1.0);
    Duration::from_secs_f64(0.2 - fraction * 0.1)
}

fn step_timing(displacement: f64, velocity: f64) -> (Duration, Ease) {
    let duration = step_duration(displacement.abs());
    let seconds = duration.as_secs_f64();
    let bound = if velocity.abs() >= SCROLL_EPSILON {
        (displacement / velocity) * 2.5
    } else {
        seconds
    };
    // Limit same-direction retargets near their endpoint. A reverse step keeps
    // its signed tangent, so the curve can continue moving before it turns.
    let seconds = if bound > 0.0 {
        seconds.min(bound)
    } else {
        seconds
    };
    let slope = (velocity * seconds / displacement).clamp(-1000.0, 1000.0);
    (
        Duration::from_secs_f64(seconds).max(Duration::from_nanos(1)),
        Ease::CubicBezier(0.42, 0.42 * slope, 0.58, 1.0),
    )
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    BeforeButton,
    AfterButton,
    BeforeTrack,
    AfterTrack,
}

impl Part {
    fn is_track(self) -> bool {
        matches!(self, Self::BeforeTrack | Self::AfterTrack)
    }

    fn direction(self) -> f32 {
        match self {
            Self::BeforeButton | Self::BeforeTrack => -1.,
            Self::AfterButton | Self::AfterTrack => 1.,
        }
    }

    fn step(self, viewport: f32) -> f32 {
        let distance = match self {
            Self::BeforeButton | Self::AfterButton => 40.,
            Self::BeforeTrack | Self::AfterTrack => viewport * 0.875,
        };
        distance * self.direction()
    }
}

#[derive(Clone, Copy, Default)]
pub(in crate::scroll_area::bar) struct Rail {
    pub span: f32,
    pub cross: f32,
    pub origin: f32,
    pub extent: f32,
    pub travel: f32,
    pub maximum: f32,
    pub viewport: f32,
    pub rtl: bool,
}

impl Rail {
    fn part(self, point: f32, offset: f32) -> Option<Part> {
        if !(0.0..=self.span).contains(&point) {
            return None;
        }
        let button = THICKNESS.min(self.span / 2.);
        if point < button {
            return Some(Part::BeforeButton);
        }
        if point >= self.span - button {
            return Some(Part::AfterButton);
        }
        let delta = if self.maximum > 0. {
            offset / self.maximum * self.travel
        } else {
            0.
        };
        let start = self.origin + delta;
        if point < start {
            Some(Part::BeforeTrack)
        } else if point > start + self.extent {
            Some(Part::AfterTrack)
        } else {
            None
        }
    }

    fn target(self, part: Part, point: f32) -> Option<f32> {
        let edge = match part {
            Part::BeforeButton => return Some(self.clamp_offset(-f64::from(self.maximum))),
            Part::AfterButton => return Some(self.clamp_offset(f64::from(self.maximum))),
            Part::BeforeTrack => self.origin,
            Part::AfterTrack => self.origin + self.extent,
        };
        self.offset_at(point, edge)
    }

    fn offset_at(self, point: f32, anchor: f32) -> Option<f32> {
        if self.travel <= 0. {
            return None;
        }
        // Use the painted thumb edge and untransformed origin so repeated layout cannot
        // move the target with the thumb. The fraction is a signed CSS scroll coordinate.
        let target = (f64::from(point) - f64::from(anchor)) / f64::from(self.travel)
            * f64::from(self.maximum);
        Some(self.clamp_offset(target))
    }

    pub(super) fn clamp_offset(self, value: f64) -> f32 {
        let range = f64::from(self.maximum);
        let offset = if self.rtl {
            value.clamp(-range, 0.0)
        } else {
            value.clamp(0.0, range)
        };
        offset as f32
    }
}

#[derive(Clone, Copy)]
enum Pointer {
    RailAxis(f32),
    Window((f32, f32)),
    Outside,
}

#[derive(Clone, Copy)]
struct Press {
    part: Part,
    pointer: Pointer,
    speed: f64,
    ready: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Playback {
    Step(f32),
    Repeat(f32),
}

pub(in crate::scroll_area::bar) struct Hold {
    rail: Cell<Rail>,
    press: Cell<Option<Press>>,
    playback: Cell<Option<Playback>>,
    delay: FrameCallbackTrigger,
    moves: PointerObserver,
    motion: NumberMotion,
    errors: FrameErrorReporter,
}

impl Hold {
    pub fn new(ctx: &mut BuildContext, owner: ElementId, data: &Rc<Data>) -> anyhow::Result<Self> {
        let weak = Rc::downgrade(data);
        let delay = ctx.frame_callback(owner, move || {
            if let Some(data) = weak.upgrade()
                && let Some(hold) = data.thin_hold.get()
                && let Some(mut press) = hold.press.get()
            {
                press.ready = true;
                hold.press.set(Some(press));
                hold.refresh(&data)?;
            }
            Ok(())
        })?;
        let weak = Rc::downgrade(data);
        let moves = ctx.pointer_observer(owner, move |event| {
            if let Some(data) = weak.upgrade()
                && let Some(hold) = data.thin_hold.get()
            {
                if event.buttons.contains(&MouseButton::Left) {
                    hold.move_pointer(&data, event.is_within(owner).then_some(event.position))?;
                } else {
                    hold.release();
                }
            }
            Ok(())
        })?;
        let weak = Rc::downgrade(data);
        let completion = weak.clone();
        let (id, motion) = ctx
            .motion_manager
            .binding(owner, Duration::ZERO)
            .property(keyframes(0., 0.), move |offset| {
                if let Some(data) = weak.upgrade()
                    && let Some(hold) = data.thin_hold.get()
                    && hold.playback.get().is_some()
                {
                    match data.set_raw_offset(offset) {
                        Ok(()) => hold.errors.clear(),
                        Err(error) => hold.errors.report(error),
                    }
                }
            })
            .on_complete(move || {
                if let Some(data) = completion.upgrade()
                    && let Some(hold) = data.thin_hold.get()
                {
                    hold.playback.set(None);
                }
            })
            .build_with_velocity_trigger();
        ctx.motion_manager.pause_animation(id);
        Ok(Self {
            rail: Cell::default(),
            press: Cell::default(),
            playback: Cell::default(),
            delay,
            moves,
            motion,
            errors: ctx.error_reporter(),
        })
    }

    pub fn measure(&self, data: &Data, rail: Rail) -> anyhow::Result<()> {
        self.rail.set(rail);
        self.refresh(data)
    }

    pub fn rail(&self) -> Rail {
        self.rail.get()
    }

    /// Returns the anchor for a captured thumb drag, including a jump that grabs its center.
    pub fn press(&self, data: &Data, point: f32, jump: bool) -> anyhow::Result<Option<Drag>> {
        self.release();
        let rail = self.rail.get();
        let Some(offset) = data.offset()? else {
            self.stop_motion();
            return Ok(None);
        };
        let Some(part) = rail.part(point, offset) else {
            self.stop_motion();
            return Ok(Some(Drag::new(rail, point, offset, offset)));
        };
        if jump && part.is_track() {
            self.stop_motion();
            let target = rail
                .offset_at(point, rail.origin + rail.extent / 2.)
                .unwrap_or(offset);
            data.set_raw_offset(target)?;
            return Ok(Some(Drag::new(rail, point, target, offset)));
        }
        let step = f64::from(part.step(rail.viewport));
        // Accumulate at the previous destination and restart from the visible
        // offset and velocity of the last committed Motion sample.
        let playback = self.playback.get();
        let base = match playback {
            Some(Playback::Step(target)) => target,
            _ => offset,
        };
        let target = rail.clamp_offset(f64::from(base) + step);
        if playback != Some(Playback::Step(target)) {
            let displacement = f64::from(target) - f64::from(offset);
            if displacement.abs() < SCROLL_EPSILON {
                self.stop_motion();
                data.set_raw_offset(target)?;
            } else {
                let velocity = if matches!(playback, Some(Playback::Step(_))) {
                    self.motion.velocity().unwrap_or(0.0)
                } else {
                    0.0
                };
                let (duration, easing) = step_timing(displacement, velocity);
                if self
                    .motion
                    .animate(easing, duration, Duration::ZERO, keyframes(offset, target))
                {
                    self.playback.set(Some(Playback::Step(target)));
                }
            }
        }
        self.press.set(Some(Press {
            part,
            pointer: Pointer::RailAxis(point),
            speed: step.abs() * REPEAT_STEPS_PER_SECOND,
            ready: false,
        }));
        // The press modifier remains authoritative even when Shift is released
        // before the pointer. A shifted arrow has an initial step only.
        if !jump {
            self.moves.set_enabled(true);
            self.delay.request_after(HOLD_DELAY);
        }
        Ok(None)
    }

    pub fn move_pointer(&self, data: &Data, position: Option<(f32, f32)>) -> anyhow::Result<()> {
        if let Some(mut press) = self.press.get() {
            press.pointer = position.map_or(Pointer::Outside, Pointer::Window);
            self.press.set(Some(press));
            self.refresh(data)?;
        }
        Ok(())
    }

    pub fn release(&self) {
        if self.press.take().is_some() {
            self.delay.cancel();
            self.moves.set_enabled(false);
            self.pause_repeat();
        }
    }

    pub fn cancel(&self) {
        self.release();
        self.stop_motion();
    }

    fn stop_motion(&self) {
        if self.playback.take().is_some() {
            self.motion.cancel();
        }
        self.errors.clear();
    }

    fn pause_repeat(&self) {
        if matches!(self.playback.get(), Some(Playback::Repeat(_))) {
            self.stop_motion();
        }
    }

    fn refresh(&self, data: &Data) -> anyhow::Result<()> {
        let Some(press) = self.press.get().filter(|p| p.ready && p.speed > 0.) else {
            return Ok(());
        };
        let rail = self.rail.get();
        let Some(point) = self.axis_point(data, press.pointer, rail.cross) else {
            self.pause_repeat();
            return Ok(());
        };
        let Some(offset) = data.offset()? else {
            self.cancel();
            return Ok(());
        };
        let target = rail.target(press.part, point).filter(|&target| {
            rail.part(point, offset) == Some(press.part)
                && (f64::from(target) - f64::from(offset)) * f64::from(press.part.direction()) > 0.
        });
        let Some(target) = target else {
            self.pause_repeat();
            return Ok(());
        };
        if self.playback.get() != Some(Playback::Repeat(target)) {
            let seconds = (f64::from(target) - f64::from(offset)).abs() / press.speed;
            let duration = Duration::try_from_secs_f64(seconds)?.max(Duration::from_nanos(1));
            if self.motion.animate(
                Ease::Linear,
                duration,
                Duration::ZERO,
                keyframes(offset, target),
            ) {
                self.playback.set(Some(Playback::Repeat(target)));
            }
        }
        Ok(())
    }

    fn axis_point(&self, data: &Data, pointer: Pointer, cross: f32) -> Option<f32> {
        match pointer {
            Pointer::RailAxis(point) => Some(point),
            Pointer::Outside => None,
            Pointer::Window((x, y)) => {
                let local = data.point(x, y);
                (0.0..=f64::from(cross))
                    .contains(&local.across)
                    .then_some(local.along as f32)
            }
        }
    }
}

fn keyframes(start: f32, end: f32) -> [Keyframe; 2] {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn track_repeats_stop_at_the_matching_thumb_edge_in_signed_coordinates() {
        let rail = Rail {
            span: 100.,
            origin: 10.,
            extent: 20.,
            travel: 60.,
            maximum: 600.,
            ..Rail::default()
        };
        assert!(rail.part(55., 0.) == Some(Part::AfterTrack));
        assert_eq!(rail.target(Part::AfterTrack, 55.), Some(250.));
        assert!(rail.part(55., 250.).is_none());
        assert!(rail.part(55., 600.) == Some(Part::BeforeTrack));
        assert_eq!(rail.target(Part::BeforeTrack, 55.), Some(450.));
        let rtl = Rail {
            rtl: true,
            origin: 70.,
            ..rail
        };
        assert_eq!(rtl.target(Part::BeforeTrack, 30.), Some(-400.));
        assert!(rtl.part(30., -400.).is_none());
        assert_eq!(rtl.target(Part::BeforeButton, 5.), Some(-600.));
        assert_eq!(rtl.target(Part::AfterButton, 95.), Some(0.));
    }

    #[test]
    fn shift_jump_uses_the_thumb_center_and_respects_signed_scroll_bounds() {
        let rail = Rail {
            span: 100.,
            origin: 10.,
            extent: 20.,
            travel: 60.,
            maximum: 600.,
            ..Rail::default()
        };
        assert_eq!(
            rail.offset_at(55., rail.origin + rail.extent / 2.),
            Some(350.)
        );
        assert_eq!(rail.offset_at(5., 20.), Some(0.));
        assert_eq!(rail.offset_at(95., 20.), Some(600.));
        let rtl = Rail {
            rtl: true,
            origin: 70.,
            ..rail
        };
        assert_eq!(rtl.offset_at(35., 80.), Some(-450.));
        assert_eq!(rtl.offset_at(95., 80.), Some(0.));
        assert_eq!(rtl.offset_at(5., 80.), Some(-600.));
        assert_eq!(Rail { travel: 0., ..rail }.offset_at(55., 20.), None);
    }

    #[test]
    fn step_duration_uses_the_browser_distance_ramp() {
        assert_eq!(step_duration(40.), Duration::from_millis(200));
        assert_eq!(step_duration(300.), Duration::from_millis(150));
        assert_eq!(step_duration(1000.), Duration::from_millis(100));
    }

    #[test]
    fn rapid_step_bounds_forward_duration_and_keeps_the_signed_reverse_tangent() {
        let (time, ease) = step_timing(5.0, 500.0);
        assert_eq!(time, Duration::from_millis(25));
        assert!((ease.cubic_bezier_slope(0.0).unwrap().unwrap() - 2.5).abs() < 1e-12);
        let (time, ease) = step_timing(-5.0, 500.0);
        assert_eq!(time, Duration::from_millis(200));
        assert!((ease.cubic_bezier_slope(0.0).unwrap().unwrap() + 20.0).abs() < 1e-12);
        assert!(ease.sample(0.05).unwrap() < 0.0);
    }
}
