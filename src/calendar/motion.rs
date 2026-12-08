//! Month changes animate through the window's Motion frame phase.
use super::{CalendarSelection, dates::Month};
use crate::{direction::Direction, motion::STANDARD};
use gfx_ui::{
    build::BuildContext,
    ids::ElementId,
    motion::{
        MotionPolicy,
        binding::{NumberMotion, property::Keyframe},
    },
    var::{State, StateCell},
};
use std::{rc::Rc, time::Duration};

const DURATION: Duration = Duration::from_millis(300);

pub(super) struct MonthTransition {
    pub outgoing: Vec<Month>,
    pub selection: Rc<CalendarSelection>,
    pub direction: f32,
}

#[derive(Clone)]
pub(super) struct MonthMotion {
    pub progress: StateCell<f32>,
    pub transition: State<Option<Rc<MonthTransition>>>,
    policy: StateCell<MotionPolicy>,
    track: NumberMotion,
}

impl MonthMotion {
    pub fn new(ctx: &mut BuildContext, owner: ElementId) -> Self {
        let progress = StateCell::new(1.0);
        let transition = State::new(None);
        let sampled = progress.clone();
        let completed = progress.clone();
        let outgoing = transition.clone();
        let (id, track) = ctx
            .motion_manager
            .binding(owner, DURATION)
            .property(keyframes(), move |sample| {
                sampled.set_if_changed(sample);
            })
            .on_complete(move || {
                if completed.get_val() >= 1.0 && outgoing.get_ref().is_some() {
                    outgoing.set(None);
                }
            })
            .build_with_trigger();
        ctx.motion_manager.pause_animation(id);
        Self {
            progress,
            transition,
            policy: StateCell::new(MotionPolicy::Instant),
            track,
        }
    }

    pub fn set_policy(&self, policy: MotionPolicy) {
        self.policy.set_if_changed(policy);
        if policy.duration().is_none() {
            self.cancel();
        }
    }

    pub fn cancel(&self) {
        self.track.cancel();
        if self.transition.get_ref().is_some() {
            self.transition.set(None);
        }
        self.progress.set_if_changed(1.0);
    }

    pub fn start(
        &self,
        previous: &[Month],
        next: &[Month],
        selection: &CalendarSelection,
        day_focused: bool,
        direction: Direction,
    ) {
        if day_focused
            || previous.len() != next.len()
            || self.policy.get_val().duration().is_none()
            || self.transition.get_ref().is_some()
        {
            return;
        }
        let (Some(before), Some(after)) = (
            previous.first().and_then(|month| month.date),
            next.first().and_then(|month| month.date),
        ) else {
            return;
        };
        if before == after
            || !self
                .track
                .animate(STANDARD, DURATION, Duration::ZERO, keyframes())
        {
            return;
        }
        let order = if after > before { 1.0 } else { -1.0 };
        let direction = if direction == Direction::Rtl {
            -order
        } else {
            order
        };
        self.progress.set_if_changed(0.0);
        self.transition.set(Some(Rc::new(MonthTransition {
            outgoing: previous.to_vec(),
            selection: Rc::new(selection.clone()),
            direction,
        })));
    }
}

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
