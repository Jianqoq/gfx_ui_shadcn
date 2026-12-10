//! A source-native anchor (or authored render action) with entry and focus opening delays.
use super::HoverCardContext;
use crate::{
    anchored::{AnchorClipping, AnchorRect, InlineAnchor, InlineLines},
    dialog::{DialogAction, DialogActionState, PassiveTriggerOptions},
    native_alias::native_alias,
    passive_trigger::TriggerState,
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{TextRangeGeometry, TextSelection},
    ids::ElementId,
    lib::peniko::kurbo::{Affine, Rect},
    macros::WidgetTrace,
    scene::scene_ctx::SceneCtx,
    var::{State, StateCell, batch},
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
    inline: InlineGeometry,
    anchor_clipped: StateCell<AnchorClipping>,
}

#[derive(Default)]
struct InlineGeometry {
    key: Option<(ElementId, u64, Affine, TextSelection)>,
    hits: Option<TextRangeGeometry>,
    bounds: Option<AnchorRect>,
    lines: State<Option<InlineLines>>,
}

impl InlineGeometry {
    fn clear(&mut self) {
        self.key = None;
        self.hits = None;
        self.bounds = None;
        self.lines.set_if_changed(None);
    }

    fn update(&mut self, action: &impl DialogAction, ctx: &mut SceneCtx) -> Option<AnchorRect> {
        let source = action.inline_anchor_source().and_then(|(text, range)| {
            let key = text.with_prepared_layout(|prepared| {
                (
                    text.id(),
                    prepared.revision(),
                    prepared.content_to_window(),
                    range,
                )
            })?;
            Some((text, key))
        });
        let key = source.as_ref().map(|(_, key)| *key);
        if self.key != key {
            self.key = key;
            let geometry = source.and_then(|(text, (_, _, _, range))| {
                text.inline_range_geometry(range, ctx.build_context().font_system)
            });
            let lines = geometry.as_ref().and_then(|geometry| {
                InlineLines::new(
                    geometry
                        .clone()
                        .into_window_rects()
                        .into_iter()
                        .map(|(x, y, width, height)| AnchorRect {
                            x: x.into(),
                            y: y.into(),
                            width: width.into(),
                            height: height.into(),
                        })
                        .collect(),
                )
            });
            self.hits = geometry.filter(|_| lines.is_some());
            self.bounds = lines.as_ref().map(InlineLines::bounds);
            self.lines.set_if_changed(lines);
        }
        self.bounds
    }
}
fn build<W: DialogAction, P: Clone + 'static>(
    ctx: &mut BuildContext,
) -> gfx_ui::errors::Result<Box<HoverCardTrigger<W, P>>> {
    let inner = W::build(ctx)?;
    let native = TriggerState::new(ctx, inner.as_ref())?;
    Ok(Box::new(HoverCardTrigger {
        inner,
        native,
        inline: InlineGeometry::default(),
        anchor_clipped: StateCell::default(),
    }))
}
fn before<W: DialogAction, P: Clone + 'static>(
    value: &mut HoverCardTrigger<W, P>,
    ctx: &mut BuildContext,
    visible: bool,
) -> gfx_ui::errors::Result<bool> {
    batch(|| {
        let visible = value.native.before(ctx, &mut value.inner, visible)?;
        if !visible {
            value.inline.clear();
            value
                .anchor_clipped
                .set_if_changed(AnchorClipping::default());
        }
        Ok(visible)
    })
}
fn after<W: DialogAction, P: Clone + 'static>(
    value: &mut HoverCardTrigger<W, P>,
    ctx: &mut SceneCtx,
) -> gfx_ui::errors::Result<bool> {
    batch(|| {
        let bounds = value.inline.update(value.inner.as_ref(), ctx);
        value.native.after(value.inner.as_ref(), bounds);
        let point = value
            .native
            .link
            .borrow()
            .as_ref()
            .and_then(|(_, hover)| hover.active_reference_point());
        let mut clipping = AnchorClipping::default();
        if let Some((reference, point)) = value.native.geometry.get_val().zip(point) {
            let hidden = |rect: AnchorRect| {
                let bounds = Rect::new(rect.x, rect.y, rect.x + rect.width, rect.y + rect.height);
                bounds.area() > 0.0
                    && ctx
                        .clipped_window_bounds(bounds)
                        .is_none_or(|part| part.area() <= 0.0)
            };
            clipping = if let Some(lines) = value.inline.lines.get_ref().clone() {
                InlineAnchor { lines, point }.clipping(hidden)
            } else {
                AnchorClipping::uniform(hidden(reference))
            };
        }
        value.anchor_clipped.set_if_changed(clipping);
    });
    Ok(false)
}
fn hit<W: DialogAction, P: Clone + 'static>(
    value: &HoverCardTrigger<W, P>,
    out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    point: (f32, f32),
    clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    if value
        .inline
        .hits
        .as_ref()
        .is_some_and(|geometry| !geometry.contains_point(point))
    {
        return Ok(false);
    }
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
        context.base.register_anchor(
            ctx,
            self.id(),
            &self.native.geometry,
            Some(&self.anchor_clipped),
            b,
        )?;
        context
            .base
            .register_inline_lines(ctx, self.id(), &self.inline.lines, b)?;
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
