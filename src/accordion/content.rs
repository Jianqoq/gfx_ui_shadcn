//! Native Panel with an independently mounted typed body and one authored height keyframe.
mod lifecycle;
mod model;
mod view;
use super::AccordionItemContext;
use crate::theme::Theme;
use gfx_ui::{
    build::{BuildContext, Recording, RenderCtx, SceneInfo, Widget},
    elements::Rect,
    errors::Result,
    hit_test::result::BoxHitTestResult,
    ids::ElementId,
    interaction::spatial_index::ClipRegion,
    layout::{Style, StyleExt},
    lib::peniko::kurbo::Affine,
    macros::WidgetTrace,
    scene::scene_ctx::SceneCtx,
    var::StateCell,
};
pub use model::AccordionContentContext;
use view::ContentView;

#[derive(Clone, Copy, Default)]
pub struct AccordionContentProps<'a> {
    pub keep_mounted: Option<&'a StateCell<bool>>,
    pub hidden_until_found: Option<&'a StateCell<bool>>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AccordionContentStatus {
    #[default]
    Unmounted,
    Mounting,
    Entering,
    Open,
    Exiting,
    Retained,
    Removing,
    Failed,
}
#[derive(WidgetTrace)]
pub struct AccordionContent {
    #[widget_trace]
    view: Box<ContentView>,
}
impl AccordionContent {
    pub fn context(&self) -> AccordionContentContext {
        self.view.model().context()
    }
    /// Construct a fresh typed body on each logical mount. Caller-owned values may be reactive;
    /// closed default panels do not construct application content or retain its local state.
    pub fn configure<C, F>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        item: &AccordionItemContext,
        props: AccordionContentProps<'_>,
        factory: F,
    ) -> Result<()>
    where
        C: Widget + StyleExt + gfx_ui::build::WidgetTraceNode + 'static,
        F: Fn(&mut Box<C>, &mut BuildContext) -> Result<()> + 'static,
    {
        self.configure_with_inner(ctx, theme, item, props, move |_, body, ctx| {
            factory(body, ctx)
        })
    }

    /// Configure the source inner container and its typed child at each real mount.
    ///
    /// Source Content className styles belong to this Rect, independently of the outer Panel's
    /// StyleExt declarations. Native StateCell property bindings stay live without remounting.
    /// The source recipe is installed before this factory; explicit caller declarations win.
    pub fn configure_with_inner<C, F>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        item: &AccordionItemContext,
        props: AccordionContentProps<'_>,
        factory: F,
    ) -> Result<()>
    where
        C: Widget + StyleExt + gfx_ui::build::WidgetTraceNode + 'static,
        F: Fn(&mut Rect, &mut Box<C>, &mut BuildContext) -> Result<()> + 'static,
    {
        self.view
            .model()
            .configure::<C, F>(ctx, theme, item, props, factory)?;
        Ok(())
    }
}
impl StyleExt for AccordionContent {
    fn style(&self) -> &Style {
        self.view.root.style()
    }
    fn style_mut(&mut self) -> &mut Style {
        self.view.root.style_mut()
    }
}
impl Widget for AccordionContent {
    const HAS_PORTALS: bool = <ContentView as Widget>::HAS_PORTALS;
    fn root(&self) -> &impl Widget {
        self.view.root.as_ref()
    }
    fn root_mut(&mut self) -> &mut impl Widget {
        self.view.root.as_mut()
    }
    fn build(ctx: &mut BuildContext) -> Result<Box<Self>> {
        Ok(Box::new(Self {
            view: ContentView::build(ctx)?,
        }))
    }
    fn bind_interaction_transform(&mut self, t: &StateCell<Affine>) {
        self.view.bind_interaction_transform(t)
    }
    fn before_compute_layout(&mut self, ctx: &mut BuildContext, visible: bool) -> Result<bool> {
        self.view.before_compute_layout(ctx, visible)
    }
    fn after_compute_layout(&mut self, ctx: &mut SceneCtx) -> Result<SceneInfo> {
        let info = self.view.after_compute_layout(ctx)?;
        if self.view.model().measure(ctx.tree)? {
            ctx.request_redraw();
        }
        Ok(info)
    }
    fn render(&mut self, ctx: &mut RenderCtx) -> Recording {
        self.view.render(ctx)
    }
    fn render_portals(&mut self, ctx: &mut RenderCtx) -> Recording {
        self.view.render_portals(ctx)
    }
    fn render_drag_preview(&mut self, ctx: &mut RenderCtx, source: ElementId) -> Recording<bool> {
        self.view.render_drag_preview(ctx, source)
    }
    fn render_drag_preview_companions(
        &mut self,
        ctx: &mut RenderCtx,
        source: ElementId,
    ) -> Recording {
        self.view.render_drag_preview_companions(ctx, source)
    }
    fn hit_test(
        &self,
        hits: &mut BoxHitTestResult,
        pos: (f32, f32),
        clip: Option<&ClipRegion>,
    ) -> Result<bool> {
        self.view.hit_test(hits, pos, clip)
    }
    fn hit_test_portals(&self, hits: &mut BoxHitTestResult, pos: (f32, f32)) -> Result<bool> {
        self.view.hit_test_portals(hits, pos)
    }
    fn contains_point(&self, pos: (f32, f32)) -> Result<bool> {
        self.view.contains_point(pos)
    }
    fn drop_events(&mut self, ctx: &mut BuildContext) -> Result<()> {
        self.view.drop_events(ctx)
    }
    fn drop_animations(&mut self, ctx: &mut BuildContext) -> Result<()> {
        self.view.drop_animations(ctx)
    }
    fn drop_widget(&mut self, ctx: &mut BuildContext) -> Result<()> {
        self.view.drop_widget(ctx)
    }
}
