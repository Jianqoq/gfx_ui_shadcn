use super::{Placement, Position};
pub use crate::anchored_view::AnchoredContentProps as PopoverContentProps;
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
    var::StateCell,
};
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
    layout: crate::anchored_view::AnchoredLayout,
}
fn build<W: Widget + StyleExt + 'static>(
    ctx: &mut BuildContext,
) -> gfx_ui::errors::Result<Box<PopoverContent<W>>> {
    let mut inner = PopoverSurface::build(ctx)?;
    let layout = crate::anchored_view::AnchoredLayout::new(ctx, inner.root.as_mut())?;
    let mut result = Box::new(PopoverContent { inner, layout });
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
fn before<W: Widget + StyleExt + 'static>(
    value: &mut PopoverContent<W>,
    ctx: &mut BuildContext,
    visible: bool,
) -> gfx_ui::errors::Result<bool> {
    value.layout.prepare(ctx)?;
    value.inner.before_compute_layout(ctx, visible)
}
fn after<W: Widget + StyleExt + 'static>(
    value: &mut PopoverContent<W>,
    ctx: &mut SceneCtx,
) -> gfx_ui::errors::Result<bool> {
    value.layout.measure(ctx, value.inner.popup.as_ref())
}
fn projected<W: Widget + StyleExt + 'static>(
    value: &mut PopoverContent<W>,
    _: &mut SceneCtx,
) -> gfx_ui::errors::Result<()> {
    value.layout.project(value.inner.popup.as_ref());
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
        self.layout.accepted.clone()
    }
    pub fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: PopoverContentProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_viewport(ctx, theme, props, None)
    }
    fn configure_viewport(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: PopoverContentProps<'_>,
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
    pub viewport: StateCell<Option<(f32, f32)>>,
    pub layout_direction: StateCell<crate::direction::Direction>,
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
        self.configure_viewport(
            ctx,
            theme,
            PopoverContentProps {
                anchor: sources.anchor,
                position: config.position.get_val(),
                position_source: Some(&config.position),
                progress: Some(sources.progress),
                viewport: None,
                layout_direction: Some(&config.layout_direction),
            },
            Some(&config.viewport),
        )?;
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
