//! Source enter/exit keyframes driven by one native popup-owned Motion binding.
use crate::{
    anchored::{Placement, Side},
    bindings::Bindings,
    direction::Direction,
    motion::CSS_EASE,
};
use gfx_ui::{
    build::BuildContext,
    ids::ElementId,
    lib::peniko::kurbo::Affine,
    motion::{
        MotionPolicy,
        binding::{NumberMotion, property::Keyframe},
    },
    var::StateCell,
};
use std::{rc::Rc, time::Duration};

const DURATION: Duration = Duration::from_millis(100);

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum Phase {
    #[default]
    Hidden,
    Entering,
    Open,
    Exiting,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Frame {
    pub phase: Phase,
    pub opacity: f32,
}

impl Frame {
    pub fn visible(self) -> bool {
        self.phase != Phase::Hidden
    }

    pub fn transform(self, placement: Placement, requested: Side, direction: Direction) -> Affine {
        let fade = 1. - f64::from(self.opacity);
        let offset = match (self.phase, placement.rendered_side(requested, direction)) {
            (Phase::Entering, Side::Top) => (0., 8. * fade),
            (Phase::Entering, Side::Bottom) => (0., -8. * fade),
            (Phase::Entering, Side::Left | Side::InlineStart) => (8. * fade, 0.),
            (Phase::Entering, Side::Right | Side::InlineEnd) => (-8. * fade, 0.),
            _ => (0., 0.),
        };
        Affine::translate((offset.0 + placement.origin.0, offset.1 + placement.origin.1))
            * Affine::scale(1. - 0.05 * fade)
            * Affine::translate((-placement.origin.0, -placement.origin.1))
    }
}

fn settled(open: bool) -> Frame {
    if open {
        Frame {
            phase: Phase::Open,
            opacity: 1.,
        }
    } else {
        Frame::default()
    }
}

pub(super) struct PopupMotion {
    frame: StateCell<Frame>,
    driver: NumberMotion,
}

impl PopupMotion {
    pub fn new(ctx: &mut BuildContext, owner: ElementId) -> Rc<Self> {
        let frame = StateCell::new(Frame::default());
        let samples = frame.clone();
        let completed = frame.clone();
        let (id, driver) = ctx
            .motion_manager
            .binding(owner, DURATION)
            .property(
                [
                    Keyframe {
                        time: 0.,
                        value: 0.0.into(),
                    },
                    Keyframe {
                        time: 1.,
                        value: 1.0.into(),
                    },
                ],
                move |opacity: f32| {
                    let mut frame = samples.get_val();
                    if matches!(frame.phase, Phase::Entering | Phase::Exiting) {
                        frame.opacity = opacity;
                        samples.set_if_changed(frame);
                    }
                },
            )
            .on_complete(move || {
                // Restart and cancel commands replace the old track. A reactive reopen
                // during publication can already have installed the next initial frame.
                let frame = completed.get_val();
                match frame.phase {
                    Phase::Entering if frame.opacity == 1. => completed.set(settled(true)),
                    Phase::Exiting if frame.opacity == 0. => completed.set(settled(false)),
                    _ => {}
                }
            })
            .build_with_trigger();
        ctx.motion_manager.pause_animation(id);
        Rc::new(Self { frame, driver })
    }

    pub fn frame(&self) -> StateCell<Frame> {
        self.frame.clone()
    }

    pub fn reset(&self) {
        self.driver.cancel();
        self.frame.set_if_changed(Frame::default());
    }

    pub fn bind(
        self: &Rc<Self>,
        bindings: &Bindings,
        open: &StateCell<bool>,
        policy: &StateCell<MotionPolicy>,
    ) {
        let (open, policy) = (open.clone(), policy.clone());
        let requested = bindings.cell([open.dependency(), policy.dependency()], move || {
            (open.get_val(), policy.get_val())
        });
        let playback = self.clone();
        bindings.watch(requested.as_state(), move |(open, policy)| {
            playback.sync(open, policy)
        });
    }

    fn sync(&self, open: bool, policy: MotionPolicy) {
        let current = self.frame.get_val();
        if policy == MotionPolicy::Instant {
            if matches!(current.phase, Phase::Entering | Phase::Exiting) {
                self.driver.cancel();
            }
            self.frame.set_if_changed(settled(open));
            return;
        }
        let already_requested = matches!(current.phase, Phase::Entering | Phase::Open) == open;
        if already_requested {
            return;
        }
        // CSS animate-in/-out each starts its own authored keyframes, including a reopen
        // during exit. Translation belongs to the enter keyframes only.
        let (phase, from, to) = if open {
            (Phase::Entering, 0.0_f32, 1.0_f32)
        } else {
            (Phase::Exiting, 1.0, 0.0)
        };
        if self.driver.animate(
            CSS_EASE,
            DURATION,
            Duration::ZERO,
            [
                Keyframe {
                    time: 0.,
                    value: from.into(),
                },
                Keyframe {
                    time: 1.,
                    value: to.into(),
                },
            ],
        ) {
            self.frame.set(Frame {
                phase,
                opacity: from,
            });
        } else {
            self.frame.set_if_changed(settled(open));
        }
    }
}
