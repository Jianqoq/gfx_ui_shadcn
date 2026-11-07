//! Native shadcn Resizable parts. Taffy owns the panel layout, and the controller owns only weights.
mod geometry;
mod group;
mod handle;
mod math;
mod model;
mod panel;
mod types;

pub use group::{ResizableGroupRef, ResizablePanelGroup};
pub use handle::ResizableHandle;
pub use panel::{ResizablePanel, ResizablePanelRef};
pub use types::{
    PanelLength, PanelSize, ResizableGroupEvents, ResizableHandleProps, ResizableHitSize,
    ResizableLayout, ResizableOrientation, ResizablePanelEvents, ResizablePanelGroupProps,
    ResizablePanelProps,
};

#[cfg(test)]
mod tests;
