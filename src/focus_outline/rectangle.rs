//! Retained rectangular auto outline with paint clipped to the originating viewport.
use super::{CORNER_RADIUS, STROKE_WIDTH};
use gfx_ui::{
    Color,
    build::{Recording, RecordingResultExt, RenderCtx},
    ids::ElementId,
    rendering::backend::{
        Canvas, PaintColor, Radius, StrokeWidths,
        kurbo::{Affine, Rect},
    },
};
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq)]
struct Geometry {
    clip: Rect,
    ring: Color,
    scale: f32,
}

#[derive(Default)]
pub(crate) struct RectangleOutline {
    cache: Option<(Geometry, Rc<Canvas>)>,
}
impl RectangleOutline {
    pub fn render(
        &mut self,
        ctx: &mut RenderCtx,
        owner: ElementId,
        size: (f32, f32),
        transform: Affine,
        ring: Color,
    ) -> Recording {
        let clip = Rect::new(0., 0., size.0.into(), size.1.into());
        if clip.width() <= 0. || clip.height() <= 0. {
            return Recording::Continue(());
        }
        let geometry = Geometry {
            clip,
            ring,
            scale: ctx.target_canvas.scale_factor(),
        };
        if self.cache.as_ref().is_none_or(|(key, _)| *key != geometry) {
            self.cache = Some((geometry, Rc::new(paint(geometry))));
        }
        let (_, canvas) = self.cache.as_ref().unwrap();
        ctx.append_cached_scene(owner.retained(31), canvas, transform)
            .recording()
    }
}

fn paint(geometry: Geometry) -> Canvas {
    let Geometry { clip, ring, scale } = geometry;
    let mut canvas = Canvas::new(
        clip.width().ceil() as u32,
        clip.height().ceil() as u32,
        scale,
    );
    canvas.push_clip_sdf_rect_layer(clip, Radius::ZERO);
    let radius = Radius::all(CORNER_RADIUS as f32);
    let widths = StrokeWidths::all(STROKE_WIDTH as f32);
    // Zero outline offset places the inner stroke on the border box. The white outer
    // stroke sits one logical pixel farther out and still contributes on rounded corners.
    canvas.push_rect_stroke_widths(clip.inflate(1., 1.), radius, widths, PaintColor::WHITE);
    canvas.push_rect_stroke_widths(
        clip,
        radius,
        widths,
        PaintColor::from_rgba8(ring.r, ring.g, ring.b, ring.a),
    );
    canvas.pop_layer();
    canvas
}

#[cfg(test)]
mod tests {
    use super::Rect;
    use crate::focus_outline::fit_css_rect;

    #[test]
    fn viewport_outline_snaps_both_edges_and_breaks_negative_half_ties_rightward() {
        let clip = Rect::new(0., 0., 200.25, 48.25);
        let fitted = fit_css_rect(clip, (-3.5, 10.25));
        assert_eq!(fitted, Rect::new(0.5, -0.25, 200.5, 48.75));
        assert_eq!(fitted, fit_css_rect(clip, (6.5, -9.75)));
    }
}
