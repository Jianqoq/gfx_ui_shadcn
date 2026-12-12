//! Native Message Scroller behavior shared by its caller-owned parts.
//!
//! Geometry consumes measured native boxes. It never lays out content, substitutes fixture
//! dimensions, or executes animations. Temporal scrolling belongs to gfx_ui Motion.
pub mod controller;
pub mod geometry;
mod types;
pub use types::*;

mod observation;
mod parts;
mod provider;
pub use parts::{
    MessageScroller, MessageScrollerContent, MessageScrollerItem, MessageScrollerItemProps,
};
pub use provider::{MessageScrollerProvider, MessageScrollerVisibility};

#[cfg(test)]
mod native_tests;

mod viewport;
pub use viewport::MessageScrollerViewport;

mod subscriptions;
pub use subscriptions::MessageScrollerSubscription;

mod button;
pub use button::{
    MessageScrollerButton, MessageScrollerButtonDirection, MessageScrollerButtonHandler,
    MessageScrollerButtonProps, MessageScrollerButtonState,
};
