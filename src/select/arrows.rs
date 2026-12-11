//! Source scrolling arrows are pointer-only overlays with a 40ms, item-based hover cadence.
use super::{
    SelectScrollContext,
    transition::{ExitCompletion, Transition},
};
use crate::{
    bindings::Bindings,
    data::{Attributes, Presence, Provider},
    owner::Owner,
    theme::Theme,
};
use gfx_ui::{
    Brush,
    build::{BuildContext, FrameCallbackTrigger, Widget},
    elements::{Rect, Svg},
    layout::StyleExt,
    macros::{WidgetTrace, component},
    prelude::*,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};
#[component(hierarchy:root {icon})]
pub(super) struct Surface {
    #[child]
    pub root: Rect,
    #[child]
    pub icon: Svg,
}
#[derive(WidgetTrace)]
pub struct SelectScrollButton<const UP: bool> {
    #[widget_trace]
    inner: Box<Surface>,
    owner: Owner,
    bindings: Bindings,
    _source: Provider,
    _presence: Presence,
    transition: Transition,
    configured: bool,
    measured_height: Rc<Cell<f64>>,
}
pub type SelectScrollUpButton = SelectScrollButton<true>;
pub type SelectScrollDownButton = SelectScrollButton<false>;
impl<const UP: bool> SelectScrollButton<UP> {
    fn construct(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        let mut inner = Surface::build(ctx)?;
        let owner = Owner::new(ctx, inner.root.as_ref(), "Select scroll arrow")?;
        let source = Provider::new(ctx, inner.root.as_ref())?;
        let (slot, direction) = if UP {
            ("select-scroll-up-button", "up")
        } else {
            ("select-scroll-down-button", "down")
        };
        let transition = Transition::new(ctx, inner.id(), ExitCompletion::NextFrame)?;
        let appearance = Bindings::default();
        appearance.attach(ctx, inner.id())?;
        let status = transition.status();
        let presence_status = status.clone();
        let mounted = appearance.cell([status.dependency()], move || {
            presence_status.get_val().mounted()
        });
        let attributes = appearance.value([status.dependency()], move || {
            let status = status.get_val();
            let attributes = Attributes::default()
                .with("slot", slot)
                .with("direction", direction)
                .with("side", "none");
            let attributes = if status.active() {
                attributes.with("visible", "")
            } else {
                attributes
            };
            status.apply_phase(attributes)
        });
        source.bind(ctx, attributes.as_state())?;
        let presence = Presence::new(ctx, inner.root.as_ref(), mounted.as_state())?;
        inner.root.visible(mounted.as_state());
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        Ok(Box::new(Self {
            inner,
            owner,
            bindings,
            _source: source,
            _presence: presence,
            transition,
            configured: false,
            measured_height: Rc::new(Cell::new(0.)),
        }))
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
        self.measured_height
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
        self.inner.root.drop_events(ctx)?;
        self.bindings.clear();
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
        self.inner.root.semantics_handle().set_excluded(true);
        let tokens = theme.tokens.clone();
        self.inner
            .root
            .color(self.bindings.value([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().popover)
            }));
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
        let timer = Rc::new(RefCell::new(None::<FrameCallbackTrigger>));
        let weak = Rc::downgrade(&timer);
        let s = Rc::downgrade(&scroll.0);
        let height = self.measured_height.clone();
        let trigger = ctx.frame_callback(self.id(), move || {
            if let (Some(s), Some(t)) = (s.upgrade(), weak.upgrade())
                && super::scroll::Scroll(s).step(UP, height.get())?
                && let Some(t) = t.borrow().as_ref()
            {
                t.request_after(Duration::from_millis(40));
            }
            Ok(())
        })?;
        *timer.borrow_mut() = Some(trigger.clone());
        let t = trigger.clone();
        let movement_scroll = scroll.clone();
        let armed = Rc::new(Cell::new(false));
        let a = armed.clone();
        let status = self.transition.status();
        self.inner.root.on_mouse_move(ctx, move |e| {
            if status.get_val().active()
                && (e.event.movement_x != 0. || e.event.movement_y != 0.)
                && !a.replace(true)
            {
                // Hovered is delivered before the first move. Use immutable real movement
                // rather than a position cache that would discard that entry event.
                movement_scroll.clear_active();
                t.request_after(Duration::from_millis(40));
            }
            Ok(())
        });
        let t = trigger.clone();
        let a = armed.clone();
        self.inner.root.on_hovered_out(ctx, move |_| {
            t.cancel();
            a.set(false);
            Ok(())
        });
        let t = trigger.clone();
        let transition = self.transition.clone();
        self.bindings.watch(visible, move |show| {
            transition.observe(show, true);
            if !show {
                t.cancel();
                armed.set(false);
            }
        });
        self.bindings.on_retire(move || {
            trigger.cancel();
            timer.borrow_mut().take();
        });
        Ok(())
    }
}
crate::native_alias::native_alias!([<const UP:bool>] SelectScrollButton<UP> => Surface,build:Self::construct,before:Self::prepare_arrow,hit:Self::hit,projected:Self::measured);

#[cfg(test)]
mod tests;
