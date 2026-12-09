//! A source-native anchor (or authored render action) with entry and focus opening delays.
use super::HoverCardContext;
use crate::{
    dialog::{DialogAction, DialogActionState, PassiveTriggerOptions},
    native_alias::native_alias,
    passive_trigger::TriggerState,
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    macros::WidgetTrace,
    scene::scene_ctx::SceneCtx,
    var::StateCell,
};
use std::time::{Duration, Instant};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HoverCardTriggerOptions {
    pub delay: Duration,
    pub close_delay: Duration,
}
impl Default for HoverCardTriggerOptions {
    fn default() -> Self {
        Self {
            delay: Duration::from_millis(600),
            close_delay: Duration::from_millis(300),
        }
    }
}
impl HoverCardTriggerOptions {
    pub fn validate(self) -> anyhow::Result<()> {
        let now = Instant::now();
        anyhow::ensure!(
            now.checked_add(self.delay).is_some() && now.checked_add(self.close_delay).is_some(),
            "HoverCard delay is outside the native clock range"
        );
        Ok(())
    }
}
pub struct HoverCardTriggerProps<'a, A, P = ()> {
    pub action: A,
    pub payload: Option<P>,
    pub options: HoverCardTriggerOptions,
    pub options_source: Option<&'a StateCell<HoverCardTriggerOptions>>,
}
impl<A, P> HoverCardTriggerProps<'_, A, P> {
    pub fn new(action: A) -> Self {
        Self {
            action,
            payload: None,
            options: HoverCardTriggerOptions::default(),
            options_source: None,
        }
    }
}
#[derive(WidgetTrace)]
pub struct HoverCardTrigger<W: DialogAction = crate::prose::TextLink, P: Clone + 'static = ()> {
    #[widget_trace]
    pub inner: Box<W>,
    native: TriggerState<P>,
}
fn build<W: DialogAction, P: Clone + 'static>(
    ctx: &mut BuildContext,
) -> gfx_ui::errors::Result<Box<HoverCardTrigger<W, P>>> {
    let inner = W::build(ctx)?;
    let native = TriggerState::new(ctx, inner.as_ref())?;
    Ok(Box::new(HoverCardTrigger { inner, native }))
}
fn before<W: DialogAction, P: Clone + 'static>(
    value: &mut HoverCardTrigger<W, P>,
    ctx: &mut BuildContext,
    visible: bool,
) -> gfx_ui::errors::Result<bool> {
    value.native.before(ctx, &mut value.inner, visible)
}
fn after<W: DialogAction, P: Clone + 'static>(
    value: &mut HoverCardTrigger<W, P>,
    _: &mut SceneCtx,
) -> gfx_ui::errors::Result<bool> {
    value.native.after(value.inner.as_ref());
    Ok(false)
}
fn hit<W: DialogAction, P: Clone + 'static>(
    value: &HoverCardTrigger<W, P>,
    out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    point: (f32, f32),
    clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    value.inner.hit_test(out, point, clip)
}
native_alias!([<W:DialogAction,P:Clone+'static>] HoverCardTrigger<W,P> => W,build:build,before:before,hit:hit,after:after);
impl<W: DialogAction, P: Clone + 'static> HoverCardTrigger<W, P> {
    pub fn configure<'a>(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &HoverCardContext<P>,
        props: HoverCardTriggerProps<'a, W::Props<'a>, P>,
        events: super::HoverCardActionEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.native.owner.validate(ctx)?;
        context.base.validate_window(ctx)?;
        let options = props
            .options_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.options));
        options.get_val().validate()?;
        let disabled = W::disabled(&props.action);
        self.inner.configure_action(
            ctx,
            theme,
            props.action,
            DialogActionState {
                disabled: &disabled,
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
        let source = accepted.clone();
        let focus = b.cell([source.dependency()], move || source.get_val().delay);
        let link = context.base.register_passive_trigger(
            ctx,
            self.id(),
            props.payload,
            disabled,
            PassiveTriggerOptions {
                close_on_click: StateCell::new(false),
                focus_delay: focus.as_state().clone(),
            },
            b,
        )?;
        context
            .base
            .register_anchor(ctx, self.id(), &self.native.geometry, None, b)?;
        let source = accepted.clone();
        let hover = b.cell([source.dependency()], move || {
            let value = source.get_val();
            crate::dialog::PopoverHoverOptions {
                enabled: true,
                delay: value.delay,
                close_delay: value.close_delay,
            }
        });
        let hover = context
            .base
            .register_hover(ctx, self.id(), hover.as_state(), b)?;
        self.native.link.replace(Some((link, hover)));
        let slot = self.native.link.clone();
        b.on_retire(move || {
            slot.borrow_mut().take();
        });
        self.native.ensure_handlers(ctx, &mut self.inner)?;
        Ok(())
    }
}
