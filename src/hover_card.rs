//! Pinned native Base PreviewCard parts; source behavior and fidelity are tracked explicitly.
mod content;
pub use crate::anchored::{
    Align, AnchorRect, OffsetContext, OffsetSize, Placement, Position, PositionOffsets, Side,
};
pub use content::{HoverCardContent, HoverCardContentProps};

mod root;
pub use root::{HoverCard, HoverCardContext, HoverCardProps, HoverCardState};
mod trigger;
pub use crate::dialog::{
    DialogAction as HoverCardAction, DialogActionEvents as HoverCardActionEvents,
    DialogChangeEvent as HoverCardChangeEvent, DialogChangeReason as HoverCardChangeReason,
    DialogEvents as HoverCardEvents, DialogStatus as HoverCardStatus,
};
pub use crate::prose::{TextLink as HoverCardLink, TextLinkProps as HoverCardLinkProps};
pub use trigger::{HoverCardTrigger, HoverCardTriggerOptions, HoverCardTriggerProps};
