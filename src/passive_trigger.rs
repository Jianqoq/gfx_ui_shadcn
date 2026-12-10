//! Shared native render-root input ownership for Tooltip and HoverCard triggers.
use crate::{
    anchored::AnchorRect,
    bindings::Bindings,
    button::ButtonEvents,
    checkable::ChangeDecision,
    dialog::{DialogAction, DialogActionEvents, HoverLink, PassiveLink},
    owner::Owner,
};
use gfx_ui::{
    build::{BuildContext, HandlerScope, Widget},
    input::MouseButton,
    var::StateCell,
};
use std::{cell::RefCell, rc::Rc};
type Link<P> = Rc<RefCell<Option<(PassiveLink<P>, HoverLink<P>)>>>;
pub(crate) struct TriggerState<P: Clone + 'static> {
    pub owner: Owner,
    pub bindings: Bindings,
    pub geometry: StateCell<Option<AnchorRect>>,
    pub link: Link<P>,
    visible: bool,
    enter: HandlerScope,
    leave: HandlerScope,
    focus: HandlerScope,
    blur: HandlerScope,
    press: HandlerScope,
}
impl<P: Clone + 'static> TriggerState<P> {
    pub fn new(ctx: &mut BuildContext, inner: &impl Widget) -> gfx_ui::errors::Result<Self> {
        let owner = Owner::new(ctx, inner, "Anchored trigger")?;
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        Ok(Self {
            owner,
            bindings,
            geometry: StateCell::new(None),
            link: Rc::new(RefCell::new(None)),
            visible: true,
            enter: HandlerScope::default(),
            leave: HandlerScope::default(),
            focus: HandlerScope::default(),
            blur: HandlerScope::default(),
            press: HandlerScope::default(),
        })
    }
    pub fn before<W: DialogAction>(
        &mut self,
        ctx: &mut BuildContext,
        inner: &mut Box<W>,
        parent: bool,
    ) -> gfx_ui::errors::Result<bool> {
        self.owner.validate(ctx)?;
        let visible = inner.before_compute_layout(ctx, parent)?;
        self.ensure_handlers(ctx, inner)?;
        self.visible = visible;
        if !visible {
            self.geometry.set_if_changed(None);
        }
        Ok(visible)
    }
    pub fn after(&self, inner: &impl Widget, inline_bounds: Option<AnchorRect>) {
        if self.visible {
            let bounds = inline_bounds.unwrap_or_else(|| {
                let b = inner.get_base().world_bounds();
                AnchorRect {
                    x: b.x0,
                    y: b.y0,
                    width: b.width(),
                    height: b.height(),
                }
            });
            self.geometry.set_if_changed(Some(bounds));
        }
    }
    pub fn events(&self, events: DialogActionEvents) -> ButtonEvents {
        let slot = self.link.clone();
        ButtonEvents::new(move |e| {
            if let Some(callback) = &events.on_activate
                && callback(e)? == ChangeDecision::Cancel
            {
                return Ok(());
            }
            let link = slot.borrow().clone();
            if let Some((focus, _)) = link {
                focus.press(Some(e.event.source))?;
            }
            Ok(())
        })
    }
    pub fn ensure_handlers<W: DialogAction>(
        &mut self,
        ctx: &mut BuildContext,
        inner: &mut Box<W>,
    ) -> gfx_ui::errors::Result<()> {
        if !self.enter.is_alive() {
            let slot = self.link.clone();
            inner.on_hovered(ctx, move |e| {
                let link = slot.borrow().clone();
                if let Some((_, hover)) = link {
                    hover.enter(e.pointer())?;
                }
                Ok(())
            });
            self.enter = ctx.hovered_scope(inner.id());
        }
        if !self.leave.is_alive() {
            let slot = self.link.clone();
            inner.on_hovered_out(ctx, move |e| {
                let link = slot.borrow().clone();
                if let Some((focus, hover)) = link {
                    focus.leave();
                    hover.leave(e.pointer())?;
                }
                Ok(())
            });
            self.leave = ctx.hovered_out_scope(inner.id());
        }
        if !self.focus.is_alive() {
            let slot = self.link.clone();
            // Observe an authored root; Widget::on_focused would add keyboard focusability.
            self.focus = ctx.observe_focused(inner.id(), move |e| {
                if e.event.related_target == e.focused_element() {
                    return Ok(());
                }
                let link = slot.borrow().clone();
                if let Some((focus, _)) = link {
                    let from = focus
                        .is_enabled_trigger_target(e.event.related_target, |target, root| {
                            e.is_layout_descendant(target, root)
                        });
                    focus.focus(e.event.focus_visible, from)?;
                }
                Ok(())
            })?;
        }
        if !self.blur.is_alive() {
            let slot = self.link.clone();
            self.blur = ctx.observe_blurred(inner.id(), move |_| {
                let link = slot.borrow().clone();
                if let Some((focus, _)) = link {
                    focus.blur()?;
                }
                Ok(())
            })?;
        }
        if !self.press.is_alive() {
            let slot = self.link.clone();
            inner.on_mouse_down(ctx, MouseButton::Left, move |_| {
                let link = slot.borrow().clone();
                if let Some((focus, _)) = link {
                    focus.press(None)?;
                }
                Ok(())
            });
            self.press = ctx.mouse_down_scope(inner.id());
        }
        Ok(())
    }
}
