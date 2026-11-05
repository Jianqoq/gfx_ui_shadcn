//! Source Chips owns one native wrapping surface and a per-container keyboard context.
mod context;
mod keyboard;
pub(in crate::combobox) mod reading;
mod view;
pub use context::ComboboxChipsContext;
pub(in crate::combobox) use context::nearest;
pub use view::ComboboxChips;

mod chip;
mod remove;
pub use chip::{ComboboxChip, ComboboxChipProps};

#[cfg(test)]
mod tests;
