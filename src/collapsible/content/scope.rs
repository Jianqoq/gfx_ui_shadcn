//! Content-visibility without an extra layout node or overwriting caller-authored visibility.
use super::CollapsibleContentContext;
use crate::native_alias::native_alias;
use gfx_ui::{
    build::{BuildContext, Widget, WidgetTraceNode},
    layout::StyleExt,
    macros::WidgetTrace,
    scene::scene_ctx::SceneCtx,
    var::StateCell,
};
#[derive(WidgetTrace)]
pub(super) struct Body<C: Widget + StyleExt + 'static> {
    #[widget_trace]
    pub inner: Box<C>,
    pub shown: StateCell<bool>,
    pub height: Option<(CollapsibleContentContext, u64)>,
}
impl<C: Widget + StyleExt + WidgetTraceNode + 'static> Body<C> {
    fn construct(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        Ok(Box::new(Self {
            inner: C::build(ctx)?,
            shown: StateCell::new(true),
            height: None,
        }))
    }
    fn before_scope(&mut self, ctx: &mut BuildContext, v: bool) -> gfx_ui::errors::Result<bool> {
        self.inner
            .before_compute_layout(ctx, v && self.shown.get_val())
    }
    fn measure_height(&mut self, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<()> {
        if let Some((panel, serial)) = &self.height
            && self.shown.get_val()
            && self.inner.is_visible()
            && panel.measure(ctx.tree, self.id(), *serial)?
        {
            ctx.request_redraw();
        }
        Ok(())
    }
    fn hit_scope(
        &self,
        r: &mut gfx_ui::hit_test::result::BoxHitTestResult,
        p: (f32, f32),
        c: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
    ) -> gfx_ui::errors::Result<bool> {
        if self.shown.get_val() {
            self.inner.hit_test(r, p, c)
        } else {
            Ok(false)
        }
    }
}
native_alias!([<C:Widget+StyleExt+WidgetTraceNode+'static>] Body<C> => C,build:Self::construct,before:Self::before_scope,hit:Self::hit_scope,projected:Self::measure_height);
