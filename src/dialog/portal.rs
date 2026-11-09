use crate::{bindings::Bindings, native_alias::native_alias};
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, DynChildrenHandle, Rect},
    layout::StyleExt,
    lib::{
        peniko::kurbo::Affine,
        taffy::{Dimension, Overflow},
    },
    macros::{WidgetTrace, component},
    prelude::*,
    scene::scene_ctx::SceneCtx,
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
    #[default(StateCell::new(Affine::IDENTITY))]
    placement: StateCell<Affine>,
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
        // Measure the neutral owner, never the surface that receives the inverse.
        self.surface
            .color(Color::TRANSPARENT)
            .position(absolute())
            .inset_left(px(0.0))
            .inset_top(px(0.0))
            .translate(&self.placement);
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
/// Window-level painting with pointer targeting restricted to actual content. The viewport
/// carrier only establishes coordinates; it must not cover unrelated page controls.
#[derive(WidgetTrace)]
pub struct DialogPortal<W: Widget + StyleExt + 'static = DynChildren> {
    #[widget_trace]
    inner: Box<DialogPortalView<W>>,
}
impl<W: Widget + StyleExt + 'static> std::ops::Deref for DialogPortal<W> {
    type Target = DialogPortalView<W>;
    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}
impl<W: Widget + StyleExt + 'static> std::ops::DerefMut for DialogPortal<W> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}
impl<W: Widget + StyleExt + 'static> DialogPortal<W> {
    fn construct(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        Ok(Box::new(Self {
            inner: DialogPortalView::build(ctx)?,
        }))
    }
    fn before(&mut self, ctx: &mut BuildContext, visible: bool) -> gfx_ui::errors::Result<bool> {
        self.inner.before_compute_layout(ctx, visible)
    }
    fn place_in_window(&mut self, _: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
        // A portal resets clipping but inherits the logical owner's affine transform. Undo the
        // whole basis, including scale and rotation, before exposing window geometry or hits.
        let Some(placement) = self.inner.root.get_base().inverse_world_transform() else {
            return Ok(false);
        };
        if self.inner.placement.get_val() == placement {
            return Ok(false);
        }
        self.inner.placement.set(placement);
        Ok(true)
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
native_alias!([<W:Widget+StyleExt+'static>] DialogPortal<W> => DialogPortalView<W>,build:Self::construct,before:Self::before,hit:Self::hit,after:Self::place_in_window,portal_hit:Self::hit_portals);
impl DialogPortal<DynChildren> {
    pub fn handle(&self) -> DynChildrenHandle {
        self.content.handle()
    }
}
