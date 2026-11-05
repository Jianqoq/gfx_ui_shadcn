//! Source scroll-fade-b as an alpha mask over the complete ordinary viewport paint.
use gfx_ui::{
    build::{Recording, RecordingResultExt, RecordingScopeExt, RenderCtx},
    ids::ElementId,
    motion::Ease,
    rendering::backend::{
        Brush, Canvas, Compose, Mix, PaintColor, Radius, RetainedLayerDescriptor, RetainedNodeId,
        kurbo::{Affine, BezPath, Rect, Shape},
    },
};
use std::rc::Rc;

const REVEAL: f64 = 96.;
const EASE_IN_OUT: Ease = Ease::CubicBezier(0.42, 0., 0.58, 1.);

fn depth(height: f64, remaining: f64) -> f64 {
    if remaining <= 0. {
        return 0.;
    }
    let maximum = (height * 0.12).min(40.);
    if remaining >= REVEAL {
        return maximum;
    }
    let elapsed = 1. - remaining / REVEAL;
    maximum * (1. - EASE_IN_OUT.sample(elapsed).expect("finite scroll progress"))
}

#[derive(Clone, Copy, PartialEq)]
struct Geometry {
    rect: Rect,
    band: Rect,
    scale: f32,
}

struct Mask {
    geometry: Geometry,
    viewport_path: BezPath,
    gradient: Rc<Canvas>,
}

impl Mask {
    fn new(geometry: Geometry) -> Self {
        let Geometry { rect, band, scale } = geometry;
        let mut canvas = Canvas::new(
            rect.width().ceil() as u32,
            rect.height().ceil() as u32,
            scale,
        );
        // Fill and blend across the viewport. An antialiased clip at the start of the ramp
        // attenuates the source alpha where it should still be opaque and draws a seam.
        // Equal corner values give a linear ramp with no sampled color lookup.
        canvas.push_rect(
            rect,
            Radius::ZERO,
            Brush::four_corner(
                band,
                [
                    PaintColor::BLACK,
                    PaintColor::BLACK,
                    PaintColor::TRANSPARENT,
                    PaintColor::TRANSPARENT,
                ],
            ),
        );
        Self {
            geometry,
            viewport_path: rect.to_path(0.1),
            gradient: Rc::new(canvas),
        }
    }

    fn apply(
        &self,
        ctx: &mut RenderCtx,
        owner: ElementId,
        revision: u64,
        transform: Affine,
    ) -> Recording {
        let id = owner.retained(18);
        if !ctx
            .begin_retained_layer(
                id,
                revision,
                RetainedLayerDescriptor::Blend {
                    path: self.viewport_path.clone(),
                    transform,
                    tolerance: 0.1,
                    mix: Mix::Normal,
                    compose: Compose::DestIn,
                },
            )
            .recording()?
        {
            ctx.target_canvas.push_blend_layer(
                self.viewport_path.clone(),
                transform,
                0.1,
                Mix::Normal,
                Compose::DestIn,
            );
        }
        ctx.append_cached_scene(owner.retained(19), &self.gradient, transform)
            .recording()
            .finish_scope(|| end_layer(ctx, id))
    }
}

#[derive(Default)]
pub(super) struct BottomFade {
    mask: Option<Mask>,
    transform: Option<Affine>,
    revision: u64,
}

impl BottomFade {
    pub(super) fn render(
        &mut self,
        ctx: &mut RenderCtx,
        owner: ElementId,
        (width, height): (f32, f32),
        transform: Affine,
        remaining: f64,
        draw: impl FnOnce(&mut RenderCtx) -> Recording,
    ) -> Recording {
        let height = f64::from(height);
        let width = f64::from(width);
        let fade_start = height - depth(height, remaining);
        if width <= 0. || fade_start >= height {
            return draw(ctx);
        }
        let geometry = Geometry {
            rect: Rect::new(0., 0., width, height),
            band: Rect::new(0., fade_start, width, height),
            scale: ctx.target_canvas.scale_factor(),
        };
        let geometry_changed = self
            .mask
            .as_ref()
            .is_none_or(|mask| mask.geometry != geometry);
        if geometry_changed {
            self.mask = Some(Mask::new(geometry));
        }
        if geometry_changed || self.transform != Some(transform) {
            self.transform = Some(transform);
            self.revision = self.revision.wrapping_add(1);
        }
        let mask = self.mask.as_ref().unwrap();
        let isolate = owner.retained(17);
        // Destination-in sees only this viewport. The backing scene and sibling buttons keep
        // their own alpha. The gradient is fully opaque above its fade band.
        if !ctx
            .begin_retained_layer(
                isolate,
                self.revision,
                RetainedLayerDescriptor::Isolate {
                    path: mask.viewport_path.clone(),
                    transform,
                    tolerance: 0.1,
                },
            )
            .recording()?
        {
            ctx.target_canvas
                .push_isolate_layer(mask.viewport_path.clone(), transform, 0.1);
        }
        let output = match draw(ctx) {
            Recording::Continue(()) => mask.apply(ctx, owner, self.revision, transform),
            stopped => stopped,
        };
        output.finish_scope(|| end_layer(ctx, isolate))
    }
}

fn end_layer(ctx: &mut RenderCtx, id: RetainedNodeId) -> gfx_ui::errors::Result<()> {
    if !ctx.end_retained_layer(id)? {
        ctx.target_canvas.pop_layer();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fade_uses_the_browser_scroll_linked_curve_and_both_size_limits() {
        // Chromium computed style in the pinned fixture reports these fade fractions.
        for (remaining, fraction) in [
            (0., 0.),
            (1., 0.000206006),
            (24., 0.129162),
            (48., 0.5),
            (72., 0.870838),
            (96., 1.),
            (352., 1.),
        ] {
            assert!((depth(240., remaining) - 28.8 * fraction).abs() < 0.00005);
            assert!((depth(360., remaining) - 40. * fraction).abs() < 0.00005);
        }
    }

    #[test]
    fn short_overflow_starts_inside_the_fixed_reveal_range() {
        assert!((depth(560., 32.) - 40. * 0.231775).abs() < 0.00005);
        assert_eq!(depth(650., 0.), 0.);
        assert!(depth(240., 0.5) > 0.);
    }
}
