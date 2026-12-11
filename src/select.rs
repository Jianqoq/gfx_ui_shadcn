//! Native typed Select state and parts, translated against the immutable Base source.
pub use crate::anchored::{Align, OffsetContext, OffsetSize, Position, PositionOffsets, Side};
use gfx_ui::input::ModifiersState;

mod appearance;
pub use appearance::{ControlColors, SelectTriggerStyle, SelectTriggerVisualState};
mod form;
pub use form::SelectFormSnapshot;
mod state;
pub use state::{
    SelectChangeEvent, SelectChangeReason, SelectEvents, SelectItemLabel, SelectSelection,
    SelectState, SelectText,
};

mod content;
mod final_focus;
pub use final_focus::{SelectFinalFocus, SelectFocusInteraction, SelectFocusTarget};
mod gesture;
mod item;
mod model;
mod position;
mod skin_popup;
mod transition;
pub use content::{
    SelectContent, SelectContentProps, SelectPopupRootProps, SelectPopupState, SelectPopupSurface,
};
pub use transition::SelectPopupTransition;
mod arrows;
mod scroll;
pub use arrows::{
    SelectScrollButton, SelectScrollButtonEvent, SelectScrollButtonEvents,
    SelectScrollButtonHandler, SelectScrollButtonRootProps, SelectScrollButtonState,
    SelectScrollButtonSurface, SelectScrollButtonWithRoot, SelectScrollDownButton,
    SelectScrollUpButton,
};
pub use scroll::SelectScrollContext;
mod root;
mod skin;
mod value;
pub use item::{
    SelectItem, SelectItemContent, SelectItemProps, SelectItemRender, SelectItemRootProps,
    SelectItemState, SelectItemStyleContext, SelectItemSurface, SelectItemWithRoot,
};
pub use model::SelectContext;
pub use root::Select;
pub use value::{
    SelectValue, SelectValueContext, SelectValueRootProps, SelectValueState, SelectValueWithRoot,
};

mod trigger;
pub use trigger::{
    SelectSize, SelectTrigger, SelectTriggerProps, SelectTriggerRenderContext,
    SelectTriggerRootProps, SelectTriggerState, SelectTriggerSurface, SelectTriggerWithRoot,
};

mod parts;
pub use parts::{
    SelectGroup, SelectGroupContext, SelectGroupPartProps, SelectGroupWithRoot, SelectLabel,
    SelectLabelWithRoot, SelectSeparator, SelectSeparatorRootProps, SelectSeparatorWithRoot,
};

fn accepts_enter(native_button: bool, modifiers: ModifiersState) -> bool {
    // Native button clicks follow the browser's default action. A custom source element
    // uses Base UI's explicit Enter handler, which also accepts modified presses.
    !native_button
        || !modifiers.intersects(
            ModifiersState::CONTROL
                | ModifiersState::ALT
                | ModifiersState::SUPER
                | ModifiersState::ALT_GRAPH,
        )
}
