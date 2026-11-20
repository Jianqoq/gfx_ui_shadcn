//! Native Tooltip parts translated from the immutable Base UI source.
mod content;
pub use crate::anchored::{
    Align, AnchorRect, OffsetContext, OffsetSize, Placement, Position, PositionOffsets, Side,
};
pub use content::{TooltipContent, TooltipContentProps};

mod provider;
pub use provider::{TooltipProvider, TooltipProviderProps};

mod state;
pub use state::{TooltipCursorAxis, TooltipProps, TooltipState};
mod context;
pub use context::TooltipContext;
mod cursor;
mod participation;
mod root;
pub use crate::dialog::{
    DialogChangeEvent as TooltipChangeEvent, DialogChangeReason as TooltipChangeReason,
    DialogEvents as TooltipEvents, DialogStatus as TooltipStatus,
};
pub use root::Tooltip;

mod trigger;
pub use trigger::{
    TooltipAction, TooltipActionEvents, TooltipButton, TooltipButtonProps, TooltipTrigger,
    TooltipTriggerOptions, TooltipTriggerProps,
};
