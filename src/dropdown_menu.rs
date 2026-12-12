//! Native dropdown menu from the pinned shadcn Base recipe.
pub(crate) mod bar;
mod group_name;
mod model;
mod parts;
mod root;
mod row;
mod surface;
mod trigger;

pub use crate::anchored::{
    Align, AnchorRect, OffsetContext, OffsetSize, Placement, Position, PositionOffsets, Side,
};
pub use crate::dialog::{
    DialogActionEvents as DropdownMenuTriggerEvents, DialogButton as DropdownMenuButton,
    DialogButtonProps as DropdownMenuButtonProps, DialogChangeEvent as DropdownMenuChangeEvent,
    DialogChangeReason as DropdownMenuChangeReason, DialogEvents as DropdownMenuEvents,
    DialogFocus as DropdownMenuFocus, DialogModal as DropdownMenuModal,
    DialogState as DropdownMenuState, DialogStatus as DropdownMenuStatus,
};
pub use model::DropdownMenuContext;
pub use parts::{
    DropdownMenuGroup, DropdownMenuLabel, DropdownMenuRadioContext, DropdownMenuRadioEvents,
    DropdownMenuRadioGroup, DropdownMenuRadioState, DropdownMenuSeparator, DropdownMenuShortcut,
};
pub use root::{DropdownMenu, DropdownMenuProps, DropdownMenuSub};
pub use row::{
    DropdownMenuCheckboxItem, DropdownMenuCheckboxState, DropdownMenuItem, DropdownMenuItemEvents,
    DropdownMenuItemProps, DropdownMenuItemVariant, DropdownMenuRadioItem, DropdownMenuSubTrigger,
    DropdownMenuSubTriggerOptions,
};
pub use surface::{DropdownMenuContent, DropdownMenuSubContent};
pub use trigger::DropdownMenuTrigger;
pub type DropdownMenuPortal<W = gfx_ui::elements::DynChildren> =
    crate::dialog::DialogPortal<W, DropdownMenu>;
impl crate::dialog::PortalSlot for DropdownMenu {
    const SLOT: Option<&'static str> = Some("dropdown-menu-portal");
}
