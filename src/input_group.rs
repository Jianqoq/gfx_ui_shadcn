//! Native parts of the pinned Base Input Group; composition acceptance is tracked separately.
mod addon;
mod button;
mod control;
mod group;
pub use crate::input_group_context::InputGroupAlign;
pub use addon::{
    InputGroupAddon, InputGroupAddonClickHandler, InputGroupAddonEvents, InputGroupAddonProps,
};
pub use control::{InputGroupInput, InputGroupTextarea};
pub use group::InputGroup;
mod text;
pub use crate::button::ButtonEvents as InputGroupButtonEvents;
pub use button::{InputGroupButton, InputGroupButtonProps, InputGroupButtonSize};
pub use text::InputGroupText;

#[cfg(test)]
mod tests;
