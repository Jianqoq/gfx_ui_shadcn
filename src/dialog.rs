//! Native Base Dialog parts and a scoped mount/transaction controller. Full parity is in progress.
mod content;
mod surface;
pub(crate) use surface::{
    CenteredConfiguration, PassiveSources, PopupKind, PopupSurface, SurfaceConfiguration,
    SurfaceSources,
};
mod movement;
mod overlay;
mod parts;
mod portal;
mod presentation;
pub use content::{DialogContent, DialogContentProps, DialogLayout};
pub use overlay::DialogOverlay;
pub(crate) use overlay::PopupOverlay;
pub(crate) use parts::PopupDescription;
pub use parts::{
    DialogDescription, DialogFooter, DialogFooterBody, DialogFooterProps, DialogHeader, DialogTitle,
};
pub use portal::DialogPortal;
pub(crate) use portal::{PortalSlot, WindowPortal};
pub(crate) use presentation::Presentation;

mod focus;
mod state;
pub use focus::{DialogFocus, DialogFocusContext, DialogFocusTarget};
pub use state::{DialogChangeEvent, DialogChangeReason, DialogEvents, DialogModal, DialogState};

mod lifecycle;
mod model;
mod root;
pub use lifecycle::DialogStatus;
pub use model::DialogContext;
pub use root::{Dialog, DialogProps};

mod action;
mod action_source;
pub(crate) use action_source::{ActionFamily, ActionPart};
mod trigger;
pub use crate::dialog_action::{DialogAction, DialogActionState};
pub use action::{DialogActionEvents, DialogButton, DialogButtonProps, DialogClose};
pub use trigger::DialogTrigger;

mod dismiss;
mod popover_focus;

mod hover;
pub(crate) use hover::HoverLink;
pub use hover::PopoverHoverOptions;

mod passive;
pub(crate) use passive::{PassiveLink, PassiveTriggerOptions};
