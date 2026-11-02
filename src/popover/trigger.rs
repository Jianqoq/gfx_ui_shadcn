//! Base's trigger activation plus an owned, transformed world-bounds observation.
use super::{AnchorRect, PopoverContext};
use crate::{
    bindings::Bindings,
    dialog::{DialogAction, DialogActionEvents, DialogButton, DialogTrigger},
    native_alias::native_alias,
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    macros::WidgetTrace,
    scene::scene_ctx::SceneCtx,
    var::StateCell,
};
#[derive(WidgetTrace)]
pub struct PopoverTrigger<W: DialogAction = DialogButton, P: Clone + 'static = ()> {
    #[widget_trace]
    pub inner: Box<DialogTrigger<W, P>>,
    bindings: Bindings,
    geometry: StateCell<Option<AnchorRect>>,
    visible: bool,
}
fn build<W: DialogAction, P: Clone + 'static>(
    ctx: &mut BuildContext,
) -> gfx_ui::errors::Result<Box<PopoverTrigger<W, P>>> {
    let inner = DialogTrigger::build(ctx)?;
    let bindings = Bindings::default();
    bindings.attach(ctx, inner.id())?;
    Ok(Box::new(PopoverTrigger {
        inner,
        bindings,
        geometry: StateCell::new(None),
        visible: true,
    }))
}
fn before<W: DialogAction, P: Clone + 'static>(
    value: &mut PopoverTrigger<W, P>,
    ctx: &mut BuildContext,
    parent_visible: bool,
) -> gfx_ui::errors::Result<bool> {
    let visible = value.inner.before_compute_layout(ctx, parent_visible)?;
    value.visible = visible;
    if !visible {
        value.geometry.set_if_changed(None);
    }
    Ok(visible)
}
fn after<W: DialogAction, P: Clone + 'static>(
    value: &mut PopoverTrigger<W, P>,
    _: &mut SceneCtx,
) -> gfx_ui::errors::Result<bool> {
    if value.visible {
        let bounds = value.inner.get_base().world_bounds();
        value.geometry.set_if_changed(Some(AnchorRect {
            x: bounds.x0,
            y: bounds.y0,
            width: bounds.width(),
            height: bounds.height(),
        }));
    }
    Ok(false)
}
fn hit<W: DialogAction, P: Clone + 'static>(
    value: &PopoverTrigger<W, P>,
    out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    point: (f32, f32),
    clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    value.inner.hit_test(out, point, clip)
}
native_alias!([<W:DialogAction,P:Clone+'static>] PopoverTrigger<W,P> => DialogTrigger<W,P>,build:build,before:before,hit:hit,after:after);
impl<W: DialogAction, P: Clone + 'static> PopoverTrigger<W, P> {
    pub fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &PopoverContext<P>,
        props: W::Props<'_>,
        payload: Option<P>,
        events: DialogActionEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.inner
            .configure(ctx, theme, context, props, payload, events)?;
        self.bindings.clear();
        context.register_anchor(ctx, self.id(), &self.geometry, &self.bindings)?;
        Ok(())
    }
}
