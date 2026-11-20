//! Percentage translation follows the actual native layout in every renderer path.
use super::{
    BubbleReactionsProps,
    context::{Kind, Part},
    skin,
};
use crate::{data, native_alias::native_alias, theme::Theme};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynChildren,
    macros::{WidgetTrace, component},
    scene::scene_ctx::SceneCtx,
    var::{State, StateCell},
};
#[doc(hidden)]
#[component(hierarchy:root)]
pub struct BubbleReactionsSurface {
    #[child]
    #[view_transform]
    pub root: DynChildren,
}
#[derive(WidgetTrace)]
pub struct BubbleReactions {
    #[widget_trace]
    pub inner: Box<BubbleReactionsSurface>,
    part: Part,
    data: data::Provider,
    height: StateCell<f32>,
}
fn build(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<BubbleReactions>> {
    let inner = BubbleReactionsSurface::build(ctx)?;
    let part = Part::new(ctx, inner.as_ref(), Kind::Reactions)?;
    let data = data::Provider::new(ctx, inner.as_ref())?;
    Ok(Box::new(BubbleReactions {
        inner,
        part,
        data,
        height: StateCell::new(0.0),
    }))
}
fn before(
    value: &mut BubbleReactions,
    ctx: &mut BuildContext,
    visible: bool,
) -> gfx_ui::errors::Result<bool> {
    value.part.prepare(ctx)?;
    value.inner.before_compute_layout(ctx, visible)
}
fn after(value: &mut BubbleReactions, _: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
    let height = value.inner.get_base().get_size().1;
    let changed = value.height.get_val() != height;
    // Layout hooks are platform-event delivery. Reading the settled size here also covers
    // offscreen/semantic preparation; a shared 75% transform never relies on an event firing.
    value.height.set_if_changed(height);
    Ok(changed)
}
fn hit(
    value: &BubbleReactions,
    out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    point: (f32, f32),
    clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    value.inner.hit_test(out, point, clip)
}
native_alias!([] BubbleReactions => BubbleReactionsSurface, build:build,before:before,hit:hit,after:after);
impl BubbleReactions {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: BubbleReactionsProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        self.part.indexed.validate(ctx)?;
        self.part.indexed.bindings.clear();
        let side = props
            .side_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.side));
        let align = props
            .align_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.align));
        let source_side = side.clone();
        let source_align = align.clone();
        let state = self.part.indexed.bindings.cell(
            [source_side.dependency(), source_align.dependency()],
            move || (source_side.get_val(), source_align.get_val()),
        );
        let attrs = State::new(data::Attributes::default());
        self.data.bind(ctx, &attrs)?;
        self.part
            .indexed
            .bindings
            .watch(state.as_state(), move |(side, align)| {
                attrs.set_if_changed(
                    data::Attributes::default()
                        .with("slot", "bubble-reactions")
                        .with("side", side.as_str())
                        .with("align", align.as_str()),
                );
            });
        skin::reactions(
            ctx,
            &mut self.inner.root,
            &self.part,
            theme,
            side,
            align,
            self.height.clone(),
        )
    }
}
