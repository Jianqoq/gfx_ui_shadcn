//! Source enter/exit keyframes driven by one native popup-owned Motion binding.
use super::super::model::PopupExit;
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
use std::{cell::Cell, rc::Rc, time::Duration};

const DURATION: Duration = Duration::from_millis(100);

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum Phase {
    #[default]
    Hidden,
    Entering,
    Open,
    Exiting,
    Held,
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

fn settled(open: bool, exit: PopupExit, was_visible: bool) -> Frame {
    let phase = if open {
        Phase::Open
    } else if exit == PopupExit::Retain && was_visible {
        // Source CSS restores its underlying (opaque) paint when the exit
        // finishes. A consumer-managed closed popup stays at that paint
        // until the client actually invokes unmount.
        Phase::Held
    } else {
        return Frame::default();
    };
    Frame { phase, opacity: 1. }
}

pub(super) struct PopupMotion {
    frame: StateCell<Frame>,
    driver: NumberMotion,
    exit: Rc<Cell<PopupExit>>,
}

impl PopupMotion {
    pub fn new(ctx: &mut BuildContext, owner: ElementId) -> Rc<Self> {
        let frame = StateCell::new(Frame::default());
        let samples = frame.clone();
        let completed = frame.clone();
        let exit = Rc::new(Cell::new(PopupExit::Automatic));
        let completion_exit = exit.clone();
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
                    Phase::Entering if frame.opacity == 1. => {
                        completed.set(settled(true, completion_exit.get(), true));
                    }
                    Phase::Exiting if frame.opacity == 0. => {
                        completed.set(settled(false, completion_exit.get(), true));
                    }
                    _ => {}
                }
            })
            .build_with_trigger();
        ctx.motion_manager.pause_animation(id);
        Rc::new(Self {
            frame,
            driver,
            exit,
        })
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
        exit: &StateCell<PopupExit>,
    ) {
        let (open, policy, exit) = (open.clone(), policy.clone(), exit.clone());
        let requested = bindings.cell(
            [open.dependency(), policy.dependency(), exit.dependency()],
            move || (open.get_val(), policy.get_val(), exit.get_val()),
        );
        let playback = self.clone();
        bindings.watch(requested.as_state(), move |(open, policy, exit)| {
            playback.sync(open, policy, exit);
        });
    }

    fn sync(&self, open: bool, policy: MotionPolicy, exit: PopupExit) {
        self.exit.set(exit);
        let current = self.frame.get_val();
        if policy == MotionPolicy::Instant
            || !open
                && (exit == PopupExit::Released
                    || current.phase == Phase::Held && exit != PopupExit::Retain)
        {
            if matches!(current.phase, Phase::Entering | Phase::Exiting) {
                self.driver.cancel();
            }
            self.frame
                .set_if_changed(settled(open, exit, current.visible()));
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
            self.frame
                .set_if_changed(settled(open, exit, current.visible()));
        }
    }
}
