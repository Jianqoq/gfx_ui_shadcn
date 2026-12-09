//! CSS ring and shadow-xs share one paint track and keep independent layer geometry.
use super::{ColorRamp, Value};
use crate::theme::alpha;
use gfx_ui::{
    Color,
    props::{RectShadow, RectShadowLayer},
};

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct RingShadows {
    spread: f32,
    ring: Color,
    elevation: f32,
    outline: Color,
}

impl RingShadows {
    pub(crate) fn target(ring: Color, focused: bool, outline: bool) -> Self {
        Self {
            spread: if focused { 3.0 } else { 0.0 },
            ring,
            elevation: if outline { 1.0 } else { 0.0 },
            outline: if outline {
                alpha(Color::BLACK, 0.05)
            } else {
                Color::TRANSPARENT
            },
        }
    }

    pub(crate) fn ring(self) -> (f32, Color) {
        (self.spread, self.ring)
    }

    pub(crate) fn layers(self) -> Vec<RectShadowLayer> {
        let ring = self.spread > 0.0 && self.ring.a != 0;
        let outline = self.outline.a != 0;
        let mut layers = Vec::with_capacity(usize::from(ring) + usize::from(outline));
        if ring {
            layers.push(RectShadowLayer::new(
                RectShadow::new(0.0, 0.0, 0.0).outer().spread(self.spread),
                self.ring,
            ));
        }
        if outline {
            // CSS shadow-xs interpolates the 1px y offset and 2px blur diameter together.
            layers.push(RectShadowLayer::new(
                RectShadow::new(0.0, self.elevation, self.elevation).outer(),
                self.outline,
            ));
        }
        layers
    }
}

impl Value for RingShadows {
    type Ramp = ((f32, f32), ColorRamp, (f32, f32), ColorRamp);

    fn prepare(start: Self, end: Self) -> Self::Ramp {
        (
            f32::prepare(start.spread, end.spread),
            Color::prepare(start.ring, end.ring),
            f32::prepare(start.elevation, end.elevation),
            Color::prepare(start.outline, end.outline),
        )
    }

    fn sample((spread, ring, elevation, outline): Self::Ramp, progress: f32) -> Self {
        Self {
            spread: f32::sample(spread, progress),
            ring: Color::sample(ring, progress),
            elevation: f32::sample(elevation, progress),
            outline: Color::sample(outline, progress),
        }
    }
}
