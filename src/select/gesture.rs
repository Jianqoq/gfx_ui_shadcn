//! The 400ms guard belongs to opening, while the 8px signed drag latch belongs to the open session.
use gfx_ui::ids::ElementId;
use std::time::{Duration, Instant};
#[derive(Clone, Copy)]
struct Press {
    owner: ElementId,
    opening: bool,
}
#[derive(Default)]
pub(super) struct Gesture {
    opened: Option<Instant>,
    press: Option<Press>,
    previous_y: f32,
    drag_y: f32,
    unselected: bool,
    click: Option<ElementId>,
}
#[derive(Debug, PartialEq)]
pub(super) enum Release {
    None,
    Choose(ElementId),
    CancelOpen,
}
impl Gesture {
    pub fn sync_open(&mut self, open: bool, now: Instant) {
        if open {
            self.opened.get_or_insert(now);
        } else {
            *self = Self::default();
        }
    }
    pub fn begin(&mut self, owner: ElementId, opening: bool, y: f32) {
        self.cancel();
        if self.opened.is_some() {
            self.press = Some(Press { owner, opening });
            self.previous_y = y;
        }
    }
    pub fn cancel(&mut self) {
        self.press = None;
        self.click = None;
        self.drag_y = 0.;
    }
    pub fn moving(&mut self, y: f32, over_item: bool) {
        if self.press.is_none() {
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
        owner: ElementId,
        item: Option<(ElementId, bool)>,
        outside: bool,
        cancelled: bool,
        now: Instant,
    ) -> Release {
        let Some(press) = self.press.filter(|p| p.owner == owner) else {
            return Release::None;
        };
        self.cancel();
        let Some(opened) = self.opened else {
            return Release::None;
        };
        if cancelled {
            return Release::None;
        }
        if let Some((id, selected)) = item {
            if !press.opening && id == press.owner {
                self.click = Some(id);
                return Release::None;
            }
            let elapsed = now.saturating_duration_since(opened) >= Duration::from_millis(400);
            if elapsed || (!selected && self.unselected) {
                return Release::Choose(id);
            }
        }
        if press.opening && outside {
            Release::CancelOpen
        } else {
            Release::None
        }
    }
    pub fn take_click(&mut self, id: ElementId) -> bool {
        self.click.take() == Some(id)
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
