//! Select uses the same source phase cycle for its Popup and scroll arrows.
use crate::data::Attributes;
use gfx_ui::{
    build::{BuildContext, FrameCallbackTrigger},
    ids::ElementId,
    var::StateCell,
};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Resting,
    Starting,
    Ending,
    Held,
}

/// The Popup's styling phase. An explicitly held exit remains in the ending phase.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectPopupTransition {
    #[default]
    Idle,
    Starting,
    Ending,
}

impl SelectPopupTransition {
    pub(super) fn apply(self, attributes: Attributes) -> Attributes {
        match self {
            Self::Idle => attributes,
            Self::Starting => attributes.with("starting-style", ""),
            Self::Ending => attributes.with("ending-style", ""),
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Status {
    active: bool,
    phase: Phase,
}

impl Status {
    pub(super) fn active(self) -> bool {
        self.active
    }

    pub(super) fn mounted(self) -> bool {
        self.active || matches!(self.phase, Phase::Ending | Phase::Held)
    }

    pub(super) fn held(self) -> bool {
        self.phase == Phase::Held
    }

    pub(super) fn source_phase(self) -> SelectPopupTransition {
        match self.phase {
            Phase::Resting => SelectPopupTransition::Idle,
            Phase::Starting => SelectPopupTransition::Starting,
            Phase::Ending | Phase::Held => SelectPopupTransition::Ending,
        }
    }

    pub(super) fn apply_phase(self, attributes: Attributes) -> Attributes {
        self.source_phase().apply(attributes)
    }
}

pub(super) enum ExitCompletion {
    Motion,
    NextFrame,
}

#[derive(Clone)]
pub(super) struct Transition {
    status: StateCell<Status>,
    clear: FrameCallbackTrigger,
}

impl Transition {
    pub(super) fn new(
        ctx: &mut BuildContext,
        owner: ElementId,
        exit: ExitCompletion,
    ) -> anyhow::Result<Self> {
        let status = StateCell::new(Status::default());
        let current = status.clone();
        let clear = ctx.frame_callback(owner, move || {
            let active = current.get_val().active;
            if active || matches!(exit, ExitCompletion::NextFrame) {
                current.set_if_changed(Status {
                    active,
                    phase: Phase::Resting,
                });
            }
            Ok(())
        })?;
        Ok(Self { status, clear })
    }

    pub(super) fn status(&self) -> StateCell<Status> {
        self.status.clone()
    }

    pub(super) fn initialize(&self, active: bool) {
        self.status.set_if_changed(Status {
            active,
            phase: Phase::Resting,
        });
    }

    pub(super) fn observe(&self, active: bool, mounted: bool) {
        let old = self.status.get_val();
        if old.active == active {
            return;
        }
        self.clear.cancel();
        let phase = if active {
            // A still-mounted part carries its exit marker into the first reactivated frame.
            if matches!(old.phase, Phase::Ending | Phase::Held) {
                Phase::Ending
            } else {
                Phase::Starting
            }
        } else if mounted {
            Phase::Ending
        } else {
            Phase::Resting
        };
        self.status.set(Status { active, phase });
    }

    pub(super) fn presented(&self) {
        if self.status.get_val().phase != Phase::Resting {
            self.clear.request();
        }
    }

    pub(super) fn finish_exit(&self) {
        let status = self.status.get_val();
        if !status.active && status.mounted() {
            self.reset();
        }
    }

    pub(super) fn hold_exit(&self) {
        let status = self.status.get_val();
        if !status.active && status.phase == Phase::Ending {
            self.status.set(Status {
                active: false,
                phase: Phase::Held,
            });
        }
    }

    pub(super) fn reset(&self) {
        self.clear.cancel();
        self.status.set_if_changed(Status::default());
    }
}
