//! Native Tooltip is being translated from the immutable Base UI source.
//! Content owns real native geometry and its internal decorative arrow; interaction parts follow.
mod content;
pub use crate::anchored::{Align, AnchorRect, Placement, Position, Side};
pub use content::{TooltipContent, TooltipContentProps};
