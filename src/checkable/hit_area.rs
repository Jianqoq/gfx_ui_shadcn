//! Pointer-only box for the expanded Checkbox, Switch and RadioGroupItem pseudo-element.
use crate::native_alias::native_alias;
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::Rect,
    errors::Result,
    hit_test::result::{BoxHitTestResult, HitTestEntry},
    interaction::spatial_index::ClipRegion,
    layout::StyleExt,
    macros::WidgetTrace,
    prelude::*,
};

// The CSS pseudo-element uses a half-open border box. Rect's shape hit includes its
// trailing edge, so first apply the renderer's transform-aware layout-box test.
#[derive(WidgetTrace)]
pub(crate) struct HitArea {
    #[widget_trace]
    inner: Box<Rect>,
}
native_alias!([] HitArea => Rect, build:HitArea::build_area, before:HitArea::prepare_area, hit:HitArea::hit_area);
impl HitArea {
    fn build_area(ctx: &mut BuildContext) -> Result<Box<Self>> {
        let mut inner = Rect::build(ctx)?;
        // The pseudo-element is inset from the padding edge, one pixel inside the artwork.
        inner
            .exclude_from_semantics()
            .position(absolute())
            .inset_left(px(-11.0))
            .inset_right(px(-11.0))
            .inset_top(px(-7.0))
            .inset_bottom(px(-7.0));
        Ok(Box::new(Self { inner }))
    }

    fn prepare_area(&mut self, ctx: &mut BuildContext, visible: bool) -> Result<bool> {
        self.inner.before_compute_layout(ctx, visible)
    }

    fn hit_area(
        &self,
        hits: &mut BoxHitTestResult,
        point: (f32, f32),
        clip: Option<&ClipRegion>,
    ) -> Result<bool> {
        if !self.inner.can_target_pointer_at(hits, point)
            || clip.is_some_and(|clip| !clip.region.contains_point(point.0, point.1))
            || !self.inner.box_hit_test(point)?
        {
            return Ok(false);
        }
        let base = self.inner.get_base();
        hits.add_for_input(
            HitTestEntry {
                target: self.inner.id(),
                position: point,
                cursor: base.get_cursor(),
            },
            base.is_enabled(),
        );
        Ok(true)
    }
}
