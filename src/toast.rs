//! Native parts and notification manager for the pinned shadcn Base UI Toast.
mod manager;
mod parts;
mod provider;
mod row;
mod state;
mod store;
mod toaster;
mod viewport;

pub use manager::{ToastManager, create_toast_manager, toast};
pub use parts::{ToastAction, ToastClose, ToastContent, ToastDescription, ToastTitle};
pub use provider::{ToastContext, ToastProvider, ToastProviderProps, use_toast_manager};
pub use row::{Toast, ToastHandle};
pub use state::{
    ToastActionSpec, ToastEntry, ToastId, ToastKind, ToastOptions, ToastPhase, ToastPriority,
    ToastPromise, ToastSwipe, ToastTimeout, ToastUpdate,
};
pub use toaster::Toaster;
pub use viewport::{ToastPortal, ToastViewport};
