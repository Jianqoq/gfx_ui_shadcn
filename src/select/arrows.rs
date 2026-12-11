//! Source scrolling arrows are pointer-only overlays with a 40ms, item-based hover cadence.
use super::{
    SelectScrollContext, Side,
    transition::{ExitCompletion, Transition},
    trigger::popup_side_data,
};
use crate::{
    bindings::Bindings,
    data::{Attributes, Presence, Provider},
    owner::Owner,
    theme::Theme,
};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget, WidgetEventBindings},
    elements::{Rect, Svg},
    interaction::PointerDevice,
    layout::StyleExt,
    macros::{WidgetTrace, component},
    prelude::*,
    var::StateCell,
};
use std::{any::TypeId, cell::RefCell, rc::Rc};
mod events;
mod hover;
mod surface;
pub use events::{SelectScrollButtonEvent, SelectScrollButtonEvents, SelectScrollButtonHandler};
use hover::Hover;
pub use surface::{
    SelectScrollButtonRootProps, SelectScrollButtonState, SelectScrollButtonSurface,
};

#[component(hierarchy:root {icon})]
pub(super) struct Surface<R: SelectScrollButtonSurface> {
    #[child]
    pub root: R,
    #[child]
    pub icon: Svg,
}
#[derive(WidgetTrace)]
pub struct SelectScrollButtonWithRoot<R: SelectScrollButtonSurface, const UP: bool> {
    #[widget_trace]
    inner: Box<Surface<R>>,
    owner: Owner,
    bindings: Bindings,
    events: WidgetEventBindings,
    authored_events: Rc<RefCell<SelectScrollButtonEvents>>,
    source: Provider,
    attributes: Bindings,
    _appearance: Bindings,
    _presence: Presence,
    keep_mounted: StateCell<bool>,
    side: StateCell<Option<Side>>,
    state: StateCell<SelectScrollButtonState>,
    transition: Transition,
    configured: bool,
    hover: Rc<Hover>,
}
pub type SelectScrollButton<const UP: bool> = SelectScrollButtonWithRoot<Rect, UP>;
pub type SelectScrollUpButton = SelectScrollButton<true>;
pub type SelectScrollDownButton = SelectScrollButton<false>;
impl<R: SelectScrollButtonSurface, const UP: bool> SelectScrollButtonWithRoot<R, UP> {
    fn construct(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        let mut inner = Surface::<R>::build(ctx)?;
        let id = inner.root.id();
        let rect = inner.root.select_scroll_button_surface_mut();
        ctx.validate_widget_owner(rect)?;
        if rect.id() != id {
            return Err(anyhow::anyhow!(
                "Select scroll arrow surface must be on its authored root"
            )
            .into());
        }
        rect.semantics_handle().set_excluded(true);
        let owner = Owner::new(ctx, inner.root.as_ref(), "Select scroll arrow")?;
        let source = Provider::new(ctx, inner.root.as_ref())?;
        let transition = Transition::new(ctx, inner.id(), ExitCompletion::NextFrame)?;
        let hover = Hover::new::<UP>(ctx, inner.id())?;
        let appearance = Bindings::default();
        appearance.attach(ctx, inner.id())?;
        let keep_mounted = StateCell::new(false);
        let status = transition.status();
        let presence_status = status.clone();
        let keep = keep_mounted.clone();
        let mounted = appearance.cell([status.dependency(), keep.dependency()], move || {
            keep.get_val() || presence_status.get_val().mounted()
        });
        let side = StateCell::new(None);
        let s = side.clone();
        let state = appearance
            .cell([status.dependency(), side.dependency()], move || {
                SelectScrollButtonState {
                    up: UP,
                    visible: status.get_val().active(),
                    side: s.get_val(),
                }
            })
            .as_state()
            .clone();
        let presence = Presence::new(ctx, inner.root.as_ref(), mounted.as_state())?;
        inner
            .root
            .select_scroll_button_surface_mut()
            .visible(mounted.as_state());
        // The stock shadcn wrapper supplies the chevron. A typed root supplies its own content.
        inner
            .icon
            .visible(TypeId::of::<R>() == TypeId::of::<Rect>());
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        let attributes = Bindings::default();
        attributes.attach(ctx, inner.id())?;
        let mut arrow = Box::new(Self {
            inner,
            owner,
            bindings,
            events: WidgetEventBindings::default(),
            authored_events: Rc::new(RefCell::new(SelectScrollButtonEvents::default())),
            source,
            attributes,
            _appearance: appearance,
            _presence: presence,
            keep_mounted,
            side,
            state,
            transition,
            configured: false,
            hover,
        });
        arrow.render_root(ctx, SelectScrollButtonRootProps::default(), |_, _| {})?;
        Ok(arrow)
    }

    /// Apply authored metadata and style the existing root. In a Content factory the stock
    /// recipe has already been applied. The state remains live across layout and pointer changes.
    pub fn render_root(
        &mut self,
        ctx: &BuildContext,
        props: SelectScrollButtonRootProps<'_>,
        render: impl FnOnce(&mut R, &StateCell<SelectScrollButtonState>),
    ) -> gfx_ui::errors::Result<()> {
        self.owner.validate(ctx)?;
        self.source.set_source_element(Some(props.source_element));
        self.keep_mounted.set_if_changed(props.keep_mounted);
        self.attributes.clear();
        let side = self.side.clone();
        let status = self.transition.status();
        let authored = props.attributes.cloned();
        let mut dependencies = vec![side.dependency(), status.dependency()];
        dependencies.extend(authored.iter().map(|attributes| attributes.dependency()));
        let attributes = self.attributes.value(dependencies, move || {
            let (slot, direction) = if UP {
                ("select-scroll-up-button", "up")
            } else {
                ("select-scroll-down-button", "down")
            };
            let status = status.get_val();
            let mut attributes = Attributes::default()
                .with("slot", slot)
                .with("direction", direction)
                .with("side", side.get_val().map_or("none", popup_side_data));
            if status.active() {
                attributes = attributes.with("visible", "");
            }
            attributes = status.apply_phase(attributes);
            if let Some(authored) = &authored {
                attributes.overlay(&authored.get_ref());
            }
            attributes
        });
        self.source.bind(ctx, attributes.as_state())?;
        render(&mut self.inner.root, &self.state);
        Ok(())
    }

    /// Access the retained caller root to initialize children or register its own handlers.
    pub fn arrow_root_mut(&mut self) -> &mut R {
        self.inner.root.as_mut()
    }

    /// Replace the callbacks that compose with the arrow's hover behavior.
    pub fn set_events(
        &mut self,
        ctx: &BuildContext,
        events: SelectScrollButtonEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.validate(ctx)?;
        self.authored_events.replace(events);
        Ok(())
    }
    fn prepare_arrow(&mut self, ctx: &mut BuildContext, v: bool) -> gfx_ui::errors::Result<bool> {
        let visible = self.inner.before_compute_layout(ctx, v)?;
        self.transition.presented();
        Ok(visible)
    }
    fn measured(
        &mut self,
        _: &mut gfx_ui::scene::scene_ctx::SceneCtx<'_>,
    ) -> gfx_ui::errors::Result<()> {
        self.transition.presented();
        self.hover
            .height
            .set(f64::from(self.inner.root.get_base().get_size().1));
        Ok(())
    }
    fn hit(
        &self,
        r: &mut gfx_ui::hit_test::result::BoxHitTestResult,
        p: (f32, f32),
        c: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
    ) -> gfx_ui::errors::Result<bool> {
        self.inner.hit_test(r, p, c)
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &SelectScrollContext,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.validate(ctx)?;
        let scroll = context.state(ctx)?;
        self.bindings.clear();
        self.hover.bind(&scroll);
        let side = self.side.clone();
        self.bindings
            .watch(&scroll.0.source_position, move |(value, _)| {
                side.set_if_changed(value);
            });
        let visible = if UP { &scroll.0.up } else { &scroll.0.down };
        if !std::mem::replace(&mut self.configured, true) {
            self.transition.initialize(visible.get_val());
        }
        self.inner
            .root
            .position(absolute())
            .width(pct(100.))
            .height(px(24.))
            .flex_direction(flex_row())
            .align_items(align_center())
            .justify_content(justify_center());
        if UP {
            self.inner.root.inset_top(px(0.));
        } else {
            self.inner.root.inset_bottom(px(0.));
        }
        let tokens = theme.tokens.clone();
        self.inner.root.select_scroll_button_surface_mut().color(
            self.bindings.value([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().popover)
            }),
        );
        self.inner.icon.data(if UP {
            super::skin::UP
        } else {
            super::skin::DOWN
        })?;
        self.inner.icon.width(px(16.)).height(px(16.));
        let t = theme.tokens.clone();
        self.inner.icon.current_color(
            &self
                .bindings
                .cell([t.dependency()], move || t.get_val().popover_foreground),
        );
        let hover = self.hover.clone();
        let authored = self.authored_events.clone();
        // Reconfiguration replaces just the component's hover handlers.
        let root = self.inner.root.select_scroll_button_surface_mut();
        let mut events = ctx.replace_widget_event_bindings(root, &mut self.events)?;
        root.on_mouse_move(&mut events, move |e| {
            let moved = e.event.movement_x != 0. || e.event.movement_y != 0.;
            let mouse = e.pointer().device() != PointerDevice::Touch;
            let handler = authored.borrow().on_mouse_move.clone();
            if events::should_run(handler, e)? && mouse && moved {
                // Hovered is delivered before the first move. Use immutable real movement
                // rather than a position cache that would discard that entry event.
                hover.arm();
            }
            Ok(())
        });
        let hover = self.hover.clone();
        let authored = self.authored_events.clone();
        root.on_hovered_out(&mut events, move |e| {
            let handler = authored.borrow().on_mouse_leave.clone();
            if events::should_run(handler, e)? {
                hover.stop();
            }
            Ok(())
        });
        let transition = self.transition.clone();
        self.bindings.watch(visible, move |show| {
            transition.observe(show, true);
        });
        let hover = self.hover.clone();
        self.bindings.watch(&scroll.0.open, move |open| {
            if !open {
                hover.stop();
            }
        });
        let hover = self.hover.clone();
        self.bindings.on_retire(move || hover.retire());
        Ok(())
    }
}
crate::native_alias::native_alias!([<R:SelectScrollButtonSurface,const UP:bool>] SelectScrollButtonWithRoot<R,UP> => Surface<R>,build:Self::construct,before:Self::prepare_arrow,hit:Self::hit,projected:Self::measured);

#[cfg(test)]
mod tests;
