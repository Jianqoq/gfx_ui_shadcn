//! An actual native portal and measured arrow, with no dialog semantics or focus stealing.
mod shortcuts;

use super::{AnchorRect, Placement, Position, Side};
use crate::{
    anchored_view::{AnchorAvailability, AnchoredContentProps, AnchoredLayout},
    data::{Attributes, Provider},
    native_alias::native_alias,
    theme::Theme,
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect},
    ids::ElementId,
    layout::StyleExt,
    lib::{
        peniko::kurbo::Affine,
        taffy::{self, Overflow},
    },
    macros::{WidgetTrace, component},
    prelude::*,
    props::BorderRadius,
    scene::scene_ctx::SceneCtx,
    text::TextStyle,
    var::{State, StateCell},
};
#[derive(Clone, Copy)]
pub struct TooltipContentProps<'a> {
    pub anchor: &'a StateCell<Option<AnchorRect>>,
    pub position: Position,
    pub position_source: Option<&'a StateCell<Position>>,
    pub offsets: Option<&'a State<super::PositionOffsets>>,
    pub progress: Option<&'a StateCell<f32>>,
    pub viewport: Option<&'a StateCell<(f32, f32)>>,
    pub layout_direction: Option<&'a StateCell<crate::direction::Direction>>,
}
impl<'a> TooltipContentProps<'a> {
    pub fn new(anchor: &'a StateCell<Option<AnchorRect>>) -> Self {
        Self {
            anchor,
            position: Position {
                side: Side::Top,
                ..Default::default()
            },
            position_source: None,
            offsets: None,
            progress: None,
            viewport: None,
            layout_direction: None,
        }
    }
}
#[doc(hidden)]
#[component(hierarchy:root {popup {body arrow}})]
pub struct TooltipSurface<W: Widget + StyleExt + 'static> {
    #[child]
    pub root: Rect,
    #[child]
    #[portal]
    #[view_transform]
    #[opacity]
    pub popup: Rect,
    #[child]
    pub body: W,
    #[child]
    #[view_transform]
    pub arrow: Rect,
}
#[derive(WidgetTrace)]
pub struct TooltipContent<W: Widget + StyleExt + 'static = DynChildren> {
    #[widget_trace]
    pub inner: Box<TooltipSurface<W>>,
    layout: AnchoredLayout,
    boundary: crate::portal_boundary::Boundary,
    _slot: Provider,
    shortcuts: shortcuts::Part,
    arrow_origin: StateCell<(f32, f32)>,
    pointer_events: StateCell<bool>,
    cursor_bindings: crate::bindings::Bindings,
}
fn build<W: Widget + StyleExt + 'static>(
    ctx: &mut BuildContext,
) -> gfx_ui::errors::Result<Box<TooltipContent<W>>> {
    let mut inner = TooltipSurface::build(ctx)?;
    let boundary =
        crate::portal_boundary::Boundary::new(ctx, inner.root.as_ref(), inner.popup.as_ref())?;
    let slot = Provider::new(ctx, inner.popup.as_ref())?;
    slot.bind(
        ctx,
        &State::new(Attributes::default().with("slot", "tooltip-content")),
    )?;
    let mut shortcuts = shortcuts::Part::new(ctx, inner.popup.as_ref(), ())?;
    shortcuts.verify_layout_inputs(ctx)?;
    let layout = AnchoredLayout::new(ctx, inner.root.as_mut())?;
    inner
        .root
        .color(Color::TRANSPARENT)
        .position(absolute())
        .inset_left(px(0.0))
        .inset_top(px(0.0))
        .width(px(0.0))
        .height(px(0.0))
        .overflow_x(Overflow::Clip)
        .overflow_y(Overflow::Clip);
    inner
        .popup
        .position(absolute())
        .inset_left(px(0.0))
        .inset_top(px(0.0))
        .translate(&layout.matrix());
    inner
        .arrow
        .position(absolute())
        .inset_left(px(0.0))
        .inset_top(px(0.0))
        .width(px(10.0))
        .height(px(10.0))
        .border_radius(BorderRadius::all(2.0))
        .exclude_from_semantics();
    let cursor_bindings = crate::bindings::Bindings::default();
    cursor_bindings.attach(ctx, inner.root.id())?;
    Ok(Box::new(TooltipContent {
        inner,
        layout,
        boundary,
        _slot: slot,
        shortcuts,
        arrow_origin: StateCell::new((0.0, 0.0)),
        pointer_events: StateCell::new(true),
        cursor_bindings,
    }))
}
fn before<W: Widget + StyleExt + 'static>(
    value: &mut TooltipContent<W>,
    ctx: &mut BuildContext,
    visible: bool,
) -> gfx_ui::errors::Result<bool> {
    value.boundary.prepare(ctx)?;
    value.shortcuts.prepare(ctx)?;
    value.layout.prepare(ctx)?;
    value.inner.before_compute_layout(ctx, visible)
}
fn after<W: Widget + StyleExt + 'static>(
    value: &mut TooltipContent<W>,
    ctx: &mut SceneCtx,
) -> gfx_ui::errors::Result<bool> {
    let changed = value.layout.measure(ctx, value.inner.popup.as_ref())?;
    let origin = ctx.tree.layout(value.inner.arrow.id())?.location;
    let next = (origin.x, origin.y);
    let moved = value.arrow_origin.get_val() != next;
    value.arrow_origin.set_if_changed(next);
    Ok(changed || moved)
}
fn projected<W: Widget + StyleExt + 'static>(
    value: &mut TooltipContent<W>,
    _: &mut SceneCtx,
) -> gfx_ui::errors::Result<()> {
    value.layout.project(value.inner.popup.as_ref());
    Ok(())
}
fn hit<W: Widget + StyleExt + 'static>(
    value: &TooltipContent<W>,
    out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    point: (f32, f32),
    clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    if value.pointer_events.get_val() {
        value.inner.hit_test(out, point, clip)
    } else {
        Ok(false)
    }
}
fn hit_portals<W: Widget + StyleExt + 'static>(
    value: &TooltipContent<W>,
    out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    point: (f32, f32),
) -> gfx_ui::errors::Result<bool> {
    if value.pointer_events.get_val() {
        value.inner.hit_test_portals(out, point)
    } else {
        Ok(false)
    }
}
native_alias!([<W:Widget+StyleExt+'static>] TooltipContent<W> => TooltipSurface<W>,build:build,before:before,hit:hit,after:after,projected:projected,portal_hit:hit_portals);
impl<W: Widget + StyleExt + 'static> TooltipContent<W> {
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
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: TooltipContentProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        // Validate before retiring the hosted reference: rejected public configuration must
        // leave its working cursor projection subscribed. This fixes replacement ordering.
        self.layout.prepare(ctx)?;
        props
            .position_source
            .map_or(props.position, StateCell::get_val)
            .validate()?;
        self.cursor_bindings.clear();
        self.configure_viewport(ctx, theme, props, None)?;
        self.layout
            .set_availability(AnchorAvailability::VisibleReference);
        Ok(())
    }
    fn configure_viewport(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: TooltipContentProps<'_>,
        viewport_override: Option<&StateCell<Option<(f32, f32)>>>,
    ) -> gfx_ui::errors::Result<()> {
        let position = props
            .position_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.position));
        self.layout.configure(
            ctx,
            self.inner.root.as_mut(),
            self.inner.popup.as_mut(),
            AnchoredContentProps {
                anchor: props.anchor,
                position: props.position,
                position_source: Some(&position),
                offsets: props.offsets,
                progress: props.progress,
                viewport: props.viewport,
                layout_direction: props.layout_direction,
            },
            (10.0, 10.0),
            viewport_override,
        )?;
        self.pointer_events.set_if_changed(true);
        let b = &self.layout.bindings;
        let shortcut = self.shortcuts.facts();
        self.inner
            .popup
            .width(taffy::Dimension::fit_content())
            .max_width(px(320.0))
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(6.0))
            .pad_top(px(6.0))
            .pad_bottom(px(6.0))
            .pad_left(px(12.0))
            .pad_right(&b.cell([shortcut.dependency()], move || {
                taffy::LengthPercentage::length(if shortcut.get_val() { 6.0 } else { 12.0 })
            }));
        // W represents the caller's child fragment. Preserve Popup's inline-flex gap instead
        // of losing it inside the native composition root; authored W styles may override it.
        self.inner
            .body
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(6.0));
        self.inner.popup.interaction_handle().set_focus_target(true);
        self.inner.popup.interaction_handle().set_tab_stop(false);
        let t = theme.tokens.clone();
        self.inner.popup.color(b.value([t.dependency()], move || {
            Brush::Solid(t.get_val().foreground)
        }));
        let t = theme.tokens.clone();
        self.inner
            .popup
            .border_radius(&b.cell([t.dependency()], move || {
                BorderRadius::all(t.get_val().radius * 0.8)
            }));
        let t = theme.tokens.clone();
        self.inner.arrow.color(b.value([t.dependency()], move || {
            Brush::Solid(t.get_val().foreground)
        }));
        let t = theme.tokens.clone();
        ctx.provide_default_text_style(
            self.popup_id(),
            b.value([t.dependency()], move || TextStyle {
                font_size: Some(12.0),
                line_height: Some(16.0.into()),
                color: Some(Brush::Solid(t.get_val().background)),
                ..Default::default()
            }),
        )?;
        let local_origin = self.arrow_origin.clone();
        let accepted = self.layout.accepted.clone();
        let offset = self.layout.arrow.clone();
        let size = self.layout.size();
        let direction = self.layout.direction();
        self.inner.arrow.translate(&b.cell(
            [
                accepted.dependency(),
                offset.dependency(),
                size.dependency(),
                direction.dependency(),
                position.dependency(),
                local_origin.dependency(),
            ],
            move || {
                let Some(p) = accepted.get_val() else {
                    return Affine::IDENTITY;
                };
                let (w, h) = size.get_val().unwrap_or_default();
                let cross = offset.get_val().unwrap_or(0.0);
                // Preserve the official logical-side selectors, including their physical arrow edge in RTL.
                let (x, y) = match p.rendered_side(position.get_val().side, direction.get_val()) {
                    Side::Top => (cross, f64::from(h) - 7.0),
                    Side::Bottom => (cross, -3.0),
                    Side::Left | Side::InlineStart => {
                        (f64::from(w) - 6.0, f64::from(h) / 2.0 - 5.0)
                    }
                    Side::Right | Side::InlineEnd => (-4.0, f64::from(h) / 2.0 - 5.0),
                };
                // The source arrow is positioned against Positioner, outside Popup's border
                // coordinate system. Remove the actual native child origin before projecting.
                let local = local_origin.get_val();
                Affine::translate((x + 5.0 - f64::from(local.0), y + 5.0 - f64::from(local.1)))
                    * Affine::rotate(std::f64::consts::FRAC_PI_4)
                    * Affine::translate((-5.0, -5.0))
            },
        ));
        Ok(())
    }
}
impl TooltipContent<DynChildren> {
    pub fn body(&self) -> gfx_ui::elements::DynChildrenHandle {
        self.inner.body.handle()
    }
}

#[cfg(test)]
mod tests;

#[derive(Clone)]
pub(crate) struct ContentConfiguration {
    pub(super) cursor: super::cursor::CursorTracking,
    pub pointer_events: StateCell<bool>,
    pub position: StateCell<Position>,
    pub offsets: State<super::PositionOffsets>,
    pub viewport: StateCell<Option<(f32, f32)>>,
    pub layout_direction: StateCell<crate::direction::Direction>,
}
impl<P: Clone + 'static, W: Widget + StyleExt + gfx_ui::build::WidgetTraceNode + 'static>
    crate::dialog::PopupSurface<P> for TooltipContent<W>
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
        config.cursor.prepare(context);
        self.cursor_bindings.clear();
        let anchor = config.cursor.project(&self.cursor_bindings, sources.anchor);
        self.configure_viewport(
            ctx,
            theme,
            TooltipContentProps {
                anchor: &anchor,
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
            .set_availability(AnchorAvailability::VisibleWithinOverride);
        self.layout.bind_anchor_clipping(sources.anchor_clipped);
        let output = self.pointer_events.clone();
        self.layout
            .bindings
            .watch(&config.pointer_events, move |value| {
                output.set_if_changed(value)
            });
        context.register_hover_popup(
            ctx,
            self.popup_id(),
            &self.layout.bounds,
            &self.layout.accepted,
            &self.layout.bindings,
        )?;
        let id = self.popup_id();
        let entered = context.clone();
        self.inner
            .popup
            .on_hovered(ctx, move |_| entered.hover_popup_enter(id));
        let left = context.clone();
        self.inner
            .popup
            .on_hovered_out(ctx, move |e| left.hover_popup_leave(id, e.pointer()));
        Ok(())
    }
    fn panel(&mut self) -> &mut Rect {
        &mut self.inner.popup
    }
}
