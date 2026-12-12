use crate::{bindings::Bindings, native_alias::native_alias};
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, DynChildrenHandle, Rect},
    layout::StyleExt,
    lib::taffy::{Dimension, Overflow},
    macros::{WidgetTrace, component},
    prelude::*,
    var::StateCell,
};

#[doc(hidden)]
#[component(hierarchy:root {surface {content}},initialize:initialize,prepare:prepare)]
pub struct DialogPortalView<W: Widget + StyleExt + 'static> {
    #[child]
    pub root: Rect,
    #[child]
    #[portal]
    #[view_transform]
    pub surface: Rect,
    #[child]
    pub content: W,
    #[default(StateCell::new((960.0,720.0)))]
    viewport: StateCell<(f32, f32)>,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    boundary: Option<crate::portal_boundary::Boundary>,
}
impl<W: Widget + StyleExt + 'static> DialogPortalView<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.boundary = Some(crate::portal_boundary::Boundary::new(
            ctx,
            self.root.as_ref(),
            self.surface.as_ref(),
        )?);
        self.bindings.attach(ctx, self.id())?;
        self.root
            .color(Color::TRANSPARENT)
            .position(absolute())
            .inset_left(px(0.0))
            .inset_top(px(0.0))
            .width(px(0.0))
            .height(px(0.0))
            .overflow_x(Overflow::Clip)
            .overflow_y(Overflow::Clip);
        // The physical surface lays out and presents directly in window coordinates.
        self.surface
            .color(Color::TRANSPARENT)
            .position(absolute())
            .inset_left(px(0.0))
            .inset_top(px(0.0));
        self.content.width(pct(100.0)).height(pct(100.0));
        self.configure_viewport(None);
        let viewport = self.viewport.clone();
        self.root.on_mounted(ctx, move |e| {
            viewport.set_if_changed(e.window_size()?);
            Ok(())
        });
        let viewport = self.viewport.clone();
        self.root.on_viewport_resize_before_layout(ctx, move |e| {
            viewport.set_if_changed(e.window_size()?);
            Ok(())
        });

        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.boundary.as_ref().unwrap().prepare(ctx)
    }
    fn configure_viewport(&mut self, source: Option<&StateCell<(f32, f32)>>) {
        self.bindings.clear();
        let viewport = source.cloned().unwrap_or_else(|| self.viewport.clone());
        let size = viewport.clone();
        self.surface
            .width(&self.bindings.cell([viewport.dependency()], move || {
                Dimension::length(size.get_val().0)
            }));
        self.surface
            .height(&self.bindings.cell([viewport.dependency()], move || {
                Dimension::length(viewport.get_val().1)
            }));
    }
}
/// The physical portal is shared by several recipes and unnamed window layers.
/// Its source name belongs to the caller, never to the logical attachment node.
pub trait PortalSlot: 'static {
    const SLOT: Option<&'static str>;
}
impl PortalSlot for () {
    const SLOT: Option<&'static str> = None;
}
impl PortalSlot for super::Dialog {
    const SLOT: Option<&'static str> = Some("dialog-portal");
}
pub(crate) type WindowPortal<W> = DialogPortal<W, ()>;

/// Window-level painting with pointer targeting restricted to actual content. The viewport
/// carrier only establishes coordinates; it must not cover unrelated page controls.
#[derive(WidgetTrace)]
pub struct DialogPortal<W: Widget + StyleExt + 'static = DynChildren, S: PortalSlot = super::Dialog>
{
    #[widget_trace]
    inner: Box<DialogPortalView<W>>,
    pub(super) slot: Option<crate::data::Provider>,
    source: std::marker::PhantomData<fn() -> S>,
}
impl<W: Widget + StyleExt + 'static, S: PortalSlot> std::ops::Deref for DialogPortal<W, S> {
    type Target = DialogPortalView<W>;
    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}
impl<W: Widget + StyleExt + 'static, S: PortalSlot> std::ops::DerefMut for DialogPortal<W, S> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}
impl<W: Widget + StyleExt + 'static, S: PortalSlot> DialogPortal<W, S> {
    fn construct(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        let inner = DialogPortalView::build(ctx)?;
        let slot = S::SLOT
            .map(|s| crate::data::Provider::slot(ctx, inner.surface.as_ref(), s))
            .transpose()?;
        Ok(Box::new(Self {
            inner,
            slot,
            source: std::marker::PhantomData,
        }))
    }
    fn before(&mut self, ctx: &mut BuildContext, visible: bool) -> gfx_ui::errors::Result<bool> {
        self.inner.before_compute_layout(ctx, visible)
    }
    fn hit(
        &self,
        hits: &mut gfx_ui::hit_test::result::BoxHitTestResult,
        point: (f32, f32),
        clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
    ) -> gfx_ui::errors::Result<bool> {
        self.inner.hit_test(hits, point, clip)
    }
    fn hit_portals(
        &self,
        hits: &mut gfx_ui::hit_test::result::BoxHitTestResult,
        point: (f32, f32),
    ) -> gfx_ui::errors::Result<bool> {
        if hits.ignores_subtree(self.id())
            || hits.ignores_subtree(self.inner.surface.id())
            || !self.inner.root.interaction_handle().is_enabled()
            || !self.inner.surface.interaction_handle().is_enabled()
            || !self.inner.root.get_visible().is_visible()
            || !self.inner.surface.get_visible().is_visible()
        {
            return Ok(false);
        }
        // Keep the original rendering/transform boundary, but give only real descendants a hit.
        // Nested portals precede ordinary content; explicit backdrops participate as content.
        let hit = self.inner.content.hit_test_portals(hits, point)?
            || self.inner.content.hit_test(hits, point, None)?;
        if hit {
            self.inner.surface.hit_test(hits, point, None)?;
            self.inner.root.hit_test(hits, point, None)?;
        }
        Ok(hit)
    }
    /// Omit the source to follow the native window. Explicit logical extents support embedding and
    /// offscreen rendering; replacing/removing that source releases its old observers.
    pub fn configure_viewport(&mut self, source: Option<&StateCell<(f32, f32)>>) {
        self.inner.configure_viewport(source)
    }
    pub(crate) fn viewport_source(&self) -> StateCell<(f32, f32)> {
        self.inner.viewport.clone()
    }
}
native_alias!([<W:Widget+StyleExt+'static,S:PortalSlot>] DialogPortal<W,S> => DialogPortalView<W>,build:Self::construct,before:Self::before,hit:Self::hit,portal_hit:Self::hit_portals);
impl<S: PortalSlot> DialogPortal<DynChildren, S> {
    pub fn handle(&self) -> DynChildrenHandle {
        self.content.handle()
    }
}
