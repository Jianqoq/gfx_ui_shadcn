//! Native paint for the shared shadcn scroll-fade utility.
use gfx_ui::{
    build::{Recording, RecordingResultExt, RecordingScopeExt, RenderCtx},
    ids::ElementId,
    motion::Ease,
    props::BorderRadius,
    rendering::backend::{
        Brush, Canvas, Compose, Mix, PaintColor, Radius, RetainedLayerDescriptor, RetainedNodeId,
        kurbo::{Affine, BezPath, Rect, RoundedRect, Shape},
    },
};
use std::rc::Rc;

pub(crate) const REVEAL: f32 = 96.;
const CURVE_TOLERANCE: f64 = 0.01;
const EASE_IN_OUT: Ease = Ease::CubicBezier(0.42, 0., 0.58, 1.);

pub(crate) struct View {
    pub size: (f32, f32),
    pub transform: Affine,
    /// The border box clips the completed masked surface, including its decorations.
    pub border_clip: Option<BorderRadius>,
    pub vertical: bool,
    pub start: f32,
    pub end: f32,
}
#[derive(Clone, Copy, PartialEq)]
struct Geometry {
    rect: Rect,
    border_clip: Option<BorderRadius>,
    vertical: bool,
    start: f64,
    end: f64,
    scale: f32,
}
impl Geometry {
    fn extent(self) -> f64 {
        if self.vertical {
            self.rect.height()
        } else {
            self.rect.width()
        }
    }
    fn segment(self, a: f64, b: f64) -> Rect {
        if self.vertical {
            Rect::new(0., a, self.rect.width(), b)
        } else {
            Rect::new(a, 0., b, self.rect.height())
        }
    }
    fn ramp(self, from: PaintColor, to: PaintColor) -> [PaintColor; 4] {
        if self.vertical {
            [from, from, to, to]
        } else {
            [from, to, to, from]
        }
    }
}
struct Mask {
    geometry: Geometry,
    path: BezPath,
    border_clip: Option<BezPath>,
    paint: Rc<Canvas>,
}
impl Mask {
    fn new(g: Geometry) -> Self {
        let mut canvas = Canvas::new(
            g.rect.width().ceil() as u32,
            g.rect.height().ceil() as u32,
            g.scale,
        );
        let end = g.extent() - g.end;
        for (start, stop, from, to) in [
            (0., g.start, PaintColor::TRANSPARENT, PaintColor::BLACK),
            (g.start, end, PaintColor::BLACK, PaintColor::BLACK),
            (end, g.extent(), PaintColor::BLACK, PaintColor::TRANSPARENT),
        ] {
            if stop <= start {
                continue;
            }
            let band = g.segment(start, stop);
            canvas.push_rect(
                band,
                Radius::ZERO,
                Brush::four_corner(band, g.ramp(from, to)),
            );
        }
        Self {
            geometry: g,
            path: g.rect.to_path(CURVE_TOLERANCE),
            border_clip: g
                .border_clip
                .filter(|r| *r != BorderRadius::default())
                .map(|r| {
                    RoundedRect::from_rect(
                        g.rect,
                        (
                            f64::from(r.top_left),
                            f64::from(r.top_right),
                            f64::from(r.bottom_right),
                            f64::from(r.bottom_left),
                        ),
                    )
                    .to_path(CURVE_TOLERANCE)
                }),
            paint: Rc::new(canvas),
        }
    }
}

#[derive(Default)]
pub(crate) struct ScrollFade {
    mask: Option<Mask>,
    transform: Option<Affine>,
    revision: u64,
}
impl ScrollFade {
    pub fn render(
        &mut self,
        ctx: &mut RenderCtx,
        owner: ElementId,
        view: View,
        draw: impl FnOnce(&mut RenderCtx) -> Recording,
    ) -> Recording {
        let (w, h) = (f64::from(view.size.0), f64::from(view.size.1));
        if w <= 0. || h <= 0. {
            return draw(ctx);
        }
        let extent = if view.vertical { h } else { w };
        let geometry = Geometry {
            rect: Rect::new(0., 0., w, h),
            border_clip: view.border_clip,
            vertical: view.vertical,
            start: fade_depth(extent, view.start),
            end: fade_depth(extent, view.end),
            scale: ctx.target_canvas.scale_factor(),
        };
        let fading = geometry.start != 0. || geometry.end != 0.;
        if !fading && geometry.border_clip.is_none() {
            return draw(ctx);
        }
        let changed = self
            .mask
            .as_ref()
            .is_none_or(|mask| mask.geometry != geometry);
        if changed {
            self.mask = Some(Mask::new(geometry));
        }
        if changed || self.transform != Some(view.transform) {
            self.transform = Some(view.transform);
            self.revision = self.revision.wrapping_add(1);
        }
        let mask = self.mask.as_ref().unwrap();
        let transform = view.transform;
        let isolate = owner.retained(28);
        // Apply rounded coverage once, after all strokes/backgrounds are composited.
        // Attenuating the white and colored focus strokes separately exposes a white fringe.
        let border_clip = mask.border_clip.as_ref().unwrap_or(&mask.path);
        if !ctx
            .begin_retained_layer(
                isolate,
                self.revision,
                RetainedLayerDescriptor::Isolate {
                    path: border_clip.clone(),
                    transform,
                    tolerance: CURVE_TOLERANCE,
                },
            )
            .recording()?
        {
            ctx.target_canvas
                .push_isolate_layer(border_clip.clone(), transform, CURVE_TOLERANCE);
        }
        let result = match draw(ctx) {
            Recording::Continue(()) if fading => {
                let clip = owner.retained(29);
                if !ctx
                    .begin_retained_layer(
                        clip,
                        self.revision,
                        RetainedLayerDescriptor::Blend {
                            path: mask.path.clone(),
                            transform,
                            tolerance: 0.1,
                            mix: Mix::Normal,
                            compose: Compose::DestIn,
                        },
                    )
                    .recording()?
                {
                    ctx.target_canvas.push_blend_layer(
                        mask.path.clone(),
                        transform,
                        0.1,
                        Mix::Normal,
                        Compose::DestIn,
                    );
                }
                ctx.append_cached_scene(owner.retained(30), &mask.paint, transform)
                    .recording()
                    .finish_scope(|| end_layer(ctx, clip))
            }
            stopped => stopped,
        };
        result.finish_scope(|| end_layer(ctx, isolate))
    }
}

pub(crate) fn fade_depth(extent: f64, distance: f32) -> f64 {
    let progress = (f64::from(distance) / f64::from(REVEAL)).clamp(0., 1.);
    (extent * 0.12).min(40.)
        * EASE_IN_OUT
            .sample(progress)
            .expect("finite scroll progress")
}
fn end_layer(ctx: &mut RenderCtx, id: RetainedNodeId) -> gfx_ui::errors::Result<()> {
    if !ctx.end_retained_layer(id)? {
        ctx.target_canvas.pop_layer();
    }
    Ok(())
}
