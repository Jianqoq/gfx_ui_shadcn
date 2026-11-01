//! Native Base Dialog parts and a scoped mount/transaction controller. Full parity is in progress.
mod content;
mod overlay;
mod parts;
mod portal;
pub use content::{DialogContent, DialogContentProps};
pub use overlay::DialogOverlay;
pub use parts::{
    DialogDescription, DialogFooter, DialogFooterBody, DialogFooterProps, DialogHeader, DialogTitle,
};
pub use portal::DialogPortal;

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
pub use action::{
    DialogAction, DialogActionEvents, DialogActionState, DialogButton, DialogButtonProps,
    DialogClose, DialogTrigger,
};
