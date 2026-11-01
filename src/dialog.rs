//! Native parts from the pinned Base Dialog. Seven visual parts are implemented; Root, Trigger, Close and their lifecycle remain pending.
mod content;
mod overlay;
mod parts;
mod portal;
pub use content::{DialogContent, DialogContentProps};
pub use overlay::DialogOverlay;
pub use parts::{DialogDescription, DialogFooter, DialogFooterProps, DialogHeader, DialogTitle};
pub use portal::DialogPortal;
