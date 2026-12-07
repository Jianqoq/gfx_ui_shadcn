//! Scrollbar presses retain their original part across pointer moves. Motion owns repeat playback.
use super::{ScrollOrientation, THICKNESS};
use crate::scroll_area::bar::Data;
use gfx_ui::{
    build::{BuildContext, FrameCallbackTrigger},
    errors::FrameErrorReporter,
    ids::ElementId,
    input::MouseButton,
    interaction::{PointerButtonChange, PointerButtonObserver, PointerObserver},
    lib::peniko::kurbo::Point,
    motion::{
        Ease,
        binding::{NumberMotion, property::Keyframe},
    },
};
use std::{cell::Cell, rc::Rc, time::Duration};

const HOLD_DELAY: Duration = Duration::from_millis(250);
const REPEAT_STEPS_PER_SECOND: f64 = 20.;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    BeforeButton,
    AfterButton,
    BeforeTrack,
    AfterTrack,
}

impl Part {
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
        let (min, max) = if self.rtl {
            (-self.maximum, 0.)
        } else {
            (0., self.maximum)
        };
        let edge = match part {
            Part::BeforeButton => return Some(min),
            Part::AfterButton => return Some(max),
            Part::BeforeTrack => self.origin,
            Part::AfterTrack => self.origin + self.extent,
        };
        if self.travel <= 0. {
            return None;
        }
        // Use the painted thumb edge and untransformed origin so repeated layout cannot
        // move the target with the thumb. The fraction is a signed CSS scroll coordinate.
        let target =
            (f64::from(point) - f64::from(edge)) / f64::from(self.travel) * f64::from(self.maximum);
        Some(target.clamp(f64::from(min), f64::from(max)) as f32)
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

pub(in crate::scroll_area::bar) struct Hold {
    rail: Cell<Rail>,
    press: Cell<Option<Press>>,
    target: Cell<Option<f32>>,
    delay: FrameCallbackTrigger,
    moves: PointerObserver,
    buttons: PointerButtonObserver,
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
        let buttons = ctx.pointer_button_observer(owner, move |event| {
            if matches!(
                event.change,
                PointerButtonChange::Released {
                    button: MouseButton::Left,
                    ..
                } | PointerButtonChange::Cancelled {
                    button: None | Some(MouseButton::Left)
                }
            ) && let Some(data) = weak.upgrade()
                && let Some(hold) = data.thin_hold.get()
            {
                hold.release();
            }
            Ok(())
        })?;
        let weak = Rc::downgrade(data);
        let (id, motion) = ctx
            .motion_manager
            .binding(owner, Duration::ZERO)
            .property(keyframes(0., 0.), move |offset| {
                if let Some(data) = weak.upgrade()
                    && let Some(hold) = data.thin_hold.get()
                    && hold.target.get().is_some()
                {
                    match data.set_raw_offset(offset) {
                        Ok(()) => hold.errors.clear(),
                        Err(error) => hold.errors.report(error),
                    }
                }
            })
            .build_with_trigger();
        ctx.motion_manager.pause_animation(id);
        Ok(Self {
            rail: Cell::default(),
            press: Cell::default(),
            target: Cell::default(),
            delay,
            moves,
            buttons,
            motion,
            errors: ctx.error_reporter(),
        })
    }

    pub fn measure(&self, data: &Data, rail: Rail) -> anyhow::Result<()> {
        self.rail.set(rail);
        self.refresh(data)
    }

    pub fn is_pressed(&self) -> bool {
        self.press.get().is_some()
    }

    pub fn press(&self, data: &Data, point: f32) -> anyhow::Result<bool> {
        self.release();
        let rail = self.rail.get();
        let Some(offset) = data.offset()? else {
            return Ok(false);
        };
        let Some(part) = rail.part(point, offset) else {
            return Ok(false);
        };
        let step = part.step(rail.viewport);
        data.set_offset(offset + step)?;
        self.press.set(Some(Press {
            part,
            pointer: Pointer::RailAxis(point),
            speed: f64::from(step.abs()) * REPEAT_STEPS_PER_SECOND,
            ready: false,
        }));
        self.moves.set_enabled(true);
        self.buttons.set_enabled(true);
        self.delay.request_after(HOLD_DELAY);
        Ok(true)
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
            self.buttons.set_enabled(false);
            self.pause();
        }
    }

    fn pause(&self) {
        if self.target.take().is_some() {
            self.motion.cancel();
            self.errors.clear();
        }
    }

    fn refresh(&self, data: &Data) -> anyhow::Result<()> {
        let Some(press) = self.press.get().filter(|p| p.ready && p.speed > 0.) else {
            return Ok(());
        };
        let rail = self.rail.get();
        let Some(point) = self.axis_point(data, press.pointer, rail.cross) else {
            self.pause();
            return Ok(());
        };
        let Some(offset) = data.offset()? else {
            self.release();
            return Ok(());
        };
        let target = rail.target(press.part, point).filter(|&target| {
            rail.part(point, offset) == Some(press.part)
                && (f64::from(target) - f64::from(offset)) * f64::from(press.part.direction()) > 0.
        });
        let Some(target) = target else {
            self.pause();
            return Ok(());
        };
        if self.target.get() != Some(target) {
            let seconds = (f64::from(target) - f64::from(offset)).abs() / press.speed;
            let duration = Duration::try_from_secs_f64(seconds)?.max(Duration::from_nanos(1));
            if self.motion.animate(
                Ease::Linear,
                duration,
                Duration::ZERO,
                keyframes(offset, target),
            ) {
                self.target.set(Some(target));
            }
        }
        Ok(())
    }

    fn axis_point(&self, data: &Data, pointer: Pointer, cross: f32) -> Option<f32> {
        match pointer {
            Pointer::RailAxis(point) => Some(point),
            Pointer::Outside => None,
            Pointer::Window((x, y)) => {
                let local = data.inverse.get() * Point::new(f64::from(x), f64::from(y));
                let (axis, other) = if data.orientation.get_val() == ScrollOrientation::Vertical {
                    (local.y, local.x)
                } else {
                    (local.x, local.y)
                };
                (0.0..=f64::from(cross))
                    .contains(&other)
                    .then_some(axis as f32)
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
}
