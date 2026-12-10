//! Native equivalents of the source's two scrollbar refs. No search/fallback invents a new ref.
use super::{ScrollOrientation, geometry::BarGeometry};
use gfx_ui::{build::BuildContext, ids::ElementId, var::StateCell};
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};
mod measurement;
mod wheel;
pub(super) use measurement::{Layout, Parts};
pub(super) use wheel::Route as WheelRoute;

struct Entry {
    axis: Cell<Option<ScrollOrientation>>,
    parts: Parts,
    thin: Cell<bool>,
    track: Cell<Option<Track>>,
    wheel: wheel::Part,
}

#[derive(Clone, Copy)]
pub(super) struct Track {
    pub origin: f32,
    pub input: BarGeometry,
    pub thumb: ElementId,
}

pub(super) struct Rails {
    alive: Cell<bool>,
    measurement_pending: Cell<bool>,
    slots: RefCell<[Option<Weak<Entry>>; 2]>,
    corner: StateCell<(f32, f32)>,
    pub thumb_size: StateCell<(f32, f32)>,
    wheels: wheel::Bindings,
}
fn index(axis: ScrollOrientation) -> usize {
    usize::from(axis == ScrollOrientation::Vertical)
}
impl Rails {
    pub fn new(corner: StateCell<(f32, f32)>) -> Rc<Self> {
        Rc::new(Self {
            alive: Cell::new(true),
            measurement_pending: Cell::new(true),
            slots: RefCell::new([None, None]),
            corner,
            thumb_size: StateCell::new((16., 16.)),
            wheels: wheel::Bindings::default(),
        })
    }
    pub fn register(self: &Rc<Self>, parts: Parts) -> anyhow::Result<Reference> {
        anyhow::ensure!(self.alive.get(), "Scroll Area rail refs have retired");
        Ok(Reference {
            rails: Rc::downgrade(self),
            entry: Rc::new(Entry {
                axis: Cell::new(None),
                parts,
                thin: Cell::new(false),
                track: Cell::new(None),
                wheel: wheel::Part::default(),
            }),
        })
    }
    pub fn retire(&self) {
        self.alive.set(false);
        self.slots.replace([None, None]);
        self.wheels.retire();
    }
    pub fn install_wheel_commit(
        self: &Rc<Self>,
        ctx: &mut BuildContext,
        root: ElementId,
    ) -> anyhow::Result<()> {
        self.wheels.install(self, ctx, root)
    }
    fn current(&self, axis: ScrollOrientation) -> Option<Rc<Entry>> {
        self.slots.borrow()[index(axis)].as_ref()?.upgrade()
    }
    pub fn track(&self, axis: ScrollOrientation) -> Option<Track> {
        self.current(axis)?.track.get()
    }
    pub fn set_thumb_length(&self, axis: ScrollOrientation, length: f32) -> bool {
        let old = self.thumb_size.get_val();
        let mut size = old;
        match axis {
            ScrollOrientation::Horizontal => size.0 = length,
            ScrollOrientation::Vertical => size.1 = length,
        }
        if size == old {
            return false;
        }
        self.thumb_size.set(size);
        true
    }
}
pub(super) struct Reference {
    rails: Weak<Rails>,
    entry: Rc<Entry>,
}
impl Reference {
    pub fn belongs_to(&self, rails: &Rc<Rails>) -> bool {
        self.rails.ptr_eq(&Rc::downgrade(rails))
    }
    pub fn is_current(&self, rails: &Rails, axis: ScrollOrientation) -> bool {
        rails
            .current(axis)
            .is_some_and(|entry| Rc::ptr_eq(&entry, &self.entry))
    }
    pub fn publish_track(&self, track: Option<Track>) {
        self.entry.track.set(track);
    }
    pub fn stage_wheel(&self, route: Option<WheelRoute>) {
        if let Some(rails) = self.rails.upgrade().filter(|rails| rails.alive.get()) {
            rails.wheels.stage(&self.entry, route);
        }
    }
    pub fn visit_wheel_routes(&self, visit: impl FnMut(WheelRoute)) {
        if let Some(rails) = self.rails.upgrade().filter(|rails| rails.alive.get()) {
            // Native input can arrive after settled layout and before its next frame callback.
            rails.wheels.flush(&rails);
            self.entry.wheel.visit(visit);
        }
    }
    pub fn prepare(
        &self,
        axis: ScrollOrientation,
        mounted: bool,
        thin: bool,
    ) -> anyhow::Result<()> {
        let rails = self
            .rails
            .upgrade()
            .ok_or_else(|| anyhow::anyhow!("Scroll Area rail refs have retired"))?;
        anyhow::ensure!(rails.alive.get(), "Scroll Area rail refs have retired");
        let next = mounted.then_some(axis);
        let old = self.entry.axis.get();
        self.entry.thin.set(thin);
        if old == next {
            return Ok(());
        }
        self.entry.track.set(None);
        let mut slots = rails.slots.borrow_mut();
        // The pinned merged object-ref cleanup clears its axis unconditionally, even if
        // another bar wrote it later. Detaching does not discover a previous mounted bar.
        if let Some(old) = old {
            slots[index(old)] = None;
        }
        if let Some(next) = next {
            slots[index(next)] = Some(Rc::downgrade(&self.entry));
        }
        self.entry.axis.set(next);
        Ok(())
    }
}
impl Drop for Reference {
    fn drop(&mut self) {
        self.entry.wheel.retire();
        if let Some(axis) = self.entry.axis.take()
            && let Some(rails) = self.rails.upgrade()
            && rails.alive.get()
        {
            rails.slots.borrow_mut()[index(axis)] = None;
        }
    }
}
#[cfg(test)]
mod tests;
