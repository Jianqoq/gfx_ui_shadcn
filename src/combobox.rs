//! Native typed, editable Combobox primitives from the pinned Base registry.
mod model;
mod popup_focus;
mod state;
pub use model::ComboboxContext;
pub use popup_focus::{ComboboxFocusInteraction, ComboboxFocusTarget, ComboboxPopupFocus};
pub use state::{
    AutoHighlight, ComboboxChange, ComboboxChangeReason, ComboboxEquality, ComboboxEvents,
    ComboboxFilterFn, ComboboxHighlightDetails, ComboboxHighlightHandler, ComboboxSelection,
    ComboboxState, ComboboxText,
};
mod anchor;
pub use anchor::{ComboboxAnchor, use_combobox_anchor};
mod chips;
mod chips_input;
pub use chips::{ComboboxChip, ComboboxChipProps, ComboboxChips, ComboboxChipsContext};
mod content;
mod editor;
mod input;
pub use chips_input::ComboboxChipsInput;
mod item;
mod root;
mod row;
pub use content::{
    Align, AnchorRect, ComboboxContent, ComboboxContentProps, OffsetContext, OffsetSize, Placement,
    Position, PositionOffsets, Side,
};
pub use input::{ComboboxInput, ComboboxInputProps};
pub use item::{
    ComboboxItem, ComboboxItemContent, ComboboxItemProps, ComboboxItemRootProps, ComboboxItemState,
    ComboboxItemStyleContext, ComboboxItemSurface, ComboboxItemWithRoot,
};
pub use root::Combobox;
pub use row::ComboboxRow;
mod groups;
mod list;
mod parts;
pub use crate::text_filter::{FilterQuery as ComboboxFilterQuery, StringFilter as ComboboxFilter};
pub use list::ComboboxList;
pub use parts::{ComboboxEmpty, ComboboxGroup, ComboboxLabel, ComboboxSeparator, ComboboxValue};
mod collection;
pub use collection::{ComboboxCollection, ComboboxCollectionItem};
mod form;
#[cfg(test)]
mod tests;
pub use form::ComboboxFormSnapshot;

mod trigger;
pub use trigger::{ComboboxTrigger, ComboboxTriggerProps};
