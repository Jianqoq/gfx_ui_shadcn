//! The 400ms guard belongs to opening, while the 8px signed drag latch belongs to the open session.
use gfx_ui::ids::ElementId;
use std::time::{Duration, Instant};
#[derive(Default)]
pub(super) struct Gesture {
    opened: Option<Instant>,
    pressed: bool,
    previous_y: f32,
    drag_y: f32,
    unselected: bool,
}
pub(super) struct ReleasedItem {
    pub id: ElementId,
    pub selected: bool,
    pub origin: bool,
    pub primary_click: bool,
}
impl Gesture {
    pub fn sync_open(&mut self, open: bool, now: Instant) {
        if open {
            self.opened.get_or_insert(now);
        } else {
            *self = Self::default();
        }
    }
    pub fn begin(&mut self, y: f32) {
        self.cancel();
        if self.opened.is_some() {
            self.pressed = true;
            self.previous_y = y;
        }
    }
    pub fn cancel(&mut self) {
        self.pressed = false;
        self.drag_y = 0.;
    }
    pub fn needs_movement(&self) -> bool {
        self.pressed && !self.unselected
    }
    pub fn moving(&mut self, y: f32, over_item: bool) {
        if !self.pressed {
            return;
        }
        let dy = y - self.previous_y;
        self.previous_y = y;
        // Stationary layout hover refreshes and movement over non-items never enter this path.
        if over_item {
            self.drag_y += dy;
            self.unselected |= self.drag_y * self.drag_y >= 64.;
        }
    }
    pub fn release(
        &mut self,
        item: Option<ReleasedItem>,
        last: bool,
        now: Instant,
    ) -> Option<ElementId> {
        if !self.pressed {
            return None;
        }
        let opened = self.opened?;
        if last {
            self.cancel();
        }
        if let Some(item) = item {
            self.drag_y = 0.;
            let elapsed = now.saturating_duration_since(opened) >= Duration::from_millis(400);
            if item.primary_click
                || (!item.origin && (elapsed || (!item.selected && self.unselected)))
            {
                return Some(item.id);
            }
        }
        None
    }
}
pub(super) fn near_trigger(
    bounds: Option<crate::anchored::AnchorRect>,
    position: (f32, f32),
) -> bool {
    bounds.is_some_and(|b| {
        let (x, y) = (f64::from(position.0), f64::from(position.1));
        x >= b.x - 2. && x <= b.x + b.width + 2. && y >= b.y - 2. && y <= b.y + b.height + 2.
    })
}
#[cfg(test)]
mod tests;
