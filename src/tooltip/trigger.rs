//! One native render-action root with independent tooltip and action availability.
use super::TooltipContext;
pub use crate::dialog::{
    DialogAction as TooltipAction, DialogActionEvents as TooltipActionEvents,
    DialogButton as TooltipButton, DialogButtonProps as TooltipButtonProps,
};
use crate::{
    anchored::{AnchorClipping, AnchorRect},
    dialog::{DialogAction, DialogActionState, DialogButton},
    native_alias::native_alias,
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    lib::peniko::kurbo::Rect,
    macros::WidgetTrace,
    scene::scene_ctx::SceneCtx,
    var::{StateCell, batch},
};
use std::time::{Duration, Instant};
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
#[derive(WidgetTrace)]
pub struct TooltipTrigger<W: DialogAction = DialogButton, P: Clone + 'static = ()> {
    #[widget_trace]
    pub inner: Box<W>,
    native: crate::passive_trigger::TriggerState<P>,
    anchor_clipped: StateCell<AnchorClipping>,
}
fn build<W: DialogAction, P: Clone + 'static>(
    ctx: &mut BuildContext,
) -> gfx_ui::errors::Result<Box<TooltipTrigger<W, P>>> {
    let inner = W::build(ctx)?;
    let native = crate::passive_trigger::TriggerState::new(ctx, inner.as_ref())?;
    Ok(Box::new(TooltipTrigger {
        inner,
        native,
        anchor_clipped: StateCell::default(),
    }))
}
fn before<W: DialogAction, P: Clone + 'static>(
    value: &mut TooltipTrigger<W, P>,
    ctx: &mut BuildContext,
    parent_visible: bool,
) -> gfx_ui::errors::Result<bool> {
    batch(|| {
        let visible = value.native.before(ctx, &mut value.inner, parent_visible)?;
        if !visible {
            value
                .anchor_clipped
                .set_if_changed(AnchorClipping::default());
        }
        Ok(visible)
    })
}
fn after<W: DialogAction, P: Clone + 'static>(
    value: &mut TooltipTrigger<W, P>,
    ctx: &mut SceneCtx,
) -> gfx_ui::errors::Result<bool> {
    batch(|| {
        value.native.after(value.inner.as_ref(), None);
        let active = value
            .native
            .link
            .borrow()
            .as_ref()
            .is_some_and(|(_, hover)| hover.is_active_reference());
        let mut clipping = AnchorClipping::default();
        if active
            && value.native.geometry.get_val().is_some()
            && let Some((width, height)) = ctx.build_context().viewport_size()
        {
            // Observe the clip itself. A projected client point can be outside the
            // real trigger's rect and cannot be tested by clipping that rect first.
            let viewport = Rect::new(0.0, 0.0, width.into(), height.into());
            clipping = AnchorClipping::Boundary(
                ctx.clipped_window_bounds(viewport)
                    .filter(|clip| clip.area() > 0.0)
                    .map(|clip| AnchorRect {
                        x: clip.x0,
                        y: clip.y0,
                        width: clip.width(),
                        height: clip.height(),
                    }),
            );
        }
        value.anchor_clipped.set_if_changed(clipping);
    });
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
    pub fn configure<'a>(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &TooltipContext<P>,
        props: TooltipTriggerProps<'a, W::Props<'a>, P>,
        events: TooltipActionEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.native.owner.validate(ctx)?;
        context.base.validate_window(ctx)?;
        let options = props
            .options_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.options));
        options.get_val().validate()?;
        let tooltip_disabled = props.disabled.cloned().unwrap_or(context.disabled()?);
        let action_disabled = W::disabled(&props.action);
        self.inner.configure_action(
            ctx,
            theme,
            props.action,
            DialogActionState {
                disabled: &action_disabled,
                expanded: None,
                has_popup: false,
            },
            self.native.events(events),
        )?;
        self.native.bindings.clear();
        let b = &self.native.bindings;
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
        let link = context.base.register_passive_trigger(
            ctx,
            self.id(),
            props.payload,
            disabled.as_state().clone(),
            crate::dialog::PassiveTriggerOptions {
                close_on_click: close.as_state().clone(),
                focus_delay: StateCell::new(Duration::ZERO),
            },
            b,
        )?;
        context.base.register_anchor(
            ctx,
            self.id(),
            &self.native.geometry,
            Some(&self.anchor_clipped),
            b,
        )?;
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
        self.native.link.replace(Some((link, hover)));
        let slot = self.native.link.clone();
        b.on_retire(move || {
            slot.borrow_mut().take();
        });
        self.native.ensure_handlers(ctx, &mut self.inner)?;
        Ok(())
    }
}
