//! Source phases follow the root's logical mount cycle and the popup's retained Motion exit.
use super::Model;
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
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(in crate::select) struct Status {
    open: bool,
    phase: Phase,
}

impl Status {
    pub(in crate::select) fn apply(self, attributes: Attributes) -> Attributes {
        let attributes = attributes.with(if self.open { "open" } else { "closed" }, "");
        match self.phase {
            Phase::Resting => attributes,
            Phase::Starting => attributes.with("starting-style", ""),
            Phase::Ending => attributes.with("ending-style", ""),
        }
    }
}

pub(super) struct Transition {
    status: StateCell<Status>,
    clear: FrameCallbackTrigger,
}

impl Transition {
    pub(super) fn new(ctx: &mut BuildContext, owner: ElementId) -> anyhow::Result<Self> {
        let status = StateCell::new(Status::default());
        let current = status.clone();
        let clear = ctx.frame_callback(owner, move || {
            if current.get_val().open {
                current.set_if_changed(Status {
                    open: true,
                    phase: Phase::Resting,
                });
            }
            Ok(())
        })?;
        Ok(Self { status, clear })
    }

    pub(super) fn initialize(&self, open: bool) {
        self.status.set_if_changed(Status {
            open,
            phase: Phase::Resting,
        });
    }

    pub(super) fn observe(&self, open: bool, has_popup: bool) {
        let old = self.status.get_val();
        if old.open == open {
            return;
        }
        self.clear.cancel();
        let phase = if open {
            // A reopened, still-mounted popup carries the exit marker into its next frame.
            if old.phase == Phase::Ending {
                Phase::Ending
            } else {
                Phase::Starting
            }
        } else if has_popup {
            Phase::Ending
        } else {
            Phase::Resting
        };
        self.status.set(Status { open, phase });
    }

    pub(super) fn reset(&self) {
        self.clear.cancel();
        self.status.set_if_changed(Status::default());
    }
}

impl<T: Clone + PartialEq + 'static> Model<T> {
    pub(in crate::select) fn popup_status(&self) -> StateCell<Status> {
        self.0.transition.status.clone()
    }

    pub(in crate::select) fn sample_popup_phase(
        &self,
        popup: ElementId,
        ready: bool,
        progress: f32,
    ) {
        if self.0.popup.get() != Some(popup) {
            return;
        }
        let transition = &self.0.transition;
        let status = transition.status.get_val();
        if status.phase == Phase::Resting {
            return;
        }
        if status.open && ready {
            // Queue only after actual presentation: the root may open before its lazy Portal exists.
            transition.clear.request();
        } else if !status.open && progress == 0. {
            transition.reset();
        }
    }
}
