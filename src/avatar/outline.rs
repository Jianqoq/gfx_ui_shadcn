//! The actual after:border pseudo surface blends independently, below the z-10 badges.
use crate::{
    bindings::Bindings,
    native_alias::native_alias,
    theme::{Mode, Tokens},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Recording, RecordingResultExt, RecordingScopeExt, RenderCtx, Widget},
    elements::Rect,
    layout::StyleExt,
    lib::taffy::Position,
    macros::WidgetTrace,
    prelude::*,
    props::{BorderRadius, BorderWidths},
    rendering::backend::{
        Compose, Mix, RetainedLayerDescriptor,
        kurbo::{Rect as Bounds, Shape},
    },
    var::StateCell,
};
#[derive(WidgetTrace)]
pub(super) struct Outline {
    #[widget_trace]
    inner: Box<Rect>,
    bindings: Bindings,
    mode: StateCell<Mode>,
    descriptor: Option<([u64; 8], Mode)>,
    revision: u64,
}
fn build(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Outline>> {
    let mut inner = Rect::build(ctx)?;
    let bindings = Bindings::default();
    bindings.attach(ctx, inner.id())?;
    inner
        .position(Position::Absolute)
        .inset_left(px(0.0))
        .inset_top(px(0.0))
        .width(pct(100.0))
        .height(pct(100.0))
        .border_widths(BorderWidths::all(1.0))
        .color(Color::TRANSPARENT)
        .border_radius(BorderRadius::all(9999.0))
        .exclude_from_semantics();
    inner.interaction_handle().set_enabled(false);
    Ok(Box::new(Outline {
        inner,
        bindings,
        mode: StateCell::new(Mode::Light),
        descriptor: None,
        revision: 0,
    }))
}
fn before(v: &mut Outline, ctx: &mut BuildContext, visible: bool) -> gfx_ui::errors::Result<bool> {
    v.inner.before_compute_layout(ctx, visible)
}
fn hit(
    _: &Outline,
    _: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    _: (f32, f32),
    _: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    Ok(false)
}
fn render(v: &mut Outline, ctx: &mut RenderCtx) -> Recording {
    if !v.inner.is_visible() {
        return Recording::Continue(());
    }
    let (w, h) = v.inner.get_base().get_size();
    if w <= 0.0 || h <= 0.0 {
        return Recording::Continue(());
    }
    let transform = v.inner.get_base().world_transform();
    let path = Bounds::new(0.0, 0.0, w as f64, h as f64).to_path(0.1);
    let mix = if v.mode.get_val() == Mode::Dark {
        Mix::Lighten
    } else {
        Mix::Darken
    };
    // The descriptor is retained; an unchanged source/style never creates a second image or raster.
    let id = v.id().retained(16);
    let mut key = [0; 8];
    key[0] = (w as f64).to_bits();
    key[1] = (h as f64).to_bits();
    for (slot, value) in key[2..].iter_mut().zip(transform.as_coeffs()) {
        *slot = value.to_bits();
    }
    let descriptor = (key, v.mode.get_val());
    if v.descriptor != Some(descriptor) {
        v.descriptor = Some(descriptor);
        v.revision = v.revision.wrapping_add(1);
    }

    if !ctx
        .begin_retained_layer(
            id,
            v.revision,
            RetainedLayerDescriptor::Blend {
                path: path.clone(),
                transform,
                tolerance: 0.1,
                mix,
                compose: Compose::SrcOver,
            },
        )
        .recording()?
    {
        ctx.target_canvas
            .push_blend_layer(path, transform, 0.1, mix, Compose::SrcOver);
    }
    v.inner.render(ctx).finish_scope(|| {
        if !ctx.end_retained_layer(id)? {
            ctx.target_canvas.pop_layer();
        }
        Ok(())
    })
}
native_alias!([] Outline=>Rect,build:build,before:before,hit:hit,render:render);
impl Outline {
    pub fn configure(
        &mut self,
        _ctx: &BuildContext,
        tokens: &StateCell<Tokens>,
    ) -> gfx_ui::errors::Result<()> {
        self.bindings.clear();
        let source = tokens.clone();
        self.inner
            .border_color(self.bindings.value([source.dependency()], move || {
                Brush::Solid(source.get_val().border)
            }));
        let mode = self.mode.clone();
        self.bindings.watch(tokens, move |t| {
            mode.set_if_changed(t.mode);
        });
        Ok(())
    }
}
