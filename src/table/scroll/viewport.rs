//! Resolve the two possible classic gutters against the actual document layout.
use std::cell::Cell;

use gfx_ui::var::StateCell;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Gutters {
    pub x: bool,
    pub y: bool,
}

impl Gutters {
    const NONE: Self = Self { x: false, y: false };
    const X: Self = Self { x: true, y: false };
    const Y: Self = Self { x: false, y: true };
    const BOTH: Self = Self { x: true, y: true };
    const CANDIDATES: [Self; 4] = [Self::NONE, Self::Y, Self::X, Self::BOTH];

    fn bit(self) -> u8 {
        1 << (u8::from(self.x) + 2 * u8::from(self.y))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::table) struct Sample {
    pub outer: (f32, f32),
    pub client: (f32, f32),
    pub document: (f32, f32),
    pub rtl: bool,
    pub classic: bool,
}

#[derive(Clone, Copy)]
enum Phase {
    Measuring { tried: u8 },
    Conservative,
    Settled(Sample),
}

pub(super) struct Viewport {
    pub gutters: StateCell<Gutters>,
    phase: Cell<Phase>,
    dirty: Cell<bool>,
}

impl Viewport {
    pub fn new() -> Self {
        Self {
            gutters: StateCell::new(Gutters::NONE),
            phase: Cell::new(Phase::Measuring { tried: 0 }),
            dirty: Cell::new(false),
        }
    }

    pub fn note_layout_dirty(&self, dirty: bool) {
        self.dirty.set(dirty);
    }

    /// Returns true only when the caller can commit both ranges for this geometry.
    pub fn resolve(&self, sample: Sample, stable_document: bool) -> bool {
        let mut phase = self.phase.get();
        let current = self.gutters.get_val();
        if !sample.classic {
            if current != Gutters::NONE {
                self.gutters.set(Gutters::NONE);
                self.phase.set(Phase::Measuring { tried: 0 });
                return false;
            }
            if stable_document {
                self.phase.set(Phase::Settled(sample));
            }
            return stable_document;
        }

        if let Phase::Settled(previous) = phase {
            if previous == sample && !self.dirty.get() && stable_document {
                return true;
            }
            // Existing mutually dependent gutters cannot prove that either is still
            // required. A resize or document edit must retry the space without them.
            phase = Phase::Measuring { tried: 0 };
            self.phase.set(phase);
            if current != Gutters::NONE {
                self.gutters.set(Gutters::NONE);
                return false;
            }
        }

        if !stable_document {
            return false;
        }
        let needed = Gutters {
            x: sample.document.0 > sample.client.0,
            y: sample.document.1 > sample.client.1,
        };
        if current == needed || matches!(phase, Phase::Conservative) {
            self.phase.set(Phase::Settled(sample));
            return true;
        }
        let Phase::Measuring { tried } = phase else {
            unreachable!()
        };
        let tried = tried | current.bit();
        let candidate = if tried & needed.bit() == 0 {
            Some(needed)
        } else {
            Gutters::CANDIDATES
                .into_iter()
                .find(|candidate| tried & candidate.bit() == 0)
        };
        if let Some(candidate) = candidate {
            self.gutters.set(candidate);
            self.phase.set(Phase::Measuring { tried });
        } else {
            // A non-monotone custom document can oscillate as its constraints change.
            // Keep both dimensions reachable rather than repeating the same probes.
            self.gutters.set_if_changed(Gutters::BOTH);
            self.phase.set(Phase::Conservative);
        }
        false
    }
}
