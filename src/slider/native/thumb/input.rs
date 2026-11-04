//! The numeric input participates in focus/semantics, never in the visible div's mouse route.
use super::*;
#[derive(WidgetTrace)]
pub(super) struct ValueInput {
    #[widget_trace]
    inner: Box<Rect>,
}
impl ValueInput {
    pub fn surface_mut(&mut self) -> &mut Rect {
        self.inner.as_mut()
    }
}
fn build(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<ValueInput>> {
    Ok(Box::new(ValueInput {
        inner: Rect::build(ctx)?,
    }))
}
fn before(
    v: &mut ValueInput,
    ctx: &mut BuildContext,
    visible: bool,
) -> gfx_ui::errors::Result<bool> {
    v.inner.before_compute_layout(ctx, visible)
}
fn hit(
    _: &ValueInput,
    _: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    _: (f32, f32),
    _: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    Ok(false)
}
native_alias!([] ValueInput => Rect, build:build, before:before, hit:hit);
