//! One paint-only outline shares the inline content's scroll transform and viewport clip.
use super::*;
use crate::focus_outline::{RectangleOutline, RectangleOutlineStyle, fit_css_rect};
use gfx_ui::{
    build::{Recording, RenderCtx},
    ids::ElementId,
    interaction::PointerEvents,
    lib::peniko::kurbo::Rect as Bounds,
};

#[derive(WidgetTrace)]
pub(super) struct CursorOutline {
    #[widget_trace]
    inner: Box<Rect>,
    row: Option<Bounds>,
    pub ring: StateCell<Color>,
    paint: RectangleOutline,
}

impl CursorOutline {
    fn build_inner(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        let mut inner = Rect::build(ctx)?;
        inner
            .position(absolute())
            .inset_left(px(0.))
            .inset_top(px(0.))
            .width(pct(100.))
            .height(pct(100.))
            .exclude_from_semantics()
            .set_pointer_events(PointerEvents::None);
        Ok(Box::new(Self {
            inner,
            row: None,
            ring: StateCell::new(Color::TRANSPARENT),
            paint: RectangleOutline::default(),
        }))
    }

    pub fn locate(
        &mut self,
        ctx: &SceneCtx,
        content: ElementId,
        target: Option<ElementId>,
    ) -> gfx_ui::errors::Result<()> {
        self.row = None;
        let Some(id) = target else { return Ok(()) };
        let node = ctx.tree.node(id)?;
        let size = node.layout().size;
        if size.width <= 0. || size.height <= 0. {
            return Ok(());
        }
        let mut origin = (0., 0.);
        for ancestor in node.ancestors() {
            if ancestor.id() == content {
                self.row = Some(Bounds::from_origin_size(
                    origin,
                    (f64::from(size.width), f64::from(size.height)),
                ));
                break;
            }
            let location = ancestor.layout().location;
            origin.0 += f64::from(location.x);
            origin.1 += f64::from(location.y);
        }
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext, visible: bool) -> gfx_ui::errors::Result<bool> {
        self.inner.before_compute_layout(ctx, visible)
    }

    fn hit(
        &self,
        _: &mut gfx_ui::hit_test::result::BoxHitTestResult,
        _: (f32, f32),
        _: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
    ) -> gfx_ui::errors::Result<bool> {
        Ok(false)
    }

    fn paint(&mut self, ctx: &mut RenderCtx) -> Recording {
        let Some(row) = self.row else {
            return Recording::Continue(());
        };
        let transform = self.inner.get_base().world_transform();
        let [.., x, y] = transform.as_coeffs();
        let row = fit_css_rect(row, (x, y));
        self.paint.render(
            ctx,
            self.inner.id(),
            (row.width() as f32, row.height() as f32),
            transform * Affine::translate((row.x0, row.y0)),
            self.ring.get_val(),
            RectangleOutlineStyle {
                radius: BorderRadius::default(),
                minimum_border: 0.,
                offset: -1.,
            },
        )
    }
}

native_alias!([] CursorOutline => Rect, build:CursorOutline::build_inner, before:CursorOutline::prepare, hit:CursorOutline::hit, render:CursorOutline::paint);
