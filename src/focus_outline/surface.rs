//! A source auto outline around the committed border box of a native surface.
use super::AutoOutline;
use crate::{bindings::Bindings, native_alias::native_alias, theme::Theme};
use gfx_ui::{
    build::{BuildContext, SceneInfo, Widget},
    elements::{GeometryHandle, Icon},
    errors::Result,
    hit_test::result::BoxHitTestResult,
    interaction::{PointerEvents, spatial_index::ClipRegion},
    layout::StyleExt,
    lib::peniko::kurbo::Rect,
    macros::WidgetTrace,
    prelude::*,
    scene::scene_ctx::SceneCtx,
    utils::scene::update_scene_rect,
    var::VarCellArg,
};

/// Paint the common keyboard focus outline without taking focus or adding layout overflow.
/// The application owns focus visibility, and the authored surface supplies its geometry.
#[derive(WidgetTrace)]
pub struct FocusOutline {
    #[widget_trace]
    inner: Box<Icon>,
    outline: AutoOutline,
    target: Option<GeometryHandle>,
    bindings: Bindings,
}

impl FocusOutline {
    fn build_inner(ctx: &mut BuildContext) -> Result<Box<Self>> {
        let mut inner = Icon::build(ctx)?;
        inner
            .position(absolute())
            .width(px(0.))
            .height(px(0.))
            .visible(false)
            .pixel_snap(false)
            .exclude_from_semantics()
            .set_pointer_events(PointerEvents::None);
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        Ok(Box::new(Self {
            inner,
            outline: AutoOutline::default(),
            target: None,
            bindings,
        }))
    }

    /// Bind to the target identity, theme colors and caller's visibility declaration.
    pub fn configure<'a>(
        &mut self,
        theme: &Theme,
        target: GeometryHandle,
        visible: impl Into<VarCellArg<'a, bool>>,
    ) {
        self.bindings.clear();
        self.target = Some(target);
        self.inner.visible(visible);
        self.outline
            .bind(self.inner.as_mut(), &self.bindings, theme);
    }

    fn prepare_layout(&mut self, ctx: &mut BuildContext, parent_visible: bool) -> Result<bool> {
        self.inner.before_compute_layout(ctx, parent_visible)
    }

    fn project(&mut self, ctx: &mut SceneCtx) -> Result<SceneInfo> {
        let target = if self.inner.is_visible() {
            self.target
                .as_ref()
                .map(|source| source.snapshot(ctx.tree))
                .transpose()?
                .flatten()
        } else {
            None
        };
        let Some(target) = target else {
            return update_scene_rect(ctx, self.inner.as_mut(), Rect::ZERO);
        };
        let rect = target.border_box;
        let fragment = (
            rect.x0 as f32,
            rect.y0 as f32,
            rect.width() as f32,
            rect.height() as f32,
        );
        let [.., x, y] = target.transform.as_coeffs();
        let bounds = self
            .outline
            .prepare(self.inner.as_mut(), &[fragment], (x, y))?;
        update_scene_rect(
            &mut ctx.projected_child_ctx(target.transform),
            self.inner.as_mut(),
            bounds,
        )
    }

    fn hit(&self, _: &mut BoxHitTestResult, _: (f32, f32), _: Option<&ClipRegion>) -> Result<bool> {
        Ok(false)
    }
}

native_alias!([ ] FocusOutline => Icon,
    build:FocusOutline::build_inner,
    before:FocusOutline::prepare_layout,
    hit:FocusOutline::hit,
    scene:FocusOutline::project
);

#[cfg(test)]
mod tests {
    use super::*;
    use gfx_ui::{
        elements::Rect,
        macros::component,
        testing::{settled_semantic_snapshot, with_build_context},
        var::StateCell,
    };

    #[component(hierarchy:root { target outline })]
    struct Scene {
        #[child]
        root: Rect,
        #[child]
        target: Rect,
        #[child]
        #[overlay]
        outline: FocusOutline,
    }

    #[test]
    fn rectangular_outline_fits_the_target_without_affecting_layout_or_semantics() {
        with_build_context(|ctx| {
            let mut scene = Scene::build(ctx).unwrap();
            scene.root.width(px(328.)).height(px(100.));
            scene
                .target
                .position(absolute())
                .inset_left(px(29.25))
                .inset_top(px(34.5))
                .width(px(222.5))
                .height(px(20.))
                .automation_id("outline-target");
            scene.outline.automation_id("outline-decoration");
            let target = scene.target.geometry_handle(ctx).unwrap();
            let active = StateCell::new(false);
            scene.outline.configure(&Theme::default(), target, &active);
            let mut frames = Vec::new();
            for visible in [false, true, false] {
                active.set(visible);
                let snapshot =
                    settled_semantic_snapshot(scene.as_mut(), ctx, (328., 100.)).unwrap();
                assert!(
                    snapshot
                        .unique_node_by_automation_id("outline-decoration")
                        .is_none()
                );
                let target = snapshot
                    .unique_node_by_automation_id("outline-target")
                    .unwrap();
                frames.push((target.id, target.bounds));
                if visible {
                    assert_eq!(scene.outline.inner.get_base().get_size(), (229., 26.));
                }
            }
            assert_eq!(frames[0], frames[1]);
            assert_eq!(frames[1], frames[2]);
        });
    }
}
