//! One retained portal surface: query edits change native rows, never recreate the popup owner.
mod animation;
mod lifecycle;
use super::{ComboboxAnchor, ComboboxContext, ComboboxPopupFocus};
pub use crate::anchored::{
    Align, AnchorRect, OffsetContext, OffsetSize, Placement, Position, PositionOffsets, Side,
};
use crate::{
    anchored::Collision,
    anchored_view::{AnchoredContentProps, AnchoredLayout},
    bindings::Bindings,
    data::{Attributes, Provider},
    direction::Direction,
    scoped,
    style::Style,
    theme::{Theme, alpha},
};
use animation::PopupMotion;
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget, WidgetTraceNode},
    elements::{DynChildren, Rect},
    layout::StyleExt,
    lib::taffy::{Dimension, LengthPercentageAuto},
    macros::{WidgetTrace, component},
    prelude::*,
    props::{BorderRadius, RectShadow, RectShadowLayer},
    scene::scene_ctx::SceneCtx,
    semantics::SemanticRole,
    var::{State, StateCell},
};
use lifecycle::Lifecycle;
use std::rc::Rc;
#[derive(Clone)]
pub struct ComboboxContentProps {
    pub position: Position,
    pub offsets: Option<State<PositionOffsets>>,
    pub layout_direction: Option<StateCell<Direction>>,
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
            offsets: None,
            layout_direction: None,
            anchor: None,
            viewport: None,
        }
    }
}
/// The list's inherited sizing state. Inline lists do not depend on a Positioner.
#[derive(Clone, Copy, Default, PartialEq)]
pub(super) enum ListSpace {
    #[default]
    Inline,
    Pending,
    Available(f32),
}

impl ListSpace {
    pub fn viewport_limit(self) -> Option<f32> {
        if let Self::Available(height) = self {
            Some((height - 36.0).clamp(0.0, 252.0))
        } else {
            None
        }
    }
}

// Placement outputs are bounded by the finite native viewport. The provider never publishes NaN.
impl Eq for ListSpace {}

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
    available: StateCell<Option<(f32, f32)>>,
    applied_space: StateCell<Option<(f32, f32)>>,
    list_space: scoped::Provider<ListSpace>,
    boundary: crate::portal_boundary::Boundary,
    bindings: Bindings,
    data: Provider,
    _children_host: Provider,
    context: Option<ComboboxContext<T>>,
    lifecycle: Lifecycle,
    motion: Rc<PopupMotion>,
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
        let mut layout = AnchoredLayout::new(ctx, inner.root.as_mut())?;
        layout.set_collision(Collision::Dropdown);
        let available = layout.track_available_space();
        let list_space = scoped::Provider::new(ctx, inner.popup.as_ref())?;
        list_space.value().set(ListSpace::Pending);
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
            .clip_children(true);
        let motion = PopupMotion::new(ctx, inner.popup.id());
        Ok(Box::new(Self {
            inner,
            layout,
            available,
            applied_space: StateCell::new(None),
            list_space,
            boundary,
            bindings,
            data,
            _children_host: children_host,
            context: None,
            lifecycle: Lifecycle::default(),
            motion,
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
            let frame = self.motion.frame().get_val();
            if m.0.popup_present.replace(frame.visible()) != frame.visible() {
                m.invalidate();
            }
            if !frame.visible() {
                self.applied_space.set_if_changed(None);
            }
            self.lifecycle.sync(
                ctx,
                self.inner.popup.id(),
                &m,
                frame.phase,
                self.layout.accepted.get_val().is_some(),
            )?;
        }
        self.inner.before_compute_layout(ctx, visible)
    }
    fn measured(&mut self, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
        let reference_changed = if let Some(reference) = &self.reference {
            reference.refresh(ctx.tree)?
        } else {
            false
        };
        let mut changed = self.layout.measure(ctx, self.inner.popup.as_ref())? || reference_changed;
        if let Some(c) = &self.context {
            let model = c.model()?;
            let applied = self.applied_space.get_val();
            // The popup and its collection can commit in separate mutation waves. Apply
            // the initial cap only after the authored rows can contribute intrinsic size.
            let awaiting_children =
                applied.is_none() && ctx.build_context().has_pending_widget_mutations();
            if model.0.view.open.get_val() && !awaiting_children {
                let available = self.available.get_val();
                if applied != available {
                    self.layout.continue_after_sizing();
                    self.applied_space.set(available);
                    changed = true;
                } else if available.is_some() && !changed {
                    self.layout.remember_side_after_layout();
                }
            }
            model.flush_focus(ctx)?;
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
    /// Customize the focus target for popup entry and release.
    ///
    /// A caller-managed popup applies its final policy on explicit unmount.
    pub fn set_popup_focus(
        &mut self,
        initial_focus: ComboboxPopupFocus,
        final_focus: ComboboxPopupFocus,
    ) {
        self.lifecycle.set_focus(initial_focus, final_focus);
    }

    pub fn placement(&self) -> StateCell<Option<Placement>> {
        self.layout.accepted.clone()
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &ComboboxContext<T>,
        props: ComboboxContentProps,
    ) -> gfx_ui::errors::Result<()> {
        props.position.validate()?;
        self.layout.prepare(ctx)?;
        let m = context.model()?;
        m.validate(ctx)?;
        if let Some(reference) = &props.anchor {
            reference.snapshot(ctx.tree)?;
        }
        if self
            .context
            .as_ref()
            .is_none_or(|previous| !previous.same_owner(context))
        {
            self.lifecycle.reset(ctx, self.inner.popup.id());
            self.motion.reset();
        }
        self.bindings.clear();
        let popup_id = self.inner.popup.id();
        let owner = context.clone();
        self.bindings.on_retire(move || {
            if let Ok(model) = owner.model()
                && model.0.popup.get() == Some(popup_id)
            {
                model.0.popup.set(None);
                model.0.popup_present.set(false);
                model.invalidate();
            }
        });
        ctx.remove_events(self.inner.popup.id())?;
        // The source's data-chips rule depends on an explicit anchor prop, not chip state.
        let chips = props.anchor.is_some();
        let anchor = props
            .anchor
            .as_ref()
            .map_or_else(|| m.0.anchor.clone(), ComboboxAnchor::source);
        self.reference = props.anchor;
        let open = m.0.view.open.clone();
        let b = &self.bindings;
        self.motion.bind(b, &open, &theme.motion, &m.0.view.exit);
        let frame = self.motion.frame();
        let visibility = frame.clone();
        let present = b.cell([visibility.dependency()], move || {
            visibility.get_val().visible()
        });
        self.layout.enable_lazy_flip(present.as_state());
        self.layout.configure(
            ctx,
            self.inner.root.as_mut(),
            self.inner.popup.as_mut(),
            AnchoredContentProps {
                anchor: &anchor,
                position: props.position,
                position_source: None,
                offsets: props.offsets.as_ref(),
                progress: None,
                viewport: props.viewport.as_ref(),
                layout_direction: props.layout_direction.as_ref(),
            },
            (0., 0.),
            None,
        )?;
        let t = theme.tokens.clone();
        let space = self.applied_space.clone();
        let width = space.clone();
        let height = space.clone();
        self.inner
            .popup
            .color(b.value([t.dependency()], move || Brush::Solid(t.get_val().popover)))
            .max_width(&b.cell([width.dependency()], move || {
                width
                    .get_val()
                    .map_or_else(LengthPercentageAuto::auto, |(w, _)| {
                        LengthPercentageAuto::length(w)
                    })
            }))
            .max_height(&b.cell([height.dependency()], move || {
                height
                    .get_val()
                    .map_or_else(LengthPercentageAuto::auto, |(_, h)| {
                        LengthPercentageAuto::length(h)
                    })
            }));
        let list_space = self.list_space.value();
        b.watch(&space, move |space| {
            list_space.set_if_changed(space.map_or(ListSpace::Pending, |(_, height)| {
                ListSpace::Available(height)
            }));
        });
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
        let anchor_width = b.cell([a.dependency(), scale.dependency()], move || {
            a.get_val()
                .map_or(144., |a| a.device_size(scale.get_val()).0 as f32)
        });
        let min_source = anchor_width.as_state().clone();
        self.inner
            .popup
            .width(&b.cell([anchor_width.dependency()], move || {
                Dimension::length(anchor_width.get_val())
            }))
            .min_width(&b.cell([min_source.dependency()], move || {
                LengthPercentageAuto::length(min_source.get_val() + if chips { 0. } else { 28. })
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
        let accepted = self.layout.accepted.clone();
        let base = self.layout.matrix();
        let direction = self.layout.direction();
        let requested = props.position.side;
        let moving = frame.clone();
        let placement = accepted.clone();
        // Only paint and hit geometry follow the animated matrix. Positioning continues
        // to measure the authored, unscaled bounds at least until the exit completes.
        self.inner.popup.translate(&b.cell(
            [
                base.dependency(),
                placement.dependency(),
                moving.dependency(),
                direction.dependency(),
            ],
            move || {
                let base = base.get_val();
                placement.get_val().map_or(base, |placement| {
                    base * moving
                        .get_val()
                        .transform(placement, requested, direction.get_val())
                })
            },
        ));
        self.inner.popup.opacity(
            &b.cell([accepted.dependency(), frame.dependency()], move || {
                if accepted
                    .get_val()
                    .is_some_and(|placement| !placement.anchor_hidden)
                {
                    frame.get_val().opacity
                } else {
                    0.
                }
            }),
        );
        self.inner.popup.visible(present.as_state());
        let semantics = self.inner.popup.semantics_handle();
        let interaction = self.inner.popup.interaction_handle();
        b.watch(&open, move |open| {
            use gfx_ui::interaction::PointerEvents;
            semantics.set_excluded(!open);
            // The exit is pointer-transparent. Disabling the whole subtree
            // would also invalidate the still-present editor's keyboard focus.
            interaction.set_pointer_events(if open {
                PointerEvents::Inherit
            } else {
                PointerEvents::None
            });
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
            let model = c.model()?;
            let reason = match e.event.source {
                gfx_ui::interaction::component_event::DismissSource::Escape => {
                    super::ComboboxChangeReason::EscapeKey
                }
                gfx_ui::interaction::component_event::DismissSource::FocusOut { .. } => {
                    // A validation focus transfer to the outer Trigger is internal
                    // to the same Combobox, even though the editor is portaled.
                    if model
                        .0
                        .trigger
                        .get()
                        .is_some_and(|target| e.focused_element() == Some(target))
                    {
                        return Ok(());
                    }
                    super::ComboboxChangeReason::FocusOut
                }
                _ => super::ComboboxChangeReason::OutsidePress,
            };
            model.request_open(false, reason, None)?;
            Ok(())
        });
        self.context = Some(context.clone());
        Ok(())
    }
}
crate::native_alias::native_alias!([<T:Clone+PartialEq+'static,W:Widget+StyleExt+WidgetTraceNode+'static>]ComboboxContent<T,W> => Surface<W>,build:Self::construct,before:Self::prepare_content,hit:Self::hit,after:Self::measured,projected:Self::projected);

#[cfg(test)]
mod tests;
