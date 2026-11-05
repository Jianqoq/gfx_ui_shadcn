//! Retained horizontal scrolling: native content stays mounted while its view transform moves.
use super::context::{Kind, Part};
use crate::{bindings::Bindings, data, native_alias::native_alias};
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Empty},
    layout::StyleExt,
    lib::{peniko::kurbo::Affine, taffy::Display},
    macros::{WidgetTrace, component},
    prelude::*,
    scene::scene_ctx::SceneCtx,
    var::{State, StateCell},
};
#[doc(hidden)]
#[component(hierarchy:root {frame {content}})]
pub struct GroupSurface {
    #[child]
    pub root: DynChildren,
    #[child]
    #[view_transform]
    pub frame: Empty,
    #[child]
    pub content: DynChildren,
}
#[derive(WidgetTrace)]
pub struct AttachmentGroup {
    #[widget_trace]
    pub inner: Box<GroupSurface>,
    part: Part,
    data: data::Provider,
    offset: StateCell<f32>,
    maximum: StateCell<f32>,
}
fn build(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<AttachmentGroup>> {
    ctx.construct(|ctx| {
        let mut inner = GroupSurface::build(ctx)?;
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        let part = Part::new(ctx, inner.root.as_ref(), Kind::Group)?;
        let data = data::Provider::new(ctx, inner.root.as_ref())?;
        data::Provider::children_host(ctx, inner.frame.as_ref())?;
        data::Provider::children_host(ctx, inner.content.as_ref())?;
        let offset = StateCell::new(0.);
        let maximum = StateCell::new(0.);
        let o = offset.clone();
        inner
            .frame
            .translate(&bindings.cell([o.dependency()], move || {
                Affine::translate((-f64::from(o.get_val()), 0.))
            }));
        let (o, m) = (offset.clone(), maximum.clone());
        inner.root.on_wheel(ctx, move |e| {
            if e.event.modifiers.control_key() {
                return Ok(());
            }
            let (x, y) = e.remaining_delta();
            let delta = if e.event.modifiers.shift_key() && x == 0. {
                y
            } else {
                x
            };
            if delta != 0. {
                o.set_if_changed((o.get_val() - delta * 40.).clamp(0., m.get_val()));
                if x == 0. {
                    e.consume_delta(0., y);
                } else {
                    e.consume_delta(x, 0.);
                }
                e.request_redraw();
            }
            Ok(())
        });
        let (o, m) = (offset.clone(), maximum.clone());
        inner.root.on_scroll_by(ctx, move |e| {
            let (x, _) = e.remaining_delta();
            if x != 0. {
                o.set_if_changed((o.get_val() - x).clamp(0., m.get_val()));
                e.consume_delta(x, 0.);
                e.request_redraw();
            }
            Ok(())
        });
        Ok(Box::new(AttachmentGroup {
            inner,
            part,
            data,
            offset,
            maximum,
        }))
    })
}
fn before(
    v: &mut AttachmentGroup,
    ctx: &mut BuildContext,
    visible: bool,
) -> gfx_ui::errors::Result<bool> {
    v.part.prepare(ctx)?;
    v.inner.before_compute_layout(ctx, visible)
}
fn after(v: &mut AttachmentGroup, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
    let content = ctx.tree.layout(v.inner.content.id())?;
    let viewport = ctx.tree.layout(v.inner.root.id())?;
    let maximum = (content.scrollable_overflow_rect.right - viewport.size.width).max(0.);
    let old = v.offset.get_val();
    v.maximum.set_if_changed(maximum);
    v.offset.set_if_changed(old.clamp(0., maximum));
    Ok(old != v.offset.get_val())
}
fn hit(
    v: &AttachmentGroup,
    out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    p: (f32, f32),
    clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    v.inner.hit_test(out, p, clip)
}
native_alias!([] AttachmentGroup=>GroupSurface,build:build,before:before,hit:hit,after:after);
impl AttachmentGroup {
    pub fn configure(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.validate(ctx)?;
        self.data.bind(
            ctx,
            &State::new(data::Attributes::default().with("slot", "attachment-group")),
        )?;
        self.inner
            .root
            .display(Display::Block)
            .min_width(px(0.))
            .pad_top(px(4.))
            .pad_bottom(px(4.))
            .clip_children(true);
        self.inner.root.surface_mut().color(Color::TRANSPARENT);
        self.inner.frame.display(Display::Block).width(pct(100.));
        self.inner
            .content
            .display(flex())
            .min_width(px(0.))
            .width(pct(100.))
            .gap(px(12.))
            .align_items(align_stretch());
        self.inner.content.surface_mut().color(Color::TRANSPARENT);
        Ok(())
    }
    pub fn scroll_offset(&self) -> f32 {
        self.offset.get_val()
    }
    pub fn max_scroll_offset(&self) -> f32 {
        self.maximum.get_val()
    }
    pub fn scroll_to(&self, offset: f32) -> anyhow::Result<()> {
        anyhow::ensure!(offset.is_finite(), "AttachmentGroup offset must be finite");
        self.offset
            .set_if_changed(offset.clamp(0., self.maximum.get_val()));
        Ok(())
    }
}
