//! Source main-axis scroll math. Placement, cross-axis size, borders and padding belong to Taffy.
/// Blink's signed scroll property assignment rounds in logical pixels, with ties toward +∞.
pub(super) fn round_scroll_offset(offset: f64) -> f64 {
    (offset + 0.5).floor()
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct BarGeometry {
    pub span: f32,
    pub length: f32,
    pub padding: f32,
    pub margin: f32,
    pub maximum: f32,
}
impl BarGeometry {
    pub fn calculate(
        viewport: f32,
        content: f32,
        span: f32,
        padding: f32,
        margin: f32,
    ) -> anyhow::Result<Self> {
        anyhow::ensure!(
            [viewport, content, span, padding]
                .into_iter()
                .all(|v| v.is_finite() && v >= 0.)
                && margin.is_finite(),
            "Scroll geometry requires finite nonnegative extents and finite margins"
        );
        let maximum = (content - viewport).max(0.);
        let next = if maximum > 0. { viewport } else { 0. };
        let ratio = if content > 0. {
            f64::from(viewport) / f64::from(content)
        } else {
            0.
        };
        let ideal = f64::from(next) - f64::from(padding) - f64::from(margin);
        let length = (f64::from(span).min(ideal) * ratio).max(16.);
        anyhow::ensure!(
            length <= f64::from(f32::MAX),
            "Scroll thumb exceeds the native coordinate range"
        );
        Ok(Self {
            span,
            length: length as f32,
            padding,
            margin,
            maximum,
        })
    }
    pub fn visual_offset(self, offset: f32, rtl: bool) -> f32 {
        let travel = (self.span - self.length - self.padding - self.margin).max(0.);
        let ratio = if self.maximum > 0. {
            offset / self.maximum
        } else {
            0.
        };
        // Source transforms clamp signed CSS scrollLeft according to Viewport's context.
        let offset = travel * ratio;
        if rtl {
            offset.clamp(-travel, 0.)
        } else {
            offset.clamp(0., travel)
        }
    }
    /// DOM pointer math rounds offset dimensions; painted lengths remain fractional.
    pub fn input_travel(self) -> f32 {
        (self.span.round() - self.length.round() - self.padding - self.margin).max(0.)
    }
    /// Unclamped source track target. Only the viewport knows its CSS coordinate bounds;
    /// early positive clamping loses valid movement when CSS and behavior directions differ.
    pub fn offset_at(self, point: f32, rtl: bool) -> f32 {
        let travel = self.input_travel();
        let fraction = if travel > 0. {
            (point - self.padding - self.length.round() * 0.5 + self.margin * 0.5) / travel
        } else {
            0.
        };
        self.maximum * if rtl { 1. - fraction } else { fraction }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scroll_offsets_round_to_logical_pixels_with_signed_half_ties() {
        for (input, expected) in [(-6.51, -7.), (-6.5, -6.), (-0.5, 0.), (0.5, 1.), (6.5, 7.)] {
            assert_eq!(round_scroll_offset(input), expected);
        }
    }
    #[test]
    fn horizontal_corner_uses_the_smaller_of_rail_span_and_padded_viewport() {
        let g = BarGeometry::calculate(238., 360., 228., 2., 0.).unwrap();
        assert!((g.length - 228. * 238. / 360.).abs() < 0.0001);
    }
    #[test]
    fn kept_mounted_track_without_overflow_has_the_source_minimum_thumb() {
        let g = BarGeometry::calculate(100., 100., 100., 2., 0.).unwrap();
        assert_eq!(g.length, 16.);
        assert_eq!(g.maximum, 0.);
    }
    #[test]
    fn source_track_click_uses_both_padding_edges_and_the_dom_offset_height() {
        let g = BarGeometry::calculate(158., 520., 158., 2., 0.).unwrap();
        let expected = (35. - 47. / 2. - 2.) / (158. - 47. - 2.) * 362.;
        assert!((g.offset_at(35., false) - expected).abs() < 0.0001);
    }
    #[test]
    fn source_thumb_ratio_padding_and_minimum_are_not_integer_quantized() {
        let g = BarGeometry::calculate(100., 400., 100., 2., 0.).unwrap();
        assert_eq!(g.length, 24.5);
        assert_eq!(g.visual_offset(150., false), 36.75);
        let expected = (50. - 25. / 2. - 2.) / (100. - 25. - 2.) * 300.;
        assert!((g.offset_at(50., false) - expected).abs() < 0.0001);
        let huge = BarGeometry::calculate(100., f32::MAX, 100., 2., 0.).unwrap();
        assert_eq!(huge.length, 16.);
        assert!(huge.input_travel().is_finite());
    }
    #[test]
    fn rtl_changes_raw_click_direction_and_the_viewport_owns_final_clamping() {
        let g = BarGeometry::calculate(100., 400., 90., 2., 0.).unwrap();
        assert_eq!(g.length, 22.5);
        assert_eq!(g.visual_offset(-300., true), -65.5);
        assert!(g.offset_at(-100., true) > g.maximum);
        assert!(g.offset_at(1000., true) < 0.);
    }
    #[test]
    fn authored_padding_and_margins_participate_in_size_and_pointer_mapping() {
        let g = BarGeometry::calculate(180., 900., 180., 6., 4.).unwrap();
        assert_eq!(g.length, 34.);
        assert_eq!(g.input_travel(), 136.);
        assert_eq!(g.visual_offset(720., false), 136.);
        let expected = (70. - 6. - 17. + 2.) / 136. * 720.;
        assert!((g.offset_at(70., false) - expected).abs() < 0.0001);
        assert!(BarGeometry::calculate(100., 400., 100., f32::NAN, 0.).is_err());
        assert!(BarGeometry::calculate(100., 400., -1., 2., 0.).is_err());
    }
}
