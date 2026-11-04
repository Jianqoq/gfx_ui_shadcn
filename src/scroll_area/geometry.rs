//! Fractional paint geometry and the pinned source's separate DOM pointer geometry.
use super::{ScrollAreaSnapshot, ScrollOrientation};
use crate::direction::Direction;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct BarGeometry {
    pub rail: (f32, f32, f32, f32),
    pub thumb: (f32, f32, f32, f32),
    pub maximum: f32,
}
impl BarGeometry {
    pub fn calculate(
        s: ScrollAreaSnapshot,
        frame: (f32, f32, f32, f32),
        axis: ScrollOrientation,
        horizontal: bool,
    ) -> Self {
        let (x, y, w, h) = frame;
        let (ox, oy) = s.has_overflow();
        let corner = if ox && oy && horizontal { 10. } else { 0. };
        let (v, c, o, span) = match axis {
            ScrollOrientation::Vertical => (s.viewport.1, s.content.1, s.offset.1, h),
            ScrollOrientation::Horizontal => {
                (s.viewport.0, s.content.0, s.offset.0, (w - corner).max(0.))
            }
        };
        let usable = (span - 2.).max(0.);
        // f64 ratio avoids overflow for otherwise-valid finite f32 content extents.
        let length = if c > v && v > 0. {
            (f64::from(span.min((v - 2.).max(0.))) * f64::from(v) / f64::from(c)) as f32
        } else {
            0.
        }
        .max(16.);
        let travel = (usable - length).max(0.);
        let maximum = (c - v).max(0.);
        let ratio = if maximum > 0. { o / maximum } else { 0. };
        let position = travel
            * if axis == ScrollOrientation::Horizontal && s.direction == Direction::Rtl {
                1. - ratio
            } else {
                ratio
            };
        match axis {
            ScrollOrientation::Vertical => Self {
                rail: (
                    if s.direction == Direction::Rtl {
                        x
                    } else {
                        x + (w - 10.).max(0.)
                    },
                    y,
                    10.,
                    span,
                ),
                thumb: (2., 1. + position, 7., length),
                maximum,
            },
            ScrollOrientation::Horizontal => Self {
                rail: (
                    x + if s.direction == Direction::Rtl {
                        corner
                    } else {
                        0.
                    },
                    y + (h - 10.).max(0.),
                    span,
                    10.,
                ),
                thumb: (1. + position, 2., length, 7.),
                maximum,
            },
        }
    }
    /// Source pointer geometry uses rounded DOM offset dimensions, unlike fractional thumb paint.
    pub fn input_travel(self, axis: ScrollOrientation) -> f32 {
        let (span, length) = if axis == ScrollOrientation::Vertical {
            (self.rail.3, self.thumb.3)
        } else {
            (self.rail.2, self.thumb.2)
        };
        (span.round() - length.round() - 2.).max(0.)
    }
    pub fn offset_at(self, point: f32, axis: ScrollOrientation, rtl: bool) -> f32 {
        let length = if axis == ScrollOrientation::Vertical {
            self.thumb.3
        } else {
            self.thumb.2
        };
        let travel = self.input_travel(axis);
        let fraction = if travel > 0. {
            ((point - 2. - length.round() * 0.5) / travel).clamp(0., 1.)
        } else {
            0.
        };
        self.maximum
            * if axis == ScrollOrientation::Horizontal && rtl {
                1. - fraction
            } else {
                fraction
            }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn horizontal_corner_uses_the_smaller_of_rail_span_and_padded_viewport() {
        let s = ScrollAreaSnapshot {
            viewport: (238., 158.),
            content: (360., 520.),
            ..Default::default()
        };
        let g =
            BarGeometry::calculate(s, (0., 0., 238., 158.), ScrollOrientation::Horizontal, true);
        // The pinned source uses min(offsetWidth, viewportWidth - totalPadding), not railWidth - padding.
        assert!((g.thumb.2 - 228. * 238. / 360.).abs() < 0.0001);
    }
    #[test]
    fn kept_mounted_track_without_overflow_has_the_source_minimum_thumb() {
        let s = ScrollAreaSnapshot {
            viewport: (100., 100.),
            content: (100., 100.),
            ..Default::default()
        };
        let g = BarGeometry::calculate(s, (0., 0., 100., 100.), ScrollOrientation::Vertical, false);
        assert_eq!(g.thumb, (2., 1., 7., 16.));
        assert_eq!(g.maximum, 0.);
    }
    #[test]
    fn source_track_click_uses_both_padding_edges_and_the_dom_offset_height() {
        let s = ScrollAreaSnapshot {
            viewport: (238., 158.),
            content: (238., 520.),
            ..Default::default()
        };
        let g = BarGeometry::calculate(s, (0., 0., 238., 158.), ScrollOrientation::Vertical, false);
        // Pinned Base UI uses offsetHeight (47), not the fractional painted height (47.4).
        let expected = (35. - 47. / 2. - 2.) / (158. - 47. - 2.) * 362.;
        assert!((g.offset_at(35., ScrollOrientation::Vertical, false) - expected).abs() < 0.0001);
    }
    #[test]
    fn source_thumb_ratio_padding_and_minimum_are_not_integer_quantized() {
        let s = ScrollAreaSnapshot {
            viewport: (200., 100.),
            content: (200., 400.),
            offset: (0., 150.),
            ..Default::default()
        };
        let g = BarGeometry::calculate(s, (0., 0., 200., 100.), ScrollOrientation::Vertical, false);
        assert_eq!(g.rail, (190., 0., 10., 100.));
        assert_eq!(g.thumb, (2., 37.75, 7., 24.5));
        let pointer = (50. - 25. / 2. - 2.) / (100. - 25. - 2.) * 300.;
        assert!((g.offset_at(50., ScrollOrientation::Vertical, false) - pointer).abs() < 0.0001);
        let g = BarGeometry::calculate(
            ScrollAreaSnapshot {
                content: (200., f32::MAX),
                ..s
            },
            (0., 0., 200., 100.),
            ScrollOrientation::Vertical,
            false,
        );
        assert_eq!(g.thumb.3, 16.);
        assert!(g.input_travel(ScrollOrientation::Vertical).is_finite());
    }
    #[test]
    fn rtl_reverses_only_horizontal_motion_and_moves_vertical_track_to_inline_end() {
        let s = ScrollAreaSnapshot {
            viewport: (100., 100.),
            content: (400., 400.),
            direction: Direction::Rtl,
            ..Default::default()
        };
        let g =
            BarGeometry::calculate(s, (1., 1., 100., 100.), ScrollOrientation::Horizontal, true);
        assert_eq!(g.rail, (11., 91., 90., 10.));
        assert_eq!(g.thumb.0, 66.5);
        assert_eq!(
            g.offset_at(-100., ScrollOrientation::Horizontal, true),
            300.
        );
        assert_eq!(g.offset_at(1000., ScrollOrientation::Horizontal, true), 0.);
        assert_eq!(
            BarGeometry::calculate(s, (1., 1., 100., 100.), ScrollOrientation::Vertical, true).rail,
            (1., 1., 10., 100.)
        );
        assert_eq!(s.translation(), (-300., -0.));
    }
}
