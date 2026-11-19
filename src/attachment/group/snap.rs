use gfx_ui::{ids::ElementId, lib::taffy::Direction, var::StateCell};
use std::cell::RefCell;

/// Points use logical distance from inline start. An oversized item supplies an interval
/// because the scrollport can pan across it while continuing to cover the entire snapport.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Area {
    id: ElementId,
    start: f32,
    end: f32,
}

impl Area {
    pub(super) fn new(id: ElementId, start: f32, width: f32, scrollport: f32) -> Self {
        // The installed Nova and Vega group recipes both use scroll-padding-inline: 4px.
        const PADDING: f32 = 4.;
        let origin = start - PADDING;
        let excess = (width - (scrollport - 2. * PADDING).max(0.)).max(0.);
        Self {
            id,
            start: origin,
            end: origin + excess,
        }
    }
    fn offset(self, intended: f32, maximum: f32) -> f32 {
        intended.clamp(self.start, self.end).clamp(0., maximum)
    }
}

#[derive(Default, PartialEq)]
pub(super) struct Geometry {
    pub direction: Direction,
    pub maximum: f32,
    pub areas: Vec<Area>,
}

impl Geometry {
    fn choose(&self, intended: f32, preferred: Option<ElementId>) -> (f32, Option<ElementId>) {
        let intended = intended.clamp(0., self.maximum);
        self.areas
            .iter()
            .map(|area| (area.offset(intended, self.maximum), area.id))
            .min_by(|&(a, a_id), &(b, b_id)| {
                (a - intended)
                    .abs()
                    .total_cmp(&(b - intended).abs())
                    .then_with(|| (Some(b_id) == preferred).cmp(&(Some(a_id) == preferred)))
            })
            .map_or((intended, None), |(offset, id)| (offset, Some(id)))
    }
}

#[derive(Default)]
struct State {
    geometry: Geometry,
    target: Option<ElementId>,
}

/// Scroll commands and layout changes publish the same retained view transform.
#[derive(Default)]
pub(super) struct Scroll {
    pub offset: StateCell<f32>,
    state: RefCell<State>,
}

impl Scroll {
    pub fn maximum(&self) -> f32 {
        self.state.borrow().geometry.maximum
    }

    pub fn relative_to(&self, physical_delta: f32) -> f32 {
        let sign = if self.state.borrow().geometry.direction.is_rtl() {
            1.
        } else {
            -1.
        };
        self.offset.get_val() + physical_delta * sign
    }

    pub fn preview(&self, requested: f32) -> bool {
        let mut state = self.state.borrow_mut();
        let offset = requested.clamp(0., state.geometry.maximum);
        if offset == self.offset.get_val() {
            return false;
        }
        state.target = None;
        drop(state);
        self.offset.set_if_changed(offset);
        true
    }

    pub fn snap_to(&self, requested: f32) {
        let offset = {
            let mut state = self.state.borrow_mut();
            let (offset, target) = state.geometry.choose(requested, state.target);
            state.target = target;
            offset
        };
        self.offset.set_if_changed(offset);
    }

    pub fn update_geometry(&self, measured: &mut Geometry) -> bool {
        let mut state = self.state.borrow_mut();
        if &state.geometry == measured {
            return false;
        }
        let current = self.offset.get_val();
        let (offset, target) = state
            .target
            .and_then(|id| measured.areas.iter().find(|area| area.id == id))
            .map(|area| (area.offset(current, measured.maximum), Some(area.id)))
            .unwrap_or_else(|| measured.choose(current, None));
        std::mem::swap(&mut state.geometry, measured);
        state.target = target;
        drop(state);
        self.offset.set_if_changed(offset);
        true
    }
}
