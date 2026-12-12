//! Native HTML select semantics and three retained shadcn parts, independent of Base UI Select.
const POPUP_ROWS: i64 = 20;
const POPUP_OPTION_MIN_HEIGHT: f32 = 24.;
const POPUP_OPTION_BLOCK_PADDING: f32 = 4.;
const CONTROL_PADDING_LEFT: f32 = 10.;
const CONTROL_PADDING_RIGHT: f32 = 32.;
const PICKER_BORDER: f32 = 1.;
const OPTION_INLINE_PADDING: f32 = 2.;
const GROUPED_INLINE_INDENT: f32 = 20.;
const GROUP_LABEL_PADDING: f32 = 2.;

mod selection;
mod state;
pub use state::{
    NativeSelectEvent, NativeSelectEvents, NativeSelectFormSnapshot, NativeSelectHandler,
    NativeSelectState, NativeSelectValue,
};
mod scroll;
pub use scroll::NativeSelectScrollSnapshot;
mod model;
pub use model::NativeSelectContext;
mod parts;
pub use parts::{
    NativeSelectOptGroup, NativeSelectOptGroupProps, NativeSelectOption, NativeSelectOptionProps,
};
mod root;
pub use root::{NativeSelect, NativeSelectProps, NativeSelectSize};
