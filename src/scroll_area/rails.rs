//! Native equivalents of the source's two scrollbar refs. No search/fallback invents a new ref.
use super::{ScrollOrientation, geometry::BarGeometry};
use gfx_ui::var::StateCell;
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};

struct Entry {
    axis: Cell<Option<ScrollOrientation>>,
    size: Cell<(f32, f32)>,
    track: Cell<Option<Track>>,
}

#[derive(Clone, Copy)]
pub(super) struct Track {
    pub origin: f32,
    pub input: BarGeometry,
}

pub(super) struct Rails {
    alive: Cell<bool>,
    both: Cell<bool>,
    slots: RefCell<[Option<Weak<Entry>>; 2]>,
    corner: StateCell<(f32, f32)>,
    pub thumb_size: StateCell<(f32, f32)>,
}
fn index(axis: ScrollOrientation) -> usize {
    usize::from(axis == ScrollOrientation::Vertical)
}
impl Rails {
    pub fn new(corner: StateCell<(f32, f32)>) -> Rc<Self> {
        Rc::new(Self {
            alive: Cell::new(true),
            both: Cell::new(false),
            slots: RefCell::new([None, None]),
            corner,
            thumb_size: StateCell::new((16., 16.)),
        })
    }
    pub fn register(self: &Rc<Self>) -> anyhow::Result<Reference> {
        anyhow::ensure!(self.alive.get(), "Scroll Area rail refs have retired");
        Ok(Reference {
            rails: Rc::downgrade(self),
            entry: Rc::new(Entry {
                axis: Cell::new(None),
                size: Cell::new((0., 0.)),
                track: Cell::new(None),
            }),
        })
    }
    pub fn overflow(&self, both: bool) {
        if self.both.replace(both) != both {
            self.refresh();
        }
    }
    pub fn retire(&self) {
        self.alive.set(false);
        self.slots.replace([None, None]);
    }
    fn current(&self, axis: ScrollOrientation) -> Option<Rc<Entry>> {
        self.slots.borrow()[index(axis)].as_ref()?.upgrade()
    }
    pub fn track(&self, axis: ScrollOrientation) -> Option<Track> {
        self.current(axis)?.track.get()
    }
    pub fn has_current(&self, axis: ScrollOrientation) -> bool {
        self.current(axis).is_some()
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
    fn refresh(&self) {
        if !self.alive.get() {
            return;
        }
        let mut corner = (0., 0.);
        if self.both.get() {
            let slots = self.slots.borrow();
            if let Some(e) = slots[1].as_ref().and_then(Weak::upgrade) {
                corner.0 = e.size.get().0;
            }
            if let Some(e) = slots[0].as_ref().and_then(Weak::upgrade) {
                corner.1 = e.size.get().1;
            }
        }
        self.corner.set_if_changed(corner);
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
    pub fn update(
        &self,
        axis: ScrollOrientation,
        mounted: bool,
        size: (f32, f32),
    ) -> anyhow::Result<()> {
        anyhow::ensure!(
            [size.0, size.1]
                .into_iter()
                .all(|v| v.is_finite() && v >= 0.),
            "Scrollbar measurements must be finite nonnegative extents"
        );
        let rails = self
            .rails
            .upgrade()
            .ok_or_else(|| anyhow::anyhow!("Scroll Area rail refs have retired"))?;
        anyhow::ensure!(rails.alive.get(), "Scroll Area rail refs have retired");
        let next = mounted.then_some(axis);
        let old = self.entry.axis.get();
        if old == next && self.entry.size.get() == size {
            return Ok(());
        }
        self.entry.size.set(size);
        if old != next {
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
        }
        rails.refresh();
        Ok(())
    }
}
impl Drop for Reference {
    fn drop(&mut self) {
        if let Some(axis) = self.entry.axis.take()
            && let Some(rails) = self.rails.upgrade()
            && rails.alive.get()
        {
            rails.slots.borrow_mut()[index(axis)] = None;
            rails.refresh();
        }
    }
}
#[cfg(test)]
mod tests;
