//! One retained portal surface: query edits change native rows, never recreate the popup owner.
mod lifecycle;
use super::{ComboboxAnchor, ComboboxContext};
pub use crate::anchored::{Align, AnchorRect, Position, Side};
use crate::{
    anchored_view::{AnchoredContentProps, AnchoredLayout},
    bindings::Bindings,
    data::{Attributes, Provider},
    style::Style,
    theme::{Theme, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget, WidgetTraceNode},
    elements::{DynChildren, Rect},
    layout::StyleExt,
    macros::{WidgetTrace, component},
    prelude::*,
    props::{BorderRadius, RectShadow, RectShadowLayer},
    scene::scene_ctx::SceneCtx,
    semantics::SemanticRole,
    var::StateCell,
};
use lifecycle::Lifecycle;
#[derive(Clone)]
pub struct ComboboxContentProps {
    pub position: Position,
    pub anchor: Option<ComboboxAnchor>,
    pub viewport: Option<StateCell<(f32, f32)>>,
}
impl Default for ComboboxContentProps {
    fn default() -> Self {
        Self {
            position: Position {
                side: Side::Bottom,
                align: Align::Start,
                side_offset: 6.,
                align_offset: 0.,
            },
            anchor: None,
            viewport: None,
        }
    }
}
#[component(hierarchy:root {popup {body}})]
pub(super) struct Surface<W: Widget + StyleExt + 'static> {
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
#[derive(WidgetTrace)]
pub struct ComboboxContent<
    T: Clone + PartialEq + 'static = String,
    W: Widget + StyleExt + 'static = DynChildren,
> {
    #[widget_trace]
    pub(super) inner: Box<Surface<W>>,
    layout: AnchoredLayout,
    boundary: crate::portal_boundary::Boundary,
    bindings: Bindings,
    data: Provider,
    _children_host: Provider,
    context: Option<ComboboxContext<T>>,
    lifecycle: Lifecycle,
    scale: StateCell<f32>,
    reference: Option<ComboboxAnchor>,
}
impl<T: Clone + PartialEq + 'static, W: Widget + StyleExt + WidgetTraceNode + 'static>
    ComboboxContent<T, W>
{
    fn construct(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        let mut inner = Surface::<W>::build(ctx)?;
        let boundary =
            crate::portal_boundary::Boundary::new(ctx, inner.root.as_ref(), inner.popup.as_ref())?;
        let layout = AnchoredLayout::new(ctx, inner.root.as_mut())?;
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        let data = Provider::new(ctx, inner.popup.as_ref())?;
        let children_host = Provider::children_host(ctx, inner.body.as_ref())?;
        inner
            .root
            .position(absolute())
            .inset_left(px(0.))
            .inset_top(px(0.))
            .width(px(0.))
            .height(px(0.))
            .color(Color::TRANSPARENT);
        inner
            .popup
            .position(absolute())
            .inset_left(px(0.))
            .inset_top(px(0.))
            .flex_direction(flex_column())
            .translate(&layout.matrix())
            .clip_children(true);
        Ok(Box::new(Self {
            inner,
            layout,
            boundary,
            bindings,
            data,
            _children_host: children_host,
            context: None,
            lifecycle: Lifecycle::default(),
            scale: StateCell::new(ctx.scale_factor()),
            reference: None,
        }))
    }
    fn prepare_content(
        &mut self,
        ctx: &mut BuildContext,
        visible: bool,
    ) -> gfx_ui::errors::Result<bool> {
        self.boundary.prepare(ctx)?;
        self.scale.set_if_changed(ctx.scale_factor());
        if let Some(reference) = &self.reference {
            reference.refresh(ctx.tree)?;
        }
        self.layout.prepare(ctx)?;
        if let Some(c) = &self.context {
            let m = c.model()?;
            m.prepare(ctx)?;
            m.0.popup.set(Some(self.inner.popup.id()));
            self.lifecycle.sync(ctx, self.inner.popup.id(), &m)?;
        }
        self.inner.before_compute_layout(ctx, visible)
    }
    fn measured(&mut self, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
        let reference_changed = if let Some(reference) = &self.reference {
            reference.refresh(ctx.tree)?
        } else {
            false
        };
        let changed = self.layout.measure(ctx, self.inner.popup.as_ref())? || reference_changed;
        if let Some(c) = &self.context {
            c.model()?.flush_focus(ctx)?;
        }
        Ok(changed)
    }
    fn projected(&mut self, _: &mut SceneCtx) -> gfx_ui::errors::Result<()> {
        self.layout.project(self.inner.popup.as_ref());
        Ok(())
    }
    fn hit(
        &self,
        out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
        p: (f32, f32),
        clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
    ) -> gfx_ui::errors::Result<bool> {
        self.inner.hit_test(out, p, clip)
    }
    pub fn popup_mut(&mut self) -> &mut Rect {
        self.inner.popup.as_mut()
    }
    pub fn body_mut(&mut self) -> &mut Box<W> {
        &mut self.inner.body
    }
    pub fn popup_id(&self) -> gfx_ui::ids::ElementId {
        self.inner.popup.id()
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &ComboboxContext<T>,
        props: ComboboxContentProps,
    ) -> gfx_ui::errors::Result<()> {
        self.layout.prepare(ctx)?;
        let m = context.model()?;
        m.validate(ctx)?;
        if let Some(reference) = &props.anchor {
            reference.snapshot(ctx.tree)?;
        }
        self.lifecycle.reset(ctx, self.inner.popup.id());
        self.bindings.clear();
        ctx.remove_events(self.inner.popup.id())?;
        // The source's data-chips rule depends on an explicit anchor prop, not chip state.
        let chips = props.anchor.is_some();
        let anchor = props
            .anchor
            .as_ref()
            .map_or_else(|| m.0.anchor.clone(), ComboboxAnchor::source);
        self.reference = props.anchor;
        let b = &self.bindings;
        self.layout.configure(
            ctx,
            self.inner.root.as_mut(),
            self.inner.popup.as_mut(),
            AnchoredContentProps {
                anchor: &anchor,
                position: props.position,
                position_source: None,
                offsets: None,
                progress: None,
                viewport: props.viewport.as_ref(),
                layout_direction: None,
            },
            (0., 0.),
            None,
        )?;
        let t = theme.tokens.clone();
        self.inner
            .popup
            .color(b.value([t.dependency()], move || Brush::Solid(t.get_val().popover)))
            .max_height(px(288.));
        let semantics = self.inner.popup.semantics_handle();
        b.watch(&m.0.input_inside_popup, move |inside| {
            semantics.set_role(if inside {
                SemanticRole::Dialog
            } else {
                SemanticRole::Generic
            })
        });
        let a = anchor.clone();
        let scale = self.scale.clone();
        self.inner
            .popup
            .width(&b.cell([a.dependency(), scale.dependency()], move || {
                gfx_ui::lib::taffy::Dimension::length(a.get_val().map_or(144., |a| {
                    a.device_size(scale.get_val()).0 as f32 + if chips { 0. } else { 28. }
                }))
            }));
        let t = theme.tokens.clone();
        let s = theme.style.clone();
        self.inner
            .popup
            .border_radius(&b.cell([t.dependency(), s.dependency()], move || {
                BorderRadius::all(
                    t.get_val().radius * if s.get_val() == Style::Nova { 1. } else { 0.8 },
                )
            }));
        let t = theme.tokens.clone();
        self.inner
            .popup
            .ring(
                1.,
                b.value([t.dependency()], move || {
                    Brush::Solid(alpha(t.get_val().foreground, 0.1))
                }),
            )
            .shadows(vec![
                RectShadowLayer::new(
                    RectShadow::new(0., 4., 3.).outer().spread(-1.),
                    Color::rgba(0, 0, 0, 0.1),
                ),
                RectShadowLayer::new(
                    RectShadow::new(0., 2., 2.).outer().spread(-2.),
                    Color::rgba(0, 0, 0, 0.1),
                ),
            ]);
        let open = m.0.view.open.clone();
        let ready = anchor.clone();
        // Source useAnchorPositioning keeps unpositioned content transparent.
        self.inner
            .popup
            .opacity(&b.cell([ready.dependency()], move || {
                if ready.get_val().is_some() { 1. } else { 0. }
            }));
        self.inner.popup.visible(&open);
        let semantics = self.inner.popup.semantics_handle();
        let interaction = self.inner.popup.interaction_handle();
        b.watch(&open, move |open| {
            semantics.set_excluded(!open);
            interaction.set_enabled(open);
        });
        let o = open.clone();
        let empty = m.0.view.empty.clone();
        self.data.bind(
            ctx,
            b.value([o.dependency(), empty.dependency()], move || {
                let mut a = Attributes::default().with("slot", "combobox-content");
                if o.get_val() {
                    a = a.with("open", "");
                } else {
                    a = a.with("closed", "");
                }
                if empty.get_val() {
                    a = a.with("empty", "");
                }
                a
            })
            .as_state(),
        )?;
        self.inner
            .body
            .width(pct(100.))
            .flex_direction(flex_column());
        let c = context.clone();
        self.inner.popup.on_dismiss_requested(ctx, move |e| {
            let reason = match e.event.source {
                gfx_ui::interaction::component_event::DismissSource::Escape => {
                    super::ComboboxChangeReason::EscapeKey
                }
                gfx_ui::interaction::component_event::DismissSource::FocusOut { .. } => {
                    super::ComboboxChangeReason::FocusOut
                }
                _ => super::ComboboxChangeReason::OutsidePress,
            };
            c.model()?.request_open(false, reason, None)?;
            Ok(())
        });
        self.context = Some(context.clone());
        Ok(())
    }
}
crate::native_alias::native_alias!([<T:Clone+PartialEq+'static,W:Widget+StyleExt+WidgetTraceNode+'static>]ComboboxContent<T,W> => Surface<W>,build:Self::construct,before:Self::prepare_content,hit:Self::hit,after:Self::measured,projected:Self::projected);
