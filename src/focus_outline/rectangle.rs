//! Retained rectangular auto outline with paint clipped to the originating viewport.
use super::{CORNER_RADIUS, STROKE_WIDTH};
use gfx_ui::{
    Color,
    build::{Recording, RecordingResultExt, RenderCtx},
    ids::ElementId,
    props::BorderRadius,
    rendering::backend::{
        Canvas, PaintColor, Radius, StrokeWidths,
        kurbo::{Affine, Rect},
    },
};
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct RectangleOutlineStyle {
    pub radius: BorderRadius,
    pub minimum_border: f32,
    pub offset: f32,
}

#[derive(Clone, Copy, PartialEq)]
struct Geometry {
    clip: Rect,
    ring: Color,
    style: RectangleOutlineStyle,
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
        style: RectangleOutlineStyle,
    ) -> Recording {
        let clip = Rect::new(0., 0., size.0.into(), size.1.into());
        if clip.width() <= 0. || clip.height() <= 0. {
            return Recording::Continue(());
        }
        let geometry = Geometry {
            clip,
            ring,
            style,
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

#[derive(Clone, Copy, Debug, PartialEq)]
struct Stroke {
    bounds: Rect,
    radius: BorderRadius,
}

fn strokes(clip: Rect, style: RectangleOutlineStyle) -> [Stroke; 2] {
    let inset = style.minimum_border.clamp(0., 1.);
    let offset = (style.offset.trunc() - inset).trunc();
    let corner = |radius: f32| {
        if radius > 0. {
            (radius + offset).max(CORNER_RADIUS as f32)
        } else {
            CORNER_RADIUS as f32
        }
    };
    let authored = style.radius;
    let inner = BorderRadius {
        top_left: corner(authored.top_left),
        top_right: corner(authored.top_right),
        bottom_left: corner(authored.bottom_left),
        bottom_right: corner(authored.bottom_right),
    };
    let outer_corner = |radius: f32| radius + (radius - CORNER_RADIUS as f32).clamp(0., 1.);
    let outer = BorderRadius {
        top_left: outer_corner(inner.top_left),
        top_right: outer_corner(inner.top_right),
        bottom_left: outer_corner(inner.bottom_left),
        bottom_right: outer_corner(inner.bottom_right),
    };
    let bounds = |offset: f32| {
        let offset = f64::from(offset);
        // A negative offset can collapse one axis independently of the other.
        let x = offset.max(-(clip.width() / 2.).floor());
        let y = offset.max(-(clip.height() / 2.).floor());
        Rect::new(clip.x0 - x, clip.y0 - y, clip.x1 + x, clip.y1 + y)
    };
    [
        Stroke {
            bounds: bounds(offset + 1.),
            radius: outer,
        },
        Stroke {
            bounds: bounds(offset),
            radius: inner,
        },
    ]
}

fn paint(geometry: Geometry) -> Canvas {
    let Geometry {
        clip,
        ring,
        style,
        scale,
    } = geometry;
    let mut canvas = Canvas::new(
        clip.width().ceil() as u32,
        clip.height().ceil() as u32,
        scale,
    );
    let widths = StrokeWidths::all(STROKE_WIDTH as f32);
    let ring = PaintColor::from_rgba8(ring.r, ring.g, ring.b, ring.a);
    for (stroke, color) in strokes(clip, style)
        .into_iter()
        .zip([PaintColor::WHITE, ring])
    {
        if stroke.bounds.width() > 0. && stroke.bounds.height() > 0. {
            let radius = Radius {
                top_left: stroke.radius.top_left,
                top_right: stroke.radius.top_right,
                bottom_left: stroke.radius.bottom_left,
                bottom_right: stroke.radius.bottom_right,
            };
            canvas.push_rect_stroke_widths(stroke.bounds, radius, widths, color);
        }
    }
    canvas
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::focus_outline::fit_css_rect;

    #[test]
    fn viewport_outline_snaps_both_edges_and_breaks_negative_half_ties_rightward() {
        let clip = Rect::new(0., 0., 200.25, 48.25);
        let fitted = fit_css_rect(clip, (-3.5, 10.25));
        assert_eq!(fitted, Rect::new(0.5, -0.25, 200.5, 48.75));
        assert_eq!(fitted, fit_css_rect(clip, (6.5, -9.75)));
    }

    #[test]
    fn authored_corners_follow_the_strokes_with_an_inset_border() {
        let clip = Rect::new(0., 0., 120., 50.);
        let [outer, inner] = strokes(
            clip,
            RectangleOutlineStyle {
                radius: BorderRadius {
                    top_left: 12.,
                    top_right: 6.,
                    bottom_left: 16.,
                    bottom_right: 2.,
                },
                minimum_border: 3.,
                offset: 0.,
            },
        );
        assert_eq!(inner.bounds, Rect::new(1., 1., 119., 49.));
        assert_eq!(outer.bounds, clip);
        assert_eq!(
            inner.radius,
            BorderRadius {
                top_left: 11.,
                top_right: 5.,
                bottom_left: 15.,
                bottom_right: 3.,
            }
        );
        assert_eq!(
            outer.radius,
            BorderRadius {
                top_left: 12.,
                top_right: 6.,
                bottom_left: 16.,
                bottom_right: 3.,
            }
        );
    }

    #[test]
    fn zero_corners_keep_the_minimum_and_negative_offsets_clamp_each_axis() {
        let clip = Rect::new(0., 0., 60., 9.);
        let style = RectangleOutlineStyle {
            radius: BorderRadius::default(),
            minimum_border: 0.,
            offset: -12.,
        };
        let [outer, inner] = strokes(clip, style);
        assert_eq!(inner.bounds, Rect::new(12., 4., 48., 5.));
        assert_eq!(outer.bounds, Rect::new(11., 4., 49., 5.));
        assert_eq!(inner.radius, BorderRadius::all(3.));
        assert_eq!(outer.radius, BorderRadius::all(3.));
        let [outer, inner] = strokes(
            clip,
            RectangleOutlineStyle {
                offset: 3.,
                ..style
            },
        );
        assert_eq!(inner.bounds, clip.inflate(3., 3.));
        assert_eq!(outer.bounds, clip.inflate(4., 4.));
    }
}
