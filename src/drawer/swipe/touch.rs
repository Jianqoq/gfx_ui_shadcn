//! Decide which surface owns a contact before either surface moves.
use crate::{
    direction::Direction,
    drawer::DrawerDirection,
    scroll_area::{
        ScrollAreaSnapshot,
        nesting::{ScrollViewports, TouchViewport},
    },
};
use gfx_ui::{build::BuildContext, ids::ElementId, interaction::WindowTouch};
use std::{cell::RefCell, rc::Weak};

pub(super) enum Decision {
    Wait,
    Scroll,
    Swipe,
}

struct Pending {
    origin: (f32, f32),
    along: Option<TouchViewport>,
    cross: bool,
}

pub(super) struct Routing {
    popup: ElementId,
    viewports: Weak<ScrollViewports>,
    pending: RefCell<Option<Pending>>,
}

impl Routing {
    pub(super) fn new(ctx: &mut BuildContext, popup: ElementId) -> Self {
        Self {
            popup,
            viewports: ScrollViewports::window(ctx),
            pending: RefCell::default(),
        }
    }

    pub(super) fn start(&self, event: WindowTouch<'_>, direction: DrawerDirection) {
        let Some(viewports) = self.viewports.upgrade() else {
            return;
        };
        let [horizontal, vertical] =
            viewports.touch_viewports_within(self.popup, event.origin_path());
        let (along, cross) = if direction.vertical() {
            (vertical, horizontal)
        } else {
            (horizontal, vertical)
        };
        let cross = cross.is_some();
        self.pending
            .replace((along.is_some() || cross).then_some(Pending {
                origin: event.position,
                along,
                cross,
            }));
    }

    pub(super) fn movement(&self, (x, y): (f32, f32), direction: DrawerDirection) -> Decision {
        let mut pending = self.pending.borrow_mut();
        let Some(start) = pending.as_ref() else {
            return Decision::Swipe;
        };
        let viewports = self.viewports.upgrade();
        if viewports
            .as_ref()
            .is_some_and(|viewports| viewports.touch_pan_in_progress())
        {
            return Decision::Scroll;
        }
        let dx = x - start.origin.0;
        let dy = y - start.origin.1;
        let main = direction.main((dx, dy));
        let cross = direction.main((dy, dx)).abs();
        let competing_cross_axis = start.cross && cross > main.abs() + 2.0;
        if competing_cross_axis && cross >= 6.0 {
            return Decision::Scroll;
        }
        if main.abs() < 6.0 || competing_cross_axis {
            return Decision::Wait;
        }
        if let Some(along) = &start.along
            && !along
                .context()
                .and_then(|area| area.snapshot().ok())
                .is_some_and(|snapshot| can_dismiss(snapshot, direction, main))
        {
            return Decision::Scroll;
        }
        if let Some(viewports) = viewports {
            viewports.begin_drawer_swipe(self.popup);
        }
        pending.take();
        Decision::Swipe
    }

    pub(super) fn clear(&self) {
        self.pending.take();
        if let Some(viewports) = self.viewports.upgrade() {
            viewports.end_drawer_swipe(self.popup);
        }
    }
}

impl Drop for Routing {
    fn drop(&mut self) {
        self.clear();
    }
}

fn can_dismiss(snapshot: ScrollAreaSnapshot, direction: DrawerDirection, delta: f32) -> bool {
    let max = direction.main(snapshot.maximum());
    let offset = direction.main(snapshot.offset);
    // The pinned edge check reads signed DOM scrollLeft and a positive scroll extent.
    let offset = if !direction.vertical() && snapshot.direction == Direction::Rtl {
        -offset
    } else {
        offset
    };
    max > 0.0
        && delta * direction.sign() > 0.0
        && match direction {
            DrawerDirection::Down | DrawerDirection::Right => offset <= 0.0,
            DrawerDirection::Up | DrawerDirection::Left => offset >= max,
        }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrollport_edges_and_signed_rtl_offsets_match_the_pinned_drawer() {
        use DrawerDirection::{Down, Left, Right, Up};
        let mut view = ScrollAreaSnapshot {
            viewport: (240.0, 240.0),
            content: (540.0, 620.0),
            ..Default::default()
        };
        assert!(can_dismiss(view, Down, 10.0));
        assert!(!can_dismiss(view, Down, -10.0));
        assert!(!can_dismiss(view, Up, -10.0));
        assert!(can_dismiss(view, Right, 10.0));
        assert!(!can_dismiss(view, Left, -10.0));
        view.offset = (300.0, 380.0);
        assert!(can_dismiss(view, Up, -10.0));
        assert!(can_dismiss(view, Left, -10.0));
        assert!(!can_dismiss(view, Down, 10.0));
        view.direction = Direction::Rtl;
        view.offset.0 = 140.0;
        assert!(can_dismiss(view, Right, 10.0));
        assert!(!can_dismiss(view, Left, -10.0));
        view.content.0 = view.viewport.0;
        assert!(!can_dismiss(view, Right, 10.0));
    }
}
