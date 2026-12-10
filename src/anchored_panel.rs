//! Shared retained panel geometry/paint for the source Popover and HoverCard recipes.
use crate::anchored::{Placement, Position};
use crate::anchored_view::{AnchorAvailability, AnchoredContentProps};
use std::marker::PhantomData;

#[doc(hidden)]
pub trait PanelRecipe: 'static {
    type Props<'a>;
    fn anchored<'a>(props: Self::Props<'a>) -> AnchoredContentProps<'a>;
    const WIDTH: f32;
    const ROLE: SemanticRole;
    const SOURCE_SLOT: Option<&'static str> = None;
    const ROOT_KEEPS_OPEN_WITHOUT_ANCHOR: bool = false;
    fn gap(style: Style) -> f32;
    fn radius(style: Style) -> f32;
}
#[doc(hidden)]
pub struct PopoverRecipe;
impl PanelRecipe for PopoverRecipe {
    type Props<'a> = AnchoredContentProps<'a>;
    fn anchored<'a>(props: Self::Props<'a>) -> AnchoredContentProps<'a> {
        props
    }
    const WIDTH: f32 = 288.0;
    const ROLE: SemanticRole = SemanticRole::Dialog;
    const SOURCE_SLOT: Option<&'static str> = Some("popover-content");
    const ROOT_KEEPS_OPEN_WITHOUT_ANCHOR: bool = true;
    fn gap(style: Style) -> f32 {
        if style == Style::Nova { 10.0 } else { 16.0 }
    }
    fn radius(style: Style) -> f32 {
        if style == Style::Nova { 1.0 } else { 0.8 }
    }
}
#[doc(hidden)]
pub struct HoverCardRecipe;
impl PanelRecipe for HoverCardRecipe {
    type Props<'a> = crate::hover_card::HoverCardContentProps<'a>;
    fn anchored<'a>(props: Self::Props<'a>) -> AnchoredContentProps<'a> {
        props.anchored()
    }
    const WIDTH: f32 = 256.0;
    const ROLE: SemanticRole = SemanticRole::Generic;
    const ROOT_KEEPS_OPEN_WITHOUT_ANCHOR: bool = true;
    fn gap(_: Style) -> f32 {
        0.0
    }
    fn radius(_: Style) -> f32 {
        1.0
    }
}
use crate::{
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
    lib::taffy::Overflow,
    macros::{WidgetTrace, component},
    prelude::*,
    props::{BorderRadius, RectShadow, RectShadowLayer},
    scene::scene_ctx::SceneCtx,
    semantics::SemanticRole,
    text::TextStyle,
    var::{State, StateCell},
};
#[doc(hidden)]
#[component(hierarchy:root {popup {body}})]
pub struct AnchoredSurface<W: Widget + StyleExt + 'static> {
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
pub struct AnchoredPanel<W: Widget + StyleExt + 'static, R: PanelRecipe> {
    #[widget_trace]
    pub inner: Box<AnchoredSurface<W>>,
    layout: crate::anchored_view::AnchoredLayout,
    boundary: crate::portal_boundary::Boundary,
    _source_slot: Option<crate::data::Provider>,
    recipe: PhantomData<R>,
}
fn build<W: Widget + StyleExt + 'static, R: PanelRecipe>(
    ctx: &mut BuildContext,
) -> gfx_ui::errors::Result<Box<AnchoredPanel<W, R>>> {
    let mut inner = AnchoredSurface::build(ctx)?;
    let boundary =
        crate::portal_boundary::Boundary::new(ctx, inner.root.as_ref(), inner.popup.as_ref())?;
    let layout = crate::anchored_view::AnchoredLayout::new(ctx, inner.root.as_mut())?;
    let source_slot = R::SOURCE_SLOT
        .map(|slot| crate::data::Provider::slot(ctx, inner.popup.as_ref(), slot))
        .transpose()?;
    let mut result = Box::new(AnchoredPanel {
        inner,
        layout,
        boundary,
        _source_slot: source_slot,
        recipe: PhantomData,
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
        .translate(&result.layout.matrix());
    Ok(result)
}
fn before<W: Widget + StyleExt + 'static, R: PanelRecipe>(
    value: &mut AnchoredPanel<W, R>,
    ctx: &mut BuildContext,
    visible: bool,
) -> gfx_ui::errors::Result<bool> {
    value.boundary.prepare(ctx)?;
    value.layout.prepare(ctx)?;
    value.inner.before_compute_layout(ctx, visible)
}
fn after<W: Widget + StyleExt + 'static, R: PanelRecipe>(
    value: &mut AnchoredPanel<W, R>,
    ctx: &mut SceneCtx,
) -> gfx_ui::errors::Result<bool> {
    value.layout.measure(ctx, value.inner.popup.as_ref())
}
fn projected<W: Widget + StyleExt + 'static, R: PanelRecipe>(
    value: &mut AnchoredPanel<W, R>,
    _: &mut SceneCtx,
) -> gfx_ui::errors::Result<()> {
    value.layout.project(value.inner.popup.as_ref());
    Ok(())
}
fn hit<W: Widget + StyleExt + 'static, R: PanelRecipe>(
    value: &AnchoredPanel<W, R>,
    out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    point: (f32, f32),
    clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    value.inner.hit_test(out, point, clip)
}
native_alias!([<W:Widget+StyleExt+'static,R:PanelRecipe>] AnchoredPanel<W, R> => AnchoredSurface<W>,build:build,before:before,hit:hit,after:after,projected:projected);
impl<W: Widget + StyleExt + 'static, R: PanelRecipe> AnchoredPanel<W, R> {
    pub fn popup_id(&self) -> ElementId {
        self.inner.popup.id()
    }
    pub fn body_mut(&mut self) -> &mut Box<W> {
        &mut self.inner.body
    }
    pub fn placement(&self) -> StateCell<Option<Placement>> {
        self.layout.accepted.clone()
    }
    pub fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: R::Props<'_>,
    ) -> gfx_ui::errors::Result<()> {
        self.layout.inline_anchor = None;
        self.configure_viewport(ctx, theme, R::anchored(props), None)?;
        self.layout
            .set_availability(AnchorAvailability::VisibleReference);
        Ok(())
    }
    fn configure_viewport(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: AnchoredContentProps<'_>,
        viewport_override: Option<&StateCell<Option<(f32, f32)>>>,
    ) -> gfx_ui::errors::Result<()> {
        self.layout.configure(
            ctx,
            self.inner.root.as_mut(),
            self.inner.popup.as_mut(),
            props,
            (0.0, 0.0),
            viewport_override,
        )?;
        let b = &self.layout.bindings;
        let (tokens, style) = (theme.tokens.clone(), theme.style.clone());
        self.inner
            .popup
            .width(px(R::WIDTH))
            .semantic_role(R::ROLE)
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
                gfx_ui::lib::taffy::LengthPercentage::length(R::gap(style_gap.get_val()))
            }));
        let (tokens, style) = (theme.tokens.clone(), style);
        self.inner.popup.border_radius(
            &b.cell([tokens.dependency(), style.dependency()], move || {
                BorderRadius::all(tokens.get_val().radius * R::radius(style.get_val()))
            }),
        );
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
        ctx.provide_default_text_style(
            self.popup_id(),
            b.value([tokens.dependency()], move || TextStyle {
                family: Some(crate::theme::FONT_FAMILY),
                font_size: Some(14.0),
                line_height: Some(20.0.into()),
                color: Some(Brush::Solid(tokens.get_val().popover_foreground)),
                ..Default::default()
            }),
        )?;
        Ok(())
    }
}
impl<R: PanelRecipe> AnchoredPanel<DynChildren, R> {
    pub fn body(&self) -> gfx_ui::elements::DynChildrenHandle {
        self.inner.body.handle()
    }
}

#[derive(Clone)]
pub(crate) struct ContentConfiguration {
    pub position: StateCell<Position>,
    pub offsets: State<crate::anchored::PositionOffsets>,
    pub viewport: StateCell<Option<(f32, f32)>>,
    pub layout_direction: StateCell<crate::direction::Direction>,
}
impl<
    P: Clone + 'static,
    W: Widget + StyleExt + gfx_ui::build::WidgetTraceNode + 'static,
    R: PanelRecipe,
> crate::dialog::PopupSurface<P> for AnchoredPanel<W, R>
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
        self.layout.inline_anchor = context.inline_anchor();
        self.configure_viewport(
            ctx,
            theme,
            AnchoredContentProps {
                anchor: sources.anchor,
                position: config.position.get_val(),
                position_source: Some(&config.position),
                offsets: Some(&config.offsets),
                progress: Some(sources.progress),
                viewport: None,
                layout_direction: Some(&config.layout_direction),
            },
            Some(&config.viewport),
        )?;
        self.layout
            .set_availability(if R::ROOT_KEEPS_OPEN_WITHOUT_ANCHOR {
                AnchorAvailability::KeepOpen
            } else {
                AnchorAvailability::VisibleReference
            });
        self.layout.bind_anchor_clipping(sources.anchor_clipped);
        context.register_hover_popup(
            ctx,
            self.popup_id(),
            &self.layout.bounds,
            &self.layout.accepted,
            &self.layout.bindings,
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
