use super::{AnchorRect, Placement, Position, Side};
use crate::{
    anchored,
    bindings::Bindings,
    direction::{DirectionReading, use_direction},
    native_alias::native_alias,
    style::Style,
    theme::{Theme, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect},
    ids::ElementId,
    layout::StyleExt,
    lib::{peniko::kurbo::Affine, taffy::Overflow},
    macros::{WidgetTrace, component},
    prelude::*,
    props::{BorderRadius, RectShadow, RectShadowLayer},
    scene::scene_ctx::SceneCtx,
    semantics::SemanticRole,
    text::TextStyle,
    var::StateCell,
};
#[derive(Clone, Copy)]
pub struct PopoverContentProps<'a> {
    pub anchor: &'a StateCell<Option<AnchorRect>>,
    pub position: Position,
    pub position_source: Option<&'a StateCell<Position>>,
    pub progress: Option<&'a StateCell<f32>>,
    pub viewport: Option<&'a StateCell<(f32, f32)>>,
}
impl<'a> PopoverContentProps<'a> {
    pub fn new(anchor: &'a StateCell<Option<AnchorRect>>) -> Self {
        Self {
            anchor,
            position: Position::default(),
            position_source: None,
            progress: None,
            viewport: None,
        }
    }
}
#[doc(hidden)]
#[component(hierarchy:root {popup {body}})]
pub struct PopoverSurface<W: Widget + StyleExt + 'static> {
    #[child]
    pub root: Rect,
    #[child]
    #[portal]
    #[view_transform]
    #[opacity]
    pub popup: Rect,
    #[child]
    pub body: W,
}
/// One real popup portal, not a full-window pointer surface. Caller content is never reconstructed
/// for hover, placement, theme, direction, scrolling, resize or animation samples.
#[derive(WidgetTrace)]
pub struct PopoverContent<W: Widget + StyleExt + 'static = DynChildren> {
    #[widget_trace]
    pub inner: Box<PopoverSurface<W>>,
    bindings: Bindings,
    direction: DirectionReading,
    size: StateCell<(f32, f32)>,
    origin: StateCell<(f32, f32)>,
    viewport: StateCell<(f32, f32)>,
    accepted: StateCell<Option<Placement>>,
    matrix: StateCell<Affine>,
    bounds: StateCell<Option<AnchorRect>>,
}
fn build<W: Widget + StyleExt + 'static>(
    ctx: &mut BuildContext,
) -> gfx_ui::errors::Result<Box<PopoverContent<W>>> {
    let inner = PopoverSurface::build(ctx)?;
    let bindings = Bindings::default();
    bindings.attach(ctx, inner.id())?;
    let direction = use_direction(ctx, inner.root.as_ref())?;
    let viewport = StateCell::new(ctx.viewport_size().unwrap_or((960.0, 720.0)));
    let mut result = Box::new(PopoverContent {
        inner,
        bindings,
        direction,
        size: StateCell::new((0.0, 0.0)),
        origin: StateCell::new((0.0, 0.0)),
        viewport: viewport.clone(),
        accepted: StateCell::new(None),
        matrix: StateCell::new(Affine::IDENTITY),
        bounds: StateCell::new(None),
    });
    result
        .inner
        .root
        .color(Color::TRANSPARENT)
        .position(absolute())
        .inset_left(px(0.0))
        .inset_top(px(0.0))
        .width(px(0.0))
        .height(px(0.0))
        .overflow_x(Overflow::Clip)
        .overflow_y(Overflow::Clip);
    result
        .inner
        .popup
        .position(absolute())
        .inset_left(px(0.0))
        .inset_top(px(0.0))
        .translate(&result.matrix);
    result
        .inner
        .root
        .on_viewport_resize_before_layout(ctx, move |e| {
            viewport.set_if_changed(e.window_size()?);
            Ok(())
        });
    Ok(result)
}
fn before<W: Widget + StyleExt + 'static>(
    value: &mut PopoverContent<W>,
    ctx: &mut BuildContext,
    visible: bool,
) -> gfx_ui::errors::Result<bool> {
    value.direction.prepare(ctx)?;
    if let Some(viewport) = ctx.viewport_size() {
        value.viewport.set_if_changed(viewport);
    }
    value.inner.before_compute_layout(ctx, visible)
}
fn after<W: Widget + StyleExt + 'static>(
    value: &mut PopoverContent<W>,
    ctx: &mut SceneCtx,
) -> gfx_ui::errors::Result<bool> {
    let old = value.matrix.get_val();
    let panel = &value.inner.popup;
    value.size.set_if_changed(panel.get_base().get_size());
    // Read the current portal's neutral Taffy origin, not its painted/previously translated origin.
    let parent = panel.get_base().get_parent_pos();
    let local = ctx.tree.layout(panel.id())?.location;
    value
        .origin
        .set_if_changed((parent.0 + local.x, parent.1 + local.y));
    Ok(old != value.matrix.get_val())
}
fn projected<W: Widget + StyleExt + 'static>(
    value: &mut PopoverContent<W>,
    _: &mut SceneCtx,
) -> gfx_ui::errors::Result<()> {
    let bounds = if value
        .accepted
        .get_val()
        .is_some_and(|placement| !placement.anchor_hidden)
    {
        let bounds = value.inner.popup.get_base().world_bounds();
        Some(AnchorRect {
            x: bounds.x0,
            y: bounds.y0,
            width: bounds.width(),
            height: bounds.height(),
        })
    } else {
        None
    };
    value.bounds.set_if_changed(bounds);
    Ok(())
}
fn hit<W: Widget + StyleExt + 'static>(
    value: &PopoverContent<W>,
    out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    point: (f32, f32),
    clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    value.inner.hit_test(out, point, clip)
}
native_alias!([<W:Widget+StyleExt+'static>] PopoverContent<W> => PopoverSurface<W>,build:build,before:before,hit:hit,after:after,projected:projected);
impl<W: Widget + StyleExt + 'static> PopoverContent<W> {
    pub fn popup_id(&self) -> ElementId {
        self.inner.popup.id()
    }
    pub fn body_mut(&mut self) -> &mut Box<W> {
        &mut self.inner.body
    }
    pub fn placement(&self) -> StateCell<Option<Placement>> {
        self.accepted.clone()
    }
    pub fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: PopoverContentProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        let position = props
            .position_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.position));
        position.get_val().validate()?;
        self.bindings.clear();
        let b = &self.bindings;
        let viewport = props
            .viewport
            .cloned()
            .unwrap_or_else(|| self.viewport.clone());
        let progress = props
            .progress
            .cloned()
            .unwrap_or_else(|| StateCell::new(1.0));
        let (a, s, v, p, d) = (
            props.anchor.clone(),
            self.size.clone(),
            viewport,
            position.clone(),
            self.direction.source(),
        );
        let reading = b.cell(
            [
                a.dependency(),
                s.dependency(),
                v.dependency(),
                p.dependency(),
                d.dependency(),
            ],
            move || {
                a.get_val()
                    .map(|a| {
                        let s = s.get_val();
                        let v = v.get_val();
                        anchored::resolve(
                            a,
                            (s.0.into(), s.1.into()),
                            (v.0.into(), v.1.into()),
                            p.get_val(),
                            d.get_val(),
                        )
                    })
                    .transpose()
            },
        );
        let accepted = self.accepted.clone();
        let reporter = ctx.error_reporter();
        b.watch(reading.as_state(), move |value| match value {
            Ok(value) => accepted.set_if_changed(value),
            Err(error) => reporter.report(anyhow::Error::from(error)),
        });
        // Match CSS visibility without removing measurement: gate the internal positioner, so
        // caller-owned popup semantics/availability are not overwritten when its anchor moves.
        let interaction = self.inner.root.interaction_handle();
        let semantics = self.inner.root.semantics_handle();
        b.watch(&self.accepted, move |placement| {
            let visible = placement.is_some_and(|p| !p.anchor_hidden);
            interaction.set_enabled(visible);
            semantics.set_excluded(!visible);
        });
        let (accepted, origin, paint, p, d) = (
            self.accepted.clone(),
            self.origin.clone(),
            progress.clone(),
            position,
            self.direction.source(),
        );
        let matrix = self.matrix.clone();
        let transform = b.cell(
            [
                accepted.dependency(),
                origin.dependency(),
                paint.dependency(),
                p.dependency(),
                d.dependency(),
            ],
            move || {
                let Some(placement) = accepted.get_val() else {
                    return Affine::IDENTITY;
                };
                let origin = origin.get_val();
                let progress = paint.get_val().clamp(0.0, 1.0);
                let remaining = f64::from(1.0 - progress);
                let (sx, sy) = match placement.rendered_side(p.get_val().side, d.get_val()) {
                    Side::Top => (0.0, 8.0),
                    Side::Bottom => (0.0, -8.0),
                    Side::Left | Side::InlineStart => (8.0, 0.0),
                    Side::Right | Side::InlineEnd => (-8.0, 0.0),
                };
                Affine::translate((
                    placement.x - f64::from(origin.0) + sx * remaining,
                    placement.y - f64::from(origin.1) + sy * remaining,
                )) * Affine::translate(placement.origin)
                    * Affine::scale(0.95 + 0.05 * f64::from(progress))
                    * Affine::translate((-placement.origin.0, -placement.origin.1))
            },
        );
        b.watch(transform.as_state(), move |value| {
            matrix.set_if_changed(value)
        });
        let (accepted, paint) = (self.accepted.clone(), progress.clone());
        self.inner.popup.opacity(
            &b.cell([accepted.dependency(), paint.dependency()], move || {
                if accepted.get_val().is_some_and(|p| !p.anchor_hidden) {
                    paint.get_val()
                } else {
                    0.0
                }
            }),
        );
        let paint = progress.clone();
        self.inner
            .popup
            .pixel_snap_scope(&b.cell([paint.dependency()], move || paint.get_val() == 1.0));
        let (tokens, style) = (theme.tokens.clone(), theme.style.clone());
        self.inner
            .popup
            .width(px(288.0))
            .semantic_role(SemanticRole::Dialog)
            .color(b.value([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().popover)
            }));
        self.inner.popup.interaction_handle().set_focus_target(true);
        self.inner.popup.interaction_handle().set_tab_stop(false);
        self.inner
            .body
            .width(pct(100.0))
            .flex_direction(flex_column());
        let style_pad = style.clone();
        self.inner
            .popup
            .pad(&b.cell([style_pad.dependency()], move || {
                gfx_ui::lib::taffy::LengthPercentage::length(
                    if style_pad.get_val() == Style::Nova {
                        10.0
                    } else {
                        16.0
                    },
                )
            }));
        let style_gap = style.clone();
        self.inner
            .body
            .gap(&b.cell([style_gap.dependency()], move || {
                gfx_ui::lib::taffy::LengthPercentage::length(
                    if style_gap.get_val() == Style::Nova {
                        10.0
                    } else {
                        16.0
                    },
                )
            }));
        let (tokens, style) = (theme.tokens.clone(), style);
        self.inner.popup.border_radius(&b.cell(
            [tokens.dependency(), style.dependency()],
            move || {
                BorderRadius::all(
                    tokens.get_val().radius
                        * if style.get_val() == Style::Nova {
                            1.0
                        } else {
                            0.8
                        },
                )
            },
        ));
        let tokens = theme.tokens.clone();
        self.inner
            .popup
            .shadows(b.value([tokens.dependency()], move || {
                vec![
                    RectShadowLayer::new(
                        RectShadow::new(0.0, 0.0, 0.0).outer().spread(1.0),
                        alpha(tokens.get_val().foreground, 0.1),
                    ),
                    RectShadowLayer::new(
                        RectShadow::new(0.0, 4.0, 3.0).outer().spread(-1.0),
                        Color::rgba(0, 0, 0, 0.1),
                    ),
                    RectShadowLayer::new(
                        RectShadow::new(0.0, 2.0, 2.0).outer().spread(-2.0),
                        Color::rgba(0, 0, 0, 0.1),
                    ),
                ]
            }));
        let tokens = theme.tokens.clone();
        ctx.provide_text_style(
            self.popup_id(),
            b.value([tokens.dependency()], move || TextStyle {
                family: Some(crate::theme::FONT_FAMILY),
                font_size: Some(14.0),
                line_height: Some(20.0),
                color: Some(Brush::Solid(tokens.get_val().popover_foreground)),
                ..Default::default()
            }),
        )?;
        Ok(())
    }
}
impl PopoverContent<DynChildren> {
    pub fn body(&self) -> gfx_ui::elements::DynChildrenHandle {
        self.inner.body.handle()
    }
}

#[derive(Clone)]
pub(crate) struct ContentConfiguration {
    pub position: StateCell<Position>,
    pub viewport: Option<StateCell<(f32, f32)>>,
}
impl<P: Clone + 'static, W: Widget + StyleExt + gfx_ui::build::WidgetTraceNode + 'static>
    crate::dialog::PopupSurface<P> for PopoverContent<W>
{
    type Config = ContentConfiguration;
    fn configure_surface(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &crate::dialog::DialogContext<P>,
        sources: crate::dialog::SurfaceSources<'_>,
        config: &Self::Config,
    ) -> gfx_ui::errors::Result<()> {
        self.configure(
            ctx,
            theme,
            PopoverContentProps {
                anchor: sources.anchor,
                position: config.position.get_val(),
                position_source: Some(&config.position),
                progress: Some(sources.progress),
                viewport: config.viewport.as_ref(),
            },
        )?;
        context.register_hover_popup(
            ctx,
            self.popup_id(),
            &self.bounds,
            &self.accepted,
            &self.bindings,
        )?;
        let id = self.popup_id();
        let weak = context.clone();
        self.inner
            .popup
            .on_hovered(ctx, move |_| weak.hover_popup_enter(id));
        let weak = context.clone();
        self.inner
            .popup
            .on_hovered_out(ctx, move |e| weak.hover_popup_leave(id, e.pointer()));
        Ok(())
    }
    fn panel(&mut self) -> &mut Rect {
        &mut self.inner.popup
    }
}
