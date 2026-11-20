mod wheel;

use gfx_ui::{ids::ElementId, lib::taffy::Direction, motion::AnimationHandle, var::StateCell};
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
    fn directional_offset(self, current: f32, step: f32, maximum: f32) -> Option<f32> {
        let start = self.start.clamp(0., maximum);
        let end = self.end.clamp(0., maximum);
        let offset = if step > 0. && current < start {
            start
        } else if step < 0. && current > end {
            end
        } else if current >= start && current <= end {
            (current + step).clamp(start, end)
        } else {
            return None;
        };
        (offset != current).then_some(offset)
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

impl State {
    fn resnap(&mut self, intended: f32) -> f32 {
        let (offset, target) = self
            .target
            .and_then(|id| self.geometry.areas.iter().find(|area| area.id == id))
            .map(|area| (area.offset(intended, self.geometry.maximum), Some(area.id)))
            .unwrap_or_else(|| self.geometry.choose(intended, None));
        self.target = target;
        offset
    }
}

/// Scroll commands and layout changes publish the same retained view transform.
#[derive(Default)]
pub(super) struct Scroll {
    pub offset: StateCell<f32>,
    state: RefCell<State>,
    wheel_motion: RefCell<Option<AnimationHandle>>,
}

impl Scroll {
    pub fn maximum(&self) -> f32 {
        self.state.borrow().geometry.maximum
    }

    pub fn is_rtl(&self) -> bool {
        self.state.borrow().geometry.direction.is_rtl()
    }

    pub fn relative_to(&self, physical_delta: f32) -> f32 {
        let sign = if self.is_rtl() { 1. } else { -1. };
        self.offset.get_val() + physical_delta * sign
    }

    pub fn key_step(&self, right: bool) -> bool {
        let current = self.offset.get_val();
        let mut state = self.state.borrow_mut();
        // Chromium's direction-only strategy visits the next point, even when the ordinary
        // fixed arrow step would end closer to the current point. Wide snap areas can pan.
        let step = if right == state.geometry.direction.is_rtl() {
            -40.
        } else {
            40.
        };
        let next = state
            .geometry
            .areas
            .iter()
            .filter_map(|area| {
                area.directional_offset(current, step, state.geometry.maximum)
                    .map(|offset| (offset, area.id))
            })
            .min_by(|(a, _), (b, _)| (a - current).abs().total_cmp(&(b - current).abs()));
        let (offset, target) = if let Some((offset, id)) = next {
            (offset, Some(id))
        } else if state.geometry.areas.is_empty() {
            ((current + step).clamp(0., state.geometry.maximum), None)
        } else {
            return false;
        };
        state.target = target;
        drop(state);
        self.interrupt_wheel();
        self.offset.set_if_changed(offset);
        offset != current
    }

    pub fn reveal_focus(&self, start: f32, end: f32, viewport: f32) -> bool {
        let current = self.offset.get_val();
        let visible = |offset| end > offset && start < offset + viewport;
        if visible(current) || start >= end || viewport <= 0. {
            return false;
        }
        let extent = (end - start).min(viewport);
        let intended = if end <= current {
            end - extent
        } else {
            start + extent - viewport
        };
        let mut state = self.state.borrow_mut();
        let geo = &state.geometry;
        let intended = intended.clamp(0., geo.maximum);
        let candidate = geo
            .areas
            .iter()
            .map(|area| (area.offset(intended, geo.maximum), area.id))
            .filter(|(offset, _)| visible(*offset))
            .min_by(|(a, _), (b, _)| (a - intended).abs().total_cmp(&(b - intended).abs()));
        let (offset, target) =
            candidate.map_or((intended, None), |(offset, id)| (offset, Some(id)));
        state.target = target;
        drop(state);
        self.interrupt_wheel();
        self.offset.set_if_changed(offset);
        offset != current
    }

    pub fn snap_to(&self, requested: f32) {
        self.interrupt_wheel();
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
        let in_flight =
            self.wheel_motion.borrow().is_some() && measured.direction == state.geometry.direction;
        std::mem::swap(&mut state.geometry, measured);
        let offset = if in_flight {
            // Preserve the active trajectory on resize. Only the new scroll range
            // constrains its samples. The selected item's new point applies on completion.
            current.min(state.geometry.maximum)
        } else {
            self.interrupt_wheel();
            state.resnap(current)
        };
        drop(state);
        self.offset.set_if_changed(offset);
        true
    }
}

#[cfg(test)]
mod keyboard_tests {
    use super::*;

    #[test]
    fn direction_only_keys_match_both_flows_and_pan_the_oversized_interval() {
        for direction in [Direction::Ltr, Direction::Rtl] {
            let model = Scroll::default();
            let mut measured = Geometry {
                direction,
                maximum: 434.,
                areas: [
                    Area::new(ElementId::new(1), 0., 120., 220.),
                    Area::new(ElementId::new(2), 132., 360., 220.),
                    Area::new(ElementId::new(3), 504., 150., 220.),
                ]
                .into(),
            };
            model.update_geometry(&mut measured);
            let towards_end = !direction.is_rtl();
            assert!(!model.key_step(!towards_end));
            for expected in [128., 168., 208., 248., 276., 434.] {
                assert!(model.key_step(towards_end));
                assert_eq!(model.offset.get_val(), expected, "{direction:?}");
            }
            assert!(!model.key_step(towards_end));
            for expected in [276., 236., 196., 156., 128., 0.] {
                assert!(model.key_step(!towards_end));
                assert_eq!(model.offset.get_val(), expected, "{direction:?}");
            }
        }
    }

    #[test]
    fn newly_focused_control_reveals_only_when_completely_outside() {
        let model = Scroll::default();
        model.update_geometry(&mut Geometry {
            maximum: 476.,
            areas: [0., 276., 552.]
                .into_iter()
                .enumerate()
                .map(|(index, start)| {
                    Area::new(ElementId::new(index as u64 + 1), start, 264., 340.)
                })
                .collect(),
            ..Default::default()
        });
        assert!(!model.reveal_focus(276., 540., 340.));
        assert!(model.reveal_focus(552., 816., 340.));
        assert_eq!(model.offset.get_val(), 476.);
        assert!(!model.reveal_focus(276., 540., 340.));
        assert!(model.reveal_focus(12., 52., 340.));
        assert_eq!(model.offset.get_val(), 0.);
    }

    #[test]
    fn without_a_snap_area_keys_scroll_the_normal_fixed_increment() {
        let model = Scroll::default();
        model.update_geometry(&mut Geometry {
            maximum: 64.,
            ..Default::default()
        });
        assert!(model.key_step(true));
        assert_eq!(model.offset.get_val(), 40.);
        assert!(model.key_step(true));
        assert_eq!(model.offset.get_val(), 64.);
        assert!(!model.key_step(true));
        assert!(model.key_step(false));
        assert_eq!(model.offset.get_val(), 24.);
    }
}
