//! One native render-action root with independent tooltip and action availability.
use super::{AnchorRect, TooltipContext};
pub use crate::dialog::{
    DialogAction as TooltipAction, DialogActionEvents as TooltipActionEvents,
    DialogButton as TooltipButton, DialogButtonProps as TooltipButtonProps,
};
use crate::{
    bindings::Bindings,
    button::ButtonEvents,
    checkable::ChangeDecision,
    dialog::{DialogAction, DialogActionState, DialogButton, HoverLink, TooltipLink},
    native_alias::native_alias,
    owner::Owner,
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, HandlerScope, Widget},
    input::MouseButton,
    macros::WidgetTrace,
    scene::scene_ctx::SceneCtx,
    var::StateCell,
};
use std::{
    cell::RefCell,
    rc::Rc,
    time::{Duration, Instant},
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TooltipTriggerOptions {
    pub delay: Option<Duration>,
    pub close_delay: Option<Duration>,
    pub close_on_click: bool,
}
impl Default for TooltipTriggerOptions {
    fn default() -> Self {
        Self {
            delay: None,
            close_delay: None,
            close_on_click: true,
        }
    }
}
impl TooltipTriggerOptions {
    pub fn validate(self) -> anyhow::Result<()> {
        let now = Instant::now();
        anyhow::ensure!(
            [self.delay, self.close_delay]
                .into_iter()
                .flatten()
                .all(|d| now.checked_add(d).is_some()),
            "Tooltip trigger delay is outside the native clock range"
        );
        Ok(())
    }
}
pub struct TooltipTriggerProps<'a, A, P = ()> {
    pub action: A,
    pub payload: Option<P>,
    pub disabled: Option<&'a StateCell<bool>>,
    pub options: TooltipTriggerOptions,
    pub options_source: Option<&'a StateCell<TooltipTriggerOptions>>,
}
impl<A, P> TooltipTriggerProps<'_, A, P> {
    pub fn new(action: A) -> Self {
        Self {
            action,
            payload: None,
            disabled: None,
            options: TooltipTriggerOptions::default(),
            options_source: None,
        }
    }
}
type Link<P> = Rc<RefCell<Option<(TooltipLink<P>, HoverLink<P>)>>>;
#[derive(WidgetTrace)]
pub struct TooltipTrigger<W: DialogAction = DialogButton, P: Clone + 'static = ()> {
    #[widget_trace]
    pub inner: Box<W>,
    owner: Owner,
    bindings: Bindings,
    geometry: StateCell<Option<AnchorRect>>,
    visible: bool,
    link: Link<P>,
    enter: HandlerScope,
    leave: HandlerScope,
    focus: HandlerScope,
    blur: HandlerScope,
    press: HandlerScope,
}
fn build<W: DialogAction, P: Clone + 'static>(
    ctx: &mut BuildContext,
) -> gfx_ui::errors::Result<Box<TooltipTrigger<W, P>>> {
    let inner = W::build(ctx)?;
    let owner = Owner::new(ctx, inner.as_ref(), "Tooltip trigger")?;
    let bindings = Bindings::default();
    bindings.attach(ctx, inner.id())?;
    Ok(Box::new(TooltipTrigger {
        inner,
        owner,
        bindings,
        geometry: StateCell::new(None),
        visible: true,
        link: Rc::new(RefCell::new(None)),
        enter: HandlerScope::default(),
        leave: HandlerScope::default(),
        focus: HandlerScope::default(),
        blur: HandlerScope::default(),
        press: HandlerScope::default(),
    }))
}
fn before<W: DialogAction, P: Clone + 'static>(
    value: &mut TooltipTrigger<W, P>,
    ctx: &mut BuildContext,
    parent_visible: bool,
) -> gfx_ui::errors::Result<bool> {
    value.owner.validate(ctx)?;
    let visible = value.inner.before_compute_layout(ctx, parent_visible)?;
    value.ensure_handlers(ctx);
    value.visible = visible;
    if !visible {
        value.geometry.set_if_changed(None);
    }
    Ok(visible)
}
fn after<W: DialogAction, P: Clone + 'static>(
    value: &mut TooltipTrigger<W, P>,
    _: &mut SceneCtx,
) -> gfx_ui::errors::Result<bool> {
    if value.visible {
        let b = value.inner.get_base().world_bounds();
        value.geometry.set_if_changed(Some(AnchorRect {
            x: b.x0,
            y: b.y0,
            width: b.width(),
            height: b.height(),
        }));
    }
    Ok(false)
}
fn hit<W: DialogAction, P: Clone + 'static>(
    value: &TooltipTrigger<W, P>,
    out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    point: (f32, f32),
    clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    value.inner.hit_test(out, point, clip)
}
native_alias!([<W:DialogAction,P:Clone+'static>] TooltipTrigger<W,P> => W,build:build,before:before,hit:hit,after:after);
impl<W: DialogAction, P: Clone + 'static> TooltipTrigger<W, P> {
    fn ensure_handlers(&mut self, ctx: &mut BuildContext) {
        if !self.enter.is_alive() {
            let slot = self.link.clone();
            self.inner.on_hovered(ctx, move |e| {
                let link = slot.borrow().clone();
                if let Some((_, hover)) = link {
                    hover.enter(e.pointer())?;
                }
                Ok(())
            });
            self.enter = ctx.hovered_scope(self.id());
        }
        if !self.leave.is_alive() {
            let slot = self.link.clone();
            self.inner.on_hovered_out(ctx, move |e| {
                let link = slot.borrow().clone();
                if let Some((focus, hover)) = link {
                    focus.leave();
                    hover.leave(e.pointer())?;
                }
                Ok(())
            });
            self.leave = ctx.hovered_out_scope(self.id());
        }
        if !self.focus.is_alive() {
            let slot = self.link.clone();
            self.inner.on_focused(ctx, move |e| {
                let link = slot.borrow().clone();
                if let Some((focus, _)) = link {
                    focus.focus(e.event.focus_visible)?;
                }
                Ok(())
            });
            self.focus = ctx.focused_scope(self.id());
        }
        if !self.blur.is_alive() {
            let slot = self.link.clone();
            self.inner.on_blurred(ctx, move |_| {
                let link = slot.borrow().clone();
                if let Some((focus, _)) = link {
                    focus.blur()?;
                }
                Ok(())
            });
            self.blur = ctx.blurred_scope(self.id());
        }
        if !self.press.is_alive() {
            let slot = self.link.clone();
            self.inner.on_mouse_down(ctx, MouseButton::Left, move |_| {
                let link = slot.borrow().clone();
                if let Some((focus, _)) = link {
                    focus.press(None)?;
                }
                Ok(())
            });
            self.press = ctx.mouse_down_scope(self.id());
        }
    }
    pub fn configure<'a>(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &TooltipContext<P>,
        props: TooltipTriggerProps<'a, W::Props<'a>, P>,
        events: TooltipActionEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.validate(ctx)?;
        context.base.validate_window(ctx)?;
        let options = props
            .options_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.options));
        options.get_val().validate()?;
        let tooltip_disabled = props.disabled.cloned().unwrap_or(context.disabled()?);
        let action_disabled = W::disabled(&props.action);
        let slot = self.link.clone();
        self.inner.configure_action(
            ctx,
            theme,
            props.action,
            DialogActionState {
                disabled: &action_disabled,
                expanded: None,
                has_popup: false,
            },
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
            }),
        )?;
        self.bindings.clear();
        let b = &self.bindings;
        let accepted = StateCell::new(options.get_val());
        let output = accepted.clone();
        let reporter = ctx.error_reporter();
        b.watch(&options, move |value| match value.validate() {
            Ok(()) => output.set_if_changed(value),
            Err(error) => reporter.report(error),
        });
        let a = action_disabled.clone();
        let d = tooltip_disabled.clone();
        let disabled = b.cell([a.dependency(), d.dependency()], move || {
            a.get_val() || d.get_val()
        });
        let value = accepted.clone();
        let close = b.cell([value.dependency()], move || value.get_val().close_on_click);
        let link = context.base.register_tooltip_trigger(
            ctx,
            self.id(),
            props.payload,
            disabled.as_state().clone(),
            close.as_state().clone(),
            b,
        )?;
        context
            .base
            .register_anchor(ctx, self.id(), &self.geometry, b)?;
        let provider = context.delays()?;
        let p = provider.clone();
        let value = accepted.clone();
        let policy = b.cell([provider.dependency(), value.dependency()], move || {
            let value = value.get_val();
            let group = p.get_val();
            let delay = match group {
                Some(g) if g.delay.is_zero() => Duration::ZERO,
                Some(g) => value.delay.unwrap_or(g.delay),
                None => value.delay.unwrap_or(Duration::from_millis(600)),
            };
            crate::dialog::PopoverHoverOptions {
                enabled: true,
                delay,
                close_delay: value
                    .close_delay
                    .unwrap_or_else(|| group.map_or(Duration::ZERO, |g| g.close_delay)),
            }
        });
        let hover = context
            .base
            .register_hover(ctx, self.id(), policy.as_state(), b)?;
        self.link.replace(Some((link, hover)));
        let slot = self.link.clone();
        b.on_retire(move || {
            slot.borrow_mut().take();
        });
        self.ensure_handlers(ctx);
        Ok(())
    }
}
