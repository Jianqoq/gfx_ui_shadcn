//! Native parts of the pinned Base Input Group; composition acceptance is tracked separately.
mod button;
mod text;
pub use crate::button::ButtonEvents as InputGroupButtonEvents;
pub use button::{InputGroupButton, InputGroupButtonProps, InputGroupButtonSize};
pub use text::InputGroupText;

#[cfg(test)]
mod tests;
