//! Presentation-only client clipping. The private frame keeps normal Taffy flow/padding;
//! the scrollbar gutter is excluded from paint/hit without changing caller element geometry.
use crate::native_alias::native_alias;
use gfx_ui::{
    build::{BuildContext, Recording, RecordingResultExt, RecordingScopeExt, RenderCtx, Widget},
    elements::Empty,
    layout::StyleExt,
    lib::peniko::kurbo::{Affine, BezPath, Rect, Shape},
    macros::{WidgetTrace, component},
    prelude::*,
    rendering::backend::{FillRule, RetainedLayerDescriptor},
};
use std::cell::Cell;
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ClientClip {
    pub rect: Rect,
    pub transform: Affine,
    pub inverse: Affine,
}
#[component(hierarchy:root {content})]
pub struct Frame<C: Widget + StyleExt + 'static> {
    #[child]
    #[view_transform]
    pub root: Empty,
    #[child]
    pub content: C,
}
#[derive(WidgetTrace)]
pub struct Body<C: Widget + StyleExt + 'static> {
    #[widget_trace]
    pub inner: Box<Frame<C>>,
    pub(super) clip: Cell<Option<ClientClip>>,
    descriptor: Option<ClientClip>,
    path: BezPath,
    revision: u64,
}
fn build<C: Widget + StyleExt + 'static>(
    ctx: &mut BuildContext,
) -> gfx_ui::errors::Result<Box<Body<C>>> {
    ctx.construct(|ctx| {
        let mut inner = Frame::build(ctx)?;
        inner
            .root
            .display(gfx_ui::lib::taffy::Display::Block)
            .width(pct(100.))
            .height(pct(100.));
        Ok(Box::new(Body {
            inner,
            clip: Cell::new(None),
            descriptor: None,
            path: BezPath::new(),
            revision: 0,
        }))
    })
}
fn before<C: Widget + StyleExt + 'static>(
    body: &mut Body<C>,
    ctx: &mut BuildContext,
    visible: bool,
) -> gfx_ui::errors::Result<bool> {
    body.inner.before_compute_layout(ctx, visible)
}
fn hit<C: Widget + StyleExt + 'static>(
    body: &Body<C>,
    result: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    point: (f32, f32),
    clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    if let Some(client) = body.clip.get()
        && !client.rect.contains(
            client.inverse * gfx_ui::lib::peniko::kurbo::Point::new(point.0.into(), point.1.into()),
        )
    {
        return Ok(false);
    }
    body.inner.hit_test(result, point, clip)
}
fn render<C: Widget + StyleExt + 'static>(body: &mut Body<C>, ctx: &mut RenderCtx) -> Recording {
    let Some(clip) = body.clip.get() else {
        return body.inner.render(ctx);
    };
    if body.descriptor != Some(clip) {
        body.descriptor = Some(clip);
        body.path = clip.rect.to_path(0.1);
        body.revision = body.revision.wrapping_add(1);
    }
    let id = body.id().retained(16);
    if !ctx
        .begin_retained_layer(
            id,
            body.revision,
            RetainedLayerDescriptor::ClipPath {
                path: body.path.clone(),
                transform: clip.transform,
                rule: FillRule::NonZero,
                tolerance: 0.1,
            },
        )
        .recording()?
    {
        ctx.target_canvas.push_clip_layer(
            body.path.clone(),
            clip.transform,
            FillRule::NonZero,
            0.1,
        );
    }
    body.inner.render(ctx).finish_scope(|| {
        if !ctx.end_retained_layer(id)? {
            ctx.target_canvas.pop_layer();
        }
        Ok(())
    })
}
native_alias!([<C:Widget+StyleExt+'static>] Body<C> => Frame<C>,build:build,before:before,hit:hit,render:render);
