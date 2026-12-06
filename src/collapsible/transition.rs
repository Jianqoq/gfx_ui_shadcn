//! Source phase and mounted cycle, advanced at the Core's existing frame boundary.
use super::attributes::Phase;
use gfx_ui::build::FrameCallbackTrigger;
use std::cell::{Cell, OnceCell};

#[derive(Clone, Copy, Default)]
struct Cycle {
    initialized: bool,
    open: bool,
    mounted: bool,
    phase: Phase,
}

#[derive(Default)]
pub(super) struct Transition {
    cycle: Cell<Cycle>,
    frame: OnceCell<FrameCallbackTrigger>,
}

impl Transition {
    pub(super) fn attach(&self, frame: FrameCallbackTrigger) {
        let _ = self.frame.set(frame);
    }

    pub(super) fn initialize(&self, open: bool) {
        if !self.cycle.get().initialized {
            self.cycle.set(Cycle {
                initialized: true,
                open,
                mounted: open,
                phase: Phase::Resting,
            });
        }
    }

    pub(super) fn observe(&self, open: bool) -> (Phase, bool) {
        let mut cycle = self.cycle.get();
        if cycle.open != open {
            cycle.open = open;
            cycle.initialized = true;
            if open {
                cycle.mounted = true;
                cycle.phase = Phase::Starting;
            }
            self.cycle.set(cycle);
            if let Some(frame) = self.frame.get() {
                // Invalidate a reservation copied by the current frame before queueing its replacement.
                frame.cancel();
                frame.request();
            }
        }
        (cycle.phase, cycle.mounted)
    }

    pub(super) fn advance_frame(&self) {
        let mut cycle = self.cycle.get();
        cycle.phase = if !cycle.open && cycle.mounted {
            Phase::Ending
        } else {
            Phase::Resting
        };
        self.cycle.set(cycle);
    }

    pub(super) fn finish_closed_panel(&self) -> bool {
        let mut cycle = self.cycle.get();
        if cycle.open || !cycle.mounted {
            return false;
        }
        cycle.mounted = false;
        cycle.phase = Phase::Resting;
        self.cycle.set(cycle);
        self.cancel_frame();
        true
    }

    pub(super) fn cancel_frame(&self) {
        if let Some(frame) = self.frame.get() {
            frame.cancel();
        }
    }
}
