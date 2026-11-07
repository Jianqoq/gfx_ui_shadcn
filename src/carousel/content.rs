use super::{
    CarouselApi, CarouselOrientation,
    geometry::{Measurement, Slide},
    model::Content,
};
use crate::{bindings::Bindings, data, direction::Direction, native_alias::native_alias};
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect},
    hit_test::result::BoxHitTestResult,
    interaction::spatial_index::ClipRegion,
    layout::StyleExt,
    lib::taffy::{FlexDirection, LengthPercentageAuto, Overflow},
    macros::{WidgetTrace, component},
    prelude::*,
    scene::scene_ctx::SceneCtx,
    var::State,
};

#[component(hierarchy:root {track})]
pub struct CarouselSurface {
    #[child]
    #[clip]
    pub root: Rect,
    #[child]
    #[view_transform]
    pub track: DynChildren,
}

#[derive(WidgetTrace)]
pub struct CarouselContent {
    #[widget_trace]
    pub inner: Box<CarouselSurface>,
    api: Option<CarouselApi>,
    bindings: Bindings,
    data: data::Provider,
    measurement: Measurement,
}
impl CarouselContent {
    /// Spacing is the same physical inset used on each CarouselItem. The leading negative
    /// margin cancels it and participates in the actual track width used by snap layout.
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        api: &CarouselApi,
        spacing: f32,
    ) -> gfx_ui::errors::Result<()> {
        require_spacing(spacing)?;
        let model = api.model()?;
        model.validate(ctx)?;
        self.bindings.clear();
        model.attach(
            ctx,
            Content {
                viewport: self.id(),
                track: self.inner.track.id(),
            },
            &self.bindings,
        )?;
        self.api = Some(api.clone());
        self.data.bind(
            ctx,
            &State::new(data::Attributes::default().with("slot", "carousel-content")),
        )?;
        let orientation = model.0.orientation.clone();
        let direction = model.0.direction.clone();
        let o = orientation.clone();
        let d = direction.clone();
        self.inner
            .root
            .width(pct(100.))
            .min_width(px(0.))
            .min_height(px(0.))
            .overflow_x(Overflow::Hidden)
            .overflow_y(Overflow::Hidden)
            .clip_children(true)
            .align_items(align_stretch())
            .flex_direction(flex_column())
            .color(Color::TRANSPARENT);
        self.inner
            .track
            .flex_direction(&self.bindings.cell(
                [orientation.dependency(), direction.dependency()],
                move || match (o.get_val(), d.get_val()) {
                    (CarouselOrientation::Vertical, _) => FlexDirection::Column,
                    (CarouselOrientation::Horizontal, Direction::Rtl) => FlexDirection::RowReverse,
                    _ => FlexDirection::Row,
                },
            ))
            .align_items(align_stretch())
            // The pinned shadcn wrapper uses physical -ml-4, including in RTL.
            .margin_left(&self.bindings.cell([orientation.dependency()], {
                let orientation = orientation.clone();
                move || {
                    LengthPercentageAuto::length(
                        if orientation.get_val() == CarouselOrientation::Horizontal {
                            -spacing
                        } else {
                            0.
                        },
                    )
                }
            }))
            .margin_top(&self.bindings.cell([orientation.dependency()], move || {
                LengthPercentageAuto::length(
                    if orientation.get_val() == CarouselOrientation::Vertical {
                        -spacing
                    } else {
                        0.
                    },
                )
            }))
            .surface_mut()
            .translate(&model.0.track);
        Ok(())
    }
}

pub(super) fn require_spacing(spacing: f32) -> anyhow::Result<()> {
    anyhow::ensure!(
        spacing.is_finite() && spacing >= 0.,
        "Invalid Carousel spacing"
    );
    Ok(())
}

fn build(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<CarouselContent>> {
    ctx.construct(|ctx| {
        let inner = CarouselSurface::build(ctx)?;
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        let data = data::Provider::new(ctx, inner.root.as_ref())?;
        Ok(Box::new(CarouselContent {
            inner,
            api: None,
            bindings,
            data,
            measurement: Measurement::default(),
        }))
    })
}
fn before(
    widget: &mut CarouselContent,
    ctx: &mut BuildContext,
    visible: bool,
) -> gfx_ui::errors::Result<bool> {
    widget.inner.before_compute_layout(ctx, visible)
}
fn hit(
    widget: &CarouselContent,
    out: &mut BoxHitTestResult,
    point: (f32, f32),
    clip: Option<&ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    widget.inner.hit_test(out, point, clip)
}
fn after(widget: &mut CarouselContent, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
    let Some(model) = widget.api.as_ref().and_then(|api| api.model().ok()) else {
        return Ok(false);
    };
    let base = widget.inner.root.get_base();
    let size = base.get_size();
    model.input_geometry(base.inverse_world_transform(), size);
    let (width, height) = size;
    let orientation = model.0.orientation.get_val();
    let vertical = orientation == CarouselOrientation::Vertical;
    let rtl = !vertical && model.0.direction.get_val() == Direction::Rtl;
    let main = |x, y| orientation.main(f64::from(x), f64::from(y));
    let viewport_size = main(width, height);
    let track = ctx.tree.node(widget.inner.track.id())?;
    let layout = track.layout();
    let track_size = main(layout.size.width, layout.size.height).round();
    let track_start = main(layout.location.x, layout.location.y).round();
    let viewport_start = if rtl {
        track_start + track_size - viewport_size
    } else {
        -track_start
    };
    let measurement = &mut widget.measurement;
    measurement.track = track_size;
    measurement.viewport_start = viewport_start;
    measurement.viewport_size = viewport_size;
    measurement.slides.clear();
    for id in track.child_ids() {
        let node = ctx.tree.node(id)?;
        let layout = node.layout();
        let size = main(layout.size.width, layout.size.height).round();
        let start = main(layout.location.x, layout.location.y).round();
        let end_margin = if vertical {
            layout.margin.bottom
        } else if rtl {
            layout.margin.left
        } else {
            layout.margin.right
        };
        measurement.slides.push(Slide {
            id,
            size,
            start: if rtl {
                track_size - start - size
            } else {
                start
            },
            end_margin: f64::from(end_margin),
        });
    }
    // Nested dynamic mounts commit on the next native preparation. Publishing an
    // empty Init now would discard the authored starting index before slides exist.
    if measurement.slides.is_empty()
        && !model.is_initialized()
        && ctx.build_context().has_pending_widget_mutations()
    {
        return Ok(false);
    }
    let changed = model.measure(measurement)?;
    Ok(model.reveal_focused(ctx)? || changed)
}
native_alias!([] CarouselContent => CarouselSurface, build:build, before:before, hit:hit, after:after);
