//! A ScrollBar wheel effect stays on the mounted track it observed at attachment time.
use super::{Entry, Rails};
use crate::{
    direction::Direction,
    scroll_area::{ScrollAreaSnapshot, ScrollOrientation, WHEEL_PIXELS},
};
use gfx_ui::{
    build::{BuildContext, FrameCallbackTrigger},
    ids::ElementId,
};
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::scroll_area) struct Route {
    pub axis: ScrollOrientation,
    pub direction: Direction,
}

impl Route {
    /// Apply one listener to the offset left by earlier listeners on the same target.
    pub fn apply(
        self,
        snapshot: &mut ScrollAreaSnapshot,
        x: f32,
        y: f32,
        round_offset: impl FnOnce(f64) -> f64,
    ) -> bool {
        let horizontal = self.axis == ScrollOrientation::Horizontal;
        let amount = -if horizontal { x } else { y } * WHEEL_PIXELS;
        if amount == 0. {
            return false;
        }
        let maximum = snapshot.maximum();
        let (value, limit) = if horizontal {
            (snapshot.scroll_left(), maximum.0)
        } else {
            (snapshot.offset.1, maximum.1)
        };
        let (min, max) = if horizontal && self.direction == Direction::Rtl {
            (-limit, 0.)
        } else {
            (0., limit)
        };
        if (value <= min && amount < 0.) || (value >= max && amount > 0.) {
            return false;
        }
        let next = (f64::from(value) + f64::from(amount)).clamp(f64::from(min), f64::from(max));
        let next = round_offset(next) as f32;
        if horizontal {
            snapshot.offset.0 = snapshot.inline_offset(next);
        } else {
            snapshot.offset.1 = next.clamp(0., limit);
        }
        // A valid listener prevents the default even if the viewport's CSS direction clamps it.
        true
    }
}

/// A native part may stay allocated while its source equivalent returns null. Its host identity
/// is renewed on remount, so listeners held by other parts cannot migrate to the new host.
#[derive(Default)]
pub(super) struct Part {
    route: Cell<Option<Route>>,
    host: RefCell<Option<Rc<Host>>>,
    binding: RefCell<Option<Rc<Route>>>,
    queued: Cell<bool>,
}

#[derive(Default)]
struct Host {
    bindings: RefCell<Vec<Weak<Route>>>,
}

impl Part {
    pub(super) fn retire(&self) {
        self.route.set(None);
        self.host.borrow_mut().take();
        self.binding.borrow_mut().take();
    }

    pub(super) fn visit(&self, mut visit: impl FnMut(Route)) {
        if let Some(host) = self.host.borrow().as_ref() {
            host.bindings.borrow_mut().retain(|binding| {
                if let Some(route) = binding.upgrade() {
                    visit(*route);
                    true
                } else {
                    false
                }
            });
        }
    }
}

#[derive(Default)]
pub(super) struct Bindings {
    queued: RefCell<Vec<Weak<Entry>>>,
    commit: RefCell<Option<FrameCallbackTrigger>>,
}

impl Bindings {
    pub(super) fn install(
        &self,
        rails: &Rc<Rails>,
        ctx: &mut BuildContext,
        root: ElementId,
    ) -> anyhow::Result<()> {
        let rails = Rc::downgrade(rails);
        let commit = ctx.frame_callback(root, move || {
            if let Some(rails) = rails.upgrade() {
                rails.wheels.flush(&rails);
            }
            Ok(())
        })?;
        self.commit.replace(Some(commit));
        Ok(())
    }

    pub(super) fn retire(&self) {
        self.queued.borrow_mut().clear();
        if let Some(commit) = self.commit.borrow_mut().take() {
            commit.cancel();
        }
    }

    pub(super) fn stage(&self, entry: &Rc<Entry>, route: Option<Route>) {
        let part = &entry.wheel;
        if part.route.get() == route {
            return;
        }
        let Some(route) = route else {
            part.retire();
            return;
        };
        part.route.set(Some(route));
        part.host.borrow_mut().get_or_insert_with(Rc::default);
        if !part.queued.replace(true) {
            self.queued.borrow_mut().push(Rc::downgrade(entry));
            if let Some(commit) = self.commit.borrow().as_ref() {
                commit.request();
            }
        }
    }

    pub(super) fn flush(&self, rails: &Rails) {
        let queued = self.queued.take();
        if queued.is_empty() {
            return;
        }
        if let Some(commit) = self.commit.borrow().as_ref() {
            commit.cancel();
        }
        // Scene traversal may stage several parts in one frame. Resolve the target only after
        // all those refs have been set, using the same stable binding until its own options change.
        for entry in queued.into_iter().filter_map(|entry| entry.upgrade()) {
            let part = &entry.wheel;
            part.queued.set(false);
            part.binding.borrow_mut().take();
            let Some(route) = part.route.get() else {
                continue;
            };
            let Some(target) = rails.current(route.axis) else {
                continue;
            };
            if let Some(host) = target.wheel.host.borrow().as_ref() {
                let route = Rc::new(route);
                let mut bindings = host.bindings.borrow_mut();
                bindings.retain(|previous| previous.strong_count() != 0);
                bindings.push(Rc::downgrade(&route));
                part.binding.replace(Some(route));
            }
        }
    }
}
