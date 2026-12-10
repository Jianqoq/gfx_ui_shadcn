//! A foreground filter around the popup and its ordinary children. Portals paint separately.
use crate::{bindings::Bindings, native_alias::native_alias};
use gfx_ui::{
    build::{BuildContext, Opacitable, RenderCtx, Widget},
    elements::Rect,
    errors::Result,
    hit_test::result::BoxHitTestResult,
    interaction::spatial_index::ClipRegion,
    layout::StyleExt,
    macros::WidgetTrace,
    rendering::backend::{Filter, Radius, Region, RetainedLayerDescriptor, kurbo},
    var::StateCell,
};
use std::rc::Rc;

#[derive(WidgetTrace)]
pub(super) struct Popup {
    #[widget_trace]
    pub(super) inner: Box<Rect>,
    brightness: StateCell<f32>,
    filter_active: bool,
    filter_parameters: Option<(f32, (f32, f32))>,
    revision: u64,
}

impl Popup {
    fn construct(ctx: &mut BuildContext) -> Result<Box<Self>> {
        Ok(Box::new(Self {
            inner: Rect::build(ctx)?,
            brightness: StateCell::new(1.0),
            filter_active: false,
            filter_parameters: None,
            revision: 0,
        }))
    }

    fn before(&mut self, ctx: &mut BuildContext, visible: bool) -> Result<bool> {
        self.inner.before_compute_layout(ctx, visible)
    }

    fn hit(
        &self,
        hits: &mut BoxHitTestResult,
        point: (f32, f32),
        clip: Option<&ClipRegion>,
    ) -> Result<bool> {
        self.inner.hit_test(hits, point, clip)
    }

    pub(super) fn bind_brightness(&mut self, scope: &Bindings, brightness: StateCell<f32>) {
        let redraw = Rc::downgrade(&self.get_base().get_redraw_signal());
        scope.watch(&brightness, move |_| {
            if let Some(redraw) = redraw.upgrade() {
                redraw.set(true);
            }
        });
        self.brightness = brightness;
    }
}

native_alias!([] Popup => Rect, build:Popup::construct, before:Popup::before, hit:Popup::hit);

impl Opacitable for Popup {
    fn begin_opacity(&mut self, ctx: &mut RenderCtx<'_>) -> Result<bool> {
        let amount = self.brightness.get_val();
        let (width, height) = ctx.window_size;
        if amount == 1.0 || !self.inner.is_visible() || width <= 0.0 || height <= 0.0 {
            return Ok(true);
        }
        let parameters = (amount, ctx.window_size);
        if self.filter_parameters != Some(parameters) {
            self.filter_parameters = Some(parameters);
            self.revision = self.revision.wrapping_add(1);
        }
        // A color filter does not clip authored shadows, rings or child paint. Cover the
        // visible window, including paint outside the popup's border box.
        let region = Region::rect(
            kurbo::Rect::new(0.0, 0.0, f64::from(width), f64::from(height)),
            Radius::ZERO,
        );
        let filter = Filter::Brightness(amount);
        if !ctx.begin_retained_layer(
            self.id().retained(16),
            self.revision,
            RetainedLayerDescriptor::Filter {
                filter: filter.clone(),
                sample_region: region.clone(),
            },
        )? {
            ctx.target_canvas.push_filter_layer(filter, region);
        }
        self.filter_active = true;
        Ok(true)
    }

    fn end_opacity(&mut self, ctx: &mut RenderCtx<'_>) -> Result<()> {
        if std::mem::take(&mut self.filter_active)
            && !ctx.end_retained_layer(self.id().retained(16))?
        {
            ctx.target_canvas.pop_layer();
        }
        Ok(())
    }
}
