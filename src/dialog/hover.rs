//! Scoped hover/rest/close behavior for anchored Popover; centered Dialog does not opt in.
pub(super) mod controller;
mod registration;
use crate::anchored::{AnchorRect, Placement};
use gfx_ui::{
    build::{FrameCallbackTrigger, PointerObserver},
    ids::ElementId,
};
pub(crate) use registration::HoverLink;
use std::time::{Duration, Instant};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PopoverHoverOptions {
    pub enabled: bool,
    pub delay: Duration,
    pub close_delay: Duration,
}
impl Default for PopoverHoverOptions {
    fn default() -> Self {
        Self {
            enabled: false,
            delay: Duration::from_millis(300),
            close_delay: Duration::ZERO,
        }
    }
}
impl PopoverHoverOptions {
    pub fn validate(self) -> anyhow::Result<()> {
        let now = Instant::now();
        anyhow::ensure!(
            now.checked_add(self.delay).is_some() && now.checked_add(self.close_delay).is_some(),
            "hover delay is outside the native clock range"
        );
        Ok(())
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum TaskKind {
    Open,
    Close,
    Corridor,
}
#[derive(Clone, Copy)]
struct Task {
    kind: TaskKind,
    id: ElementId,
    lease: u64,
}
#[derive(Default)]
pub(super) struct Hover {
    timer: Option<FrameCallbackTrigger>,
    observer: Option<PointerObserver>,
    pending: Option<Task>,
    over_trigger: Option<ElementId>,
    over_touch_trigger: Option<ElementId>,
    over_popup: bool,
    entry_point: Option<(f32, f32)>,
    last_point: Option<(f64, f64)>,
    corridor: Option<crate::hover_corridor::Corridor>,
    popup: Option<AnchorRect>,
    placement: Option<Placement>,
    patient: Option<Instant>,
    blocked: bool,
    seen_open: bool,
}
impl Hover {
    fn cancel_timer(&mut self) {
        self.pending = None;
        if let Some(timer) = &self.timer {
            timer.cancel();
        }
    }
    fn clear(&mut self) {
        self.cancel_timer();
        if let Some(observer) = &self.observer {
            observer.set_enabled(false);
        }
        *self = Self::default();
    }
}
