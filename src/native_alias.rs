//! Root aliases with no extra layout node; explicit preparation, hit and scoped paint policies.
macro_rules! native_alias {
    ([$($generics:tt)*] $name:ty => $target:ty, build:$build:path, before:$before:path, hit:$hit:path $(, scene:$scene:path)? $(, after:$after:path)? $(, projected:$projected:path)? $(, portal_hit:$portal_hit:path)? $(, render:$render:path)? $(, portal_render:$portal_render:path)?) => {
        impl $($generics)* gfx_ui::build::Widget for $name {
            const HAS_PORTALS: bool = <$target as gfx_ui::build::Widget>::HAS_PORTALS;
            fn root(&self) -> &impl gfx_ui::build::Widget {
                self.inner.as_ref()
            }
            fn root_mut(&mut self) -> &mut impl gfx_ui::build::Widget {
                self.inner.as_mut()
            }
            fn build(ctx: &mut gfx_ui::build::BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
                $build(ctx)
            }
            fn bind_interaction_transform(
                &mut self,
                t: &gfx_ui::var::StateCell<gfx_ui::lib::peniko::kurbo::Affine>,
            ) {
                self.inner.bind_interaction_transform(t)
            }
            fn before_compute_layout(
                &mut self,
                ctx: &mut gfx_ui::build::BuildContext,
                v: bool,
            ) -> gfx_ui::errors::Result<bool> {
                $before(self, ctx, v)
            }
            fn after_compute_layout(
                &mut self,
                ctx: &mut gfx_ui::scene::scene_ctx::SceneCtx,
            ) -> gfx_ui::errors::Result<gfx_ui::build::SceneInfo> {
                let info = $crate::native_alias::alias_scene!(self,ctx $(,$scene)?)?;
                $(let info=if $after(self,ctx)? {self.inner.after_compute_layout(ctx)?}else{info};)?
                $($projected(self,ctx)?;)?
                Ok(info)
            }
            fn render(&mut self, ctx: &mut gfx_ui::build::RenderCtx) -> gfx_ui::build::Recording {
                $crate::native_alias::alias_render!(self, ctx $(, $render)?)
            }
            fn render_portals(&mut self, ctx: &mut gfx_ui::build::RenderCtx) -> gfx_ui::build::Recording {
                $crate::native_alias::alias_portal_render!(self, ctx $(, $portal_render)?)
            }
            fn render_drag_preview(
                &mut self,
                ctx: &mut gfx_ui::build::RenderCtx,
                s: gfx_ui::ids::ElementId,
            ) -> gfx_ui::build::Recording<bool> {
                self.inner.render_drag_preview(ctx, s)
            }
            fn render_drag_preview_companions(
                &mut self,
                ctx: &mut gfx_ui::build::RenderCtx,
                s: gfx_ui::ids::ElementId,
            ) -> gfx_ui::build::Recording {
                self.inner.render_drag_preview_companions(ctx, s)
            }
            fn hit_test(
                &self,
                r: &mut gfx_ui::hit_test::result::BoxHitTestResult,
                p: (f32, f32),
                c: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
            ) -> gfx_ui::errors::Result<bool> {
                $hit(self, r, p, c)
            }
            fn hit_test_portals(
                &self,
                r: &mut gfx_ui::hit_test::result::BoxHitTestResult,
                p: (f32, f32),
            ) -> gfx_ui::errors::Result<bool> {
                $crate::native_alias::alias_portal_hit!(self, r, p $(, $portal_hit)?)
            }
            fn contains_point(&self, p: (f32, f32)) -> gfx_ui::errors::Result<bool> {
                self.inner.contains_point(p)
            }
            fn drop_events(&mut self, ctx: &mut gfx_ui::build::BuildContext) -> gfx_ui::errors::Result<()> {
                self.inner.drop_events(ctx)
            }
            fn drop_animations(
                &mut self,
                ctx: &mut gfx_ui::build::BuildContext,
            ) -> gfx_ui::errors::Result<()> {
                self.inner.drop_animations(ctx)
            }
            fn drop_widget(&mut self, ctx: &mut gfx_ui::build::BuildContext) -> gfx_ui::errors::Result<()> {
                self.inner.drop_widget(ctx)
            }
        }
        impl $($generics)* gfx_ui::layout::StyleExt for $name {
            fn style(&self) -> &gfx_ui::layout::Style {
                gfx_ui::layout::StyleExt::style(self.inner.as_ref())
            }
            fn style_mut(&mut self) -> &mut gfx_ui::layout::Style {
                gfx_ui::layout::StyleExt::style_mut(self.inner.as_mut())
            }
        }
    };
}
pub(crate) use native_alias;

// Portal hit policy is distinct from ordinary local hits. Pointer-inert floating surfaces must
// gate both entry paths while keeping their paint and accessibility tree intact.
macro_rules! alias_portal_hit {
    ($value:expr,$hits:expr,$point:expr) => {
        $value.inner.hit_test_portals($hits, $point)
    };
    ($value:expr,$hits:expr,$point:expr,$handler:path) => {
        $handler($value, $hits, $point)
    };
}
pub(crate) use alias_portal_hit;

macro_rules! alias_render {
    ($value:expr,$ctx:expr) => {
        $value.inner.render($ctx)
    };
    ($value:expr,$ctx:expr,$handler:path) => {
        $handler($value, $ctx)
    };
}
pub(crate) use alias_render;

macro_rules! alias_portal_render {
    ($value:expr,$ctx:expr) => {
        $value.inner.render_portals($ctx)
    };
    ($value:expr,$ctx:expr,$handler:path) => {
        $handler($value, $ctx)
    };
}
pub(crate) use alias_portal_render;

// Owner-resolved overlay leaves have an empty Taffy footprint. Replaying ordinary leaf scene
// layout before their projection would publish zero size and invalidate unchanged paint every frame.
macro_rules! alias_scene {
    ($value:expr,$ctx:expr) => {
        $value.inner.after_compute_layout($ctx)
    };
    ($value:expr,$ctx:expr,$handler:path) => {
        $handler($value, $ctx)
    };
}
pub(crate) use alias_scene;
