//! Retained native auto-outline paint from prepared font fragments, independent of glyph layout.
mod path;
mod rectangle;
mod region;
mod surface;
pub(crate) use rectangle::{RectangleOutline, RectangleOutlineStyle};
pub use surface::FocusOutline;

const CORNER_RADIUS: f64 = 3.;
const STROKE_WIDTH: f64 = 2.;

pub(crate) fn fit_css_rect(rect: Rect, origin: (f64, f64)) -> Rect {
    // CSS paints both edges from the layout pixel grid, including negative half-pixel ties.
    let fit = |point: f64, origin: f64| (point + origin + 0.5).floor() - origin;
    Rect::new(
        fit(rect.x0, origin.0),
        fit(rect.y0, origin.1),
        fit(rect.x1, origin.0),
        fit(rect.y1, origin.1),
    )
}
use crate::{bindings::Bindings, theme::Theme};
use gfx_ui::{
    Color,
    elements::{
        Icon, IconBrush, IconDrawCommand, IconDrawList, IconLineCap, IconLineJoin, IconPath,
    },
    lib::peniko::kurbo::Rect,
    var::State,
};
#[derive(Clone, PartialEq)]
struct Geometry {
    bounds: Rect,
    inner: IconPath,
    outer: IconPath,
}
impl Default for Geometry {
    fn default() -> Self {
        Self {
            bounds: Rect::ZERO,
            inner: IconPath::new(Vec::new()),
            outer: IconPath::new(Vec::new()),
        }
    }
}
impl Geometry {
    fn new(fragments: &[(f32, f32, f32, f32)], phase: (f64, f64)) -> anyhow::Result<Self> {
        let mut rects = Vec::with_capacity(fragments.len());
        for &(x, y, w, h) in fragments {
            anyhow::ensure!(
                [x, y, w, h].into_iter().all(f32::is_finite) && w >= 0. && h >= 0.,
                "Outline fragments must be finite nonnegative boxes"
            );
            // Auto outlines fit each layout fragment's edges before the complete content affine.
            // Glyph geometry and pointer/selection bounds remain fractional and unchanged.
            // Browser layout rounding breaks half ties towards positive infinity. Language
            // round() expands a box straddling zero and changes it under integer translations.
            let r = fit_css_rect(
                Rect::new(
                    f64::from(x),
                    f64::from(y),
                    f64::from(x) + f64::from(w),
                    f64::from(y) + f64::from(h),
                ),
                phase,
            );
            if r.width() > 0. && r.height() > 0. {
                rects.push(r);
            }
        }
        if rects.is_empty() {
            return Ok(Self::default());
        }
        let bounds = rects
            .iter()
            .copied()
            .reduce(|a, b| a.union(b))
            .unwrap()
            .inflate(3., 3.);
        let limit = f64::from(f32::MAX);
        anyhow::ensure!(
            [
                bounds.x0,
                bounds.y0,
                bounds.x1,
                bounds.y1,
                bounds.width(),
                bounds.height()
            ]
            .into_iter()
            .all(|v| v.is_finite() && v.abs() <= limit),
            "Outline geometry exceeds the renderer coordinate range"
        );
        let inner = path::rounded(&region::contours(
            &rects.iter().map(|r| r.inflate(1., 1.)).collect::<Vec<_>>(),
        )?);
        let outer = path::rounded(&region::contours(
            &rects.iter().map(|r| r.inflate(2., 2.)).collect::<Vec<_>>(),
        )?);
        Ok(Self {
            bounds,
            inner,
            outer,
        })
    }
    fn draws(&self, color: Color) -> IconDrawList {
        if self.inner.0.is_empty() {
            return IconDrawList::default();
        }
        let stroke = |path: IconPath, color: Color| IconDrawCommand::StrokePath {
            path,
            width: STROKE_WIDTH,
            line_cap: IconLineCap::Round,
            line_join: IconLineJoin::Round,
            brush: IconBrush::solid([color.r, color.g, color.b, color.a]),
        };
        // The pinned source changes Neutral colors in dark mode, not CSS color-scheme.
        // Its native auto outline therefore retains a white outer stroke in both token modes.
        IconDrawList::new(vec![
            stroke(self.outer.clone(), Color::WHITE),
            stroke(self.inner.clone(), color),
        ])
    }
}
pub(crate) struct AutoOutline {
    geometry: State<Geometry>,
    fragments: Vec<(f32, f32, f32, f32)>,
    phase: (f64, f64),
}
impl Default for AutoOutline {
    fn default() -> Self {
        Self {
            geometry: State::new(Geometry::default()),
            fragments: Vec::new(),
            phase: (0., 0.),
        }
    }
}
impl AutoOutline {
    pub fn bind(&self, icon: &mut Icon, bindings: &Bindings, theme: &Theme) {
        let geometry = self.geometry.clone();
        let tokens = theme.tokens.clone();
        icon.draws(
            bindings.value([geometry.dependency(), tokens.dependency()], move || {
                geometry
                    .get_ref()
                    .draws(crate::theme::alpha(tokens.get_val().ring, 0.5))
            }),
        );
    }
    pub fn prepare(
        &mut self,
        icon: &mut Icon,
        fragments: &[(f32, f32, f32, f32)],
        origin: (f64, f64),
    ) -> anyhow::Result<Rect> {
        anyhow::ensure!(
            origin.0.is_finite() && origin.1.is_finite(),
            "Outline layout origin must be finite"
        );
        let phase = (origin.0 - origin.0.floor(), origin.1 - origin.1.floor());
        if self.fragments == fragments && self.phase == phase {
            return Ok(self.geometry.get_ref().bounds);
        }
        let geometry = Geometry::new(fragments, phase)?;
        let bounds = geometry.bounds;
        if !bounds.is_zero_area() {
            icon.view_box(bounds);
        }
        self.geometry.set_if_changed(geometry);
        self.fragments.clear();
        self.fragments.extend_from_slice(fragments);
        self.phase = phase;
        Ok(bounds)
    }
}
#[cfg(test)]
mod tests;
