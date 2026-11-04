//! Slider value semantics translated from the pinned Base UI algorithms.
//! Native parts and interaction acceptance are still in progress; this is not an installable port.
mod math;
pub use math::{
    SliderCollision, SliderCollisionBehavior, SliderCollisionResult, SliderKey, SliderScale,
    SliderValue,
};
