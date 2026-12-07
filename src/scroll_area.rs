//! Native parts of the pinned Base Scroll Area. Scrolling changes presentation, never content ownership.
const WHEEL_PIXELS: f32 = 40.;
mod activity;
mod area;
mod attributes;
mod bar;
mod geometry;
mod model;
pub(crate) mod nesting;
mod rails;
pub use activity::ScrollActivity;
pub use area::{ScrollArea, ScrollAreaProps};
pub use bar::{ScrollBar, ScrollBarProps};
pub use model::{
    OverflowEdges, ScrollAreaContext, ScrollAreaSnapshot, ScrollOrientation, ScrollOverflowState,
};

#[cfg(test)]
mod tests;
