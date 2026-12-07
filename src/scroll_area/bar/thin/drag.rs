//! Capture the pointer and pre-press scroll position for native thin rails.
use super::Rail;
use crate::scroll_area::bar::RailPoint;

const SNAP_GUTTER_WIDTHS: f64 = 8.0;

#[derive(Clone, Copy)]
pub(in crate::scroll_area::bar) struct Drag {
    along: f64,
    anchor: f32,
    origin: f32,
    ratio: f64,
    rtl: bool,
}

impl Drag {
    pub(super) fn new(rail: Rail, along: f32, anchor: f32, origin: f32) -> Self {
        Self {
            along: f64::from(along),
            anchor,
            origin,
            ratio: ratio(rail),
            rtl: rail.rtl,
        }
    }

    pub fn update(
        &mut self,
        rail: Rail,
        point: RailPoint,
        snap_back: bool,
        current_offset: impl FnOnce() -> anyhow::Result<Option<f32>>,
    ) -> anyhow::Result<Option<f32>> {
        let cross = f64::from(rail.cross);
        let gutter = cross * SNAP_GUTTER_WIDTHS;
        if snap_back && cross > 0.0 && (point.across < -gutter || point.across > cross + gutter) {
            // Keep the anchor while outside the gutter. Shift capture has a distinct
            // pre-jump origin, so reentry can restore movement without repeating the jump.
            return Ok(Some(rail.clamp_offset(f64::from(self.origin))));
        }
        let ratio = ratio(rail);
        if ratio != self.ratio || rail.rtl != self.rtl {
            // The painted travel can change while captured. Use the visible offset as
            // the next anchor, so the first move with new geometry cannot jump.
            if let Some(offset) = current_offset()? {
                self.along = point.along;
                self.anchor = offset;
                self.ratio = ratio;
                self.rtl = rail.rtl;
            }
            return Ok(None);
        }
        Ok((ratio > 0.0).then(|| {
            rail.clamp_offset(f64::from(self.anchor) + (point.along - self.along) * ratio)
        }))
    }
}

fn ratio(rail: Rail) -> f64 {
    if rail.travel > 0.0 {
        f64::from(rail.maximum) / f64::from(rail.travel)
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snap_back_uses_cross_axis_gutter_and_preserves_the_shift_anchor() {
        let rail = Rail {
            maximum: 780.,
            travel: 78.,
            cross: 10.,
            ..Default::default()
        };
        let mut drag = Drag::new(rail, 40., 300., 75.);
        let mut at = |along, across, enabled| {
            drag.update(
                rail,
                RailPoint { along, across },
                enabled,
                || unreachable!(),
            )
            .unwrap()
        };
        assert_eq!(at(46.25, -80., true), Some(362.5));
        assert_eq!(at(46.25, 90., true), Some(362.5));
        assert_eq!(at(46.25, -80.01, true), Some(75.));
        assert_eq!(at(46.25, 90.01, true), Some(75.));
        assert_eq!(at(46.25, 95., false), Some(362.5));
        assert_eq!(at(46.25, 5., true), Some(362.5));
        assert_eq!(at(200., 5., true), Some(780.));
    }

    #[test]
    fn a_changed_painted_travel_rebases_without_losing_the_original_scroll_position() {
        let rail = Rail {
            maximum: 800.,
            travel: 80.,
            cross: 10.,
            rtl: true,
            ..Default::default()
        };
        let mut drag = Drag::new(rail, 30., -200., -200.);
        let resized = Rail {
            travel: 160.,
            ..rail
        };
        let mut move_to = |rail, along, across, painted: Option<f32>| {
            drag.update(rail, RailPoint { along, across }, true, || {
                Ok(Some(painted.expect("offset is read only to rebase")))
            })
            .unwrap()
        };
        assert_eq!(move_to(rail, 35., 5., None), Some(-150.));
        assert_eq!(move_to(resized, 36., 5., Some(-150.)), None);
        assert_eq!(move_to(resized, 46., 5., None), Some(-100.));
        assert_eq!(move_to(resized, 46., 95., None), Some(-200.));
    }
}
