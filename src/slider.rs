//! Retained Slider parts and value transactions translated directly from the pinned Base UI source.
//! Form, locale, motion and actual-window fidelity gates remain in progress; not source-installable.
mod math;
pub use math::{
    SliderCollision, SliderCollisionBehavior, SliderCollisionResult, SliderKey, SliderScale,
    SliderValue,
};

mod form;
pub use form::SliderFormSnapshot;
mod state;
pub use state::{
    SliderChange, SliderChangeHandler, SliderChangeReason, SliderCommitHandler, SliderEvents,
    SliderOrientation, SliderSnapshot, SliderState,
};
mod model;
pub use model::SliderContext;

mod native;
pub use native::{Slider, SliderProps};

#[cfg(test)]
use crate::{checkable::ChangeDecision, direction::Direction};
#[cfg(test)]
mod fixtures;
