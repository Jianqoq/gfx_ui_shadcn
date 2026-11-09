//! Retained Slider parts and value transactions translated directly from the pinned Base UI source.
//! Locale/format and full native fidelity remain in progress; source installation is available.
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
    SliderOrientation, SliderSnapshot, SliderState, SliderThumbAlignment,
};
mod model;
mod value_text;
pub use crate::number_format::{
    NumberCompactDisplay, NumberCurrencyDisplay, NumberCurrencySign, NumberFormatOptions,
    NumberGrouping, NumberLocale, NumberLocaleMatcher, NumberNotation, NumberRoundingMode,
    NumberRoundingPriority, NumberSignDisplay, NumberStyle, NumberTrailingZeroDisplay,
    NumberUnitDisplay,
};
pub use model::SliderContext;

mod native;
pub use native::{Slider, SliderProps};

#[cfg(test)]
use crate::{checkable::ChangeDecision, direction::Direction};
#[cfg(test)]
mod fixtures;
