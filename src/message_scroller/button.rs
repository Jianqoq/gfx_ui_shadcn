//! The floating source Button keeps its authored view, scroll action and Motion presentation separate.
use super::{Behavior, MessageScrollerProvider, geometry::Scrollable, provider::Inner};
use crate::{
    bindings::Bindings,
    button::{Button, ButtonEvents, ButtonHandler, ButtonProps, ButtonSize, ButtonVariant},
    data,
    interaction::Control,
    motion,
    native_alias::native_alias,
    owner::Owner,
    style::{ControlColors, Interaction},
    theme::{Theme, Tokens},
};
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    elements::Rect,
    errors::Result,
    hit_test::result::BoxHitTestResult,
    interaction::{component_event::Activated, spatial_index::ClipRegion},
    layout::StyleExt,
    lib::{peniko::kurbo::Affine, taffy::LengthPercentageAuto},
    macros::{WidgetTrace, component},
    motion::{Ease, MotionPolicy},
    prelude::*,
    scene::{event_ctx::EventCtx, scene_ctx::SceneCtx},
    var::{DerivedCell, State, StateCell},
};
use std::{
    cell::RefCell,
    rc::{Rc, Weak},
    time::Duration,
};

const DOWN: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 5v14m7-7-7 7-7-7"/></svg>"#;
const ENTER: Ease = Ease::CubicBezier(0.23, 1.0, 0.32, 1.0);
const EXIT: Ease = Ease::CubicBezier(0.7, 0.0, 0.84, 0.0);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MessageScrollerButtonDirection {
    Start,
    #[default]
    End,
}
impl MessageScrollerButtonDirection {
    fn name(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::End => "end",
        }
    }
    fn available(self, edges: Scrollable) -> bool {
        match self {
            Self::Start => edges.start,
            Self::End => edges.end,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MessageScrollerButtonState {
    pub active: bool,
    pub direction: MessageScrollerButtonDirection,
}

#[derive(Clone, Copy)]
pub struct MessageScrollerButtonProps<'a> {
    pub direction: MessageScrollerButtonDirection,
    pub behavior: Behavior,
    pub tab_stop: bool,
    pub button: ButtonProps<'a>,
}
impl Default for MessageScrollerButtonProps<'_> {
    fn default() -> Self {
        Self {
            direction: MessageScrollerButtonDirection::End,
            behavior: Behavior::Smooth,
            tab_stop: true,
            button: ButtonProps {
                variant: ButtonVariant::Secondary,
                size: ButtonSize::IconSm,
                ..Default::default()
            },
        }
    }
}

/// Return false to cancel the default scroll and retain focus.
pub type MessageScrollerButtonHandler =
    Rc<dyn Fn(&mut EventCtx<Activated>) -> anyhow::Result<bool>>;

#[derive(Clone)]
struct Action {
    provider: Weak<Inner>,
    behavior: Behavior,
    before_scroll: Option<MessageScrollerButtonHandler>,
}

// An absolute, transparent centering frame keeps transform and opacity on the complete authored
// view. The native button remains the semantic, input and data-attribute owner.
#[doc(hidden)]
#[component(hierarchy:root {view})]
pub struct Surface<W: Widget + StyleExt + 'static> {
    #[child]
    #[view_transform]
    #[opacity]
    pub root: Rect,
    #[child]
    pub view: W,
}

#[derive(WidgetTrace)]
pub struct MessageScrollerButton<W: Widget + StyleExt + 'static = Button> {
    #[widget_trace]
    inner: Box<Surface<W>>,
    owner: Owner,
    state: StateCell<MessageScrollerButtonState>,
    policy: StateCell<MotionPolicy>,
    pressed: StateCell<bool>,
    size: StateCell<(f32, f32)>,
    action: Rc<RefCell<Option<Action>>>,
    attributes: State<data::Attributes>,
    _data: data::Provider,
    _host: data::Provider,
    configuration: Bindings,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Slide {
    relative: f32,
    pixels: f32,
}
impl motion::Value for Slide {
    type Ramp = (Self, Self);
    fn prepare(start: Self, end: Self) -> Self::Ramp {
        (start, end)
    }
    fn sample((a, b): Self::Ramp, progress: f32) -> Self {
        Self {
            relative: f32::sample((a.relative, b.relative), progress),
            pixels: f32::sample((a.pixels, b.pixels), progress),
        }
    }
}
fn timing(active: bool, policy: MotionPolicy) -> (MotionPolicy, Ease) {
    let (millis, ease) = if active { (200, ENTER) } else { (400, EXIT) };
    let policy = if policy.duration().is_some() {
        MotionPolicy::Animated(Duration::from_millis(millis))
    } else {
        MotionPolicy::Instant
    };
    (policy, ease)
}
fn build<W: Widget + StyleExt + 'static>(
    ctx: &mut BuildContext,
) -> Result<Box<MessageScrollerButton<W>>> {
    ctx.construct(|ctx| {
        let mut inner = Surface::<W>::build(ctx)?;
        inner
            .root
            .position(absolute())
            .inset_left(px(0.))
            .inset_right(px(0.))
            .inset_bottom(px(16.))
            .display(flex())
            .flex_direction(flex_column())
            .align_items(align_center())
            .color(Color::TRANSPARENT);
        let owner = Owner::new(ctx, inner.root.as_ref(), "Message Scroller Button")?;
        let host = data::Provider::children_host(ctx, inner.root.as_ref())?;
        let attributes = State::new(data::Attributes::default());
        let data = data::Provider::new(ctx, inner.view.as_ref())?;
        data.bind(ctx, &attributes)?;
        let presentation = Bindings::default();
        presentation.attach(ctx, inner.id())?;
        let configuration = Bindings::default();
        configuration.attach(ctx, inner.id())?;
        let state = StateCell::new(MessageScrollerButtonState::default());
        let policy = StateCell::new(MotionPolicy::Instant);
        let pressed = StateCell::new(false);
        let size = StateCell::new((0.0_f32, 0.0_f32));
        let visibility = presentation.cell([state.dependency(), policy.dependency()], {
            let (state, policy) = (state.clone(), policy.clone());
            move || {
                let active = state.get_val().active;
                let (policy, ease) = timing(active, policy.get_val());
                (if active { 1. } else { 0. }, policy, ease)
            }
        });
        let opacity = motion::bind_target(ctx, inner.id(), &presentation, visibility.as_state());
        let slide = presentation.cell(
            [
                state.dependency(),
                policy.dependency(),
                pressed.dependency(),
            ],
            {
                let (state, policy, pressed) = (state.clone(), policy.clone(), pressed.clone());
                move || {
                    let MessageScrollerButtonState { active, direction } = state.get_val();
                    let (policy, ease) = timing(active, policy.get_val());
                    let offset = if active {
                        Slide {
                            pixels: if pressed.get_val() { 1. } else { 0. },
                            relative: 0.,
                        }
                    } else {
                        Slide {
                            pixels: 0.,
                            relative: if direction == MessageScrollerButtonDirection::Start {
                                -1.
                            } else {
                                1.
                            },
                        }
                    };
                    (offset, policy, ease)
                }
            },
        );
        let slide = motion::bind_target(ctx, inner.id(), &presentation, slide.as_state());
        inner.root.opacity(&opacity);
        inner.root.translate(&presentation.cell(
            [size.dependency(), opacity.dependency(), slide.dependency()],
            {
                let size = size.clone();
                move || {
                    let (w, h) = size.get_val();
                    let offset = slide.get_val();
                    let y = f64::from(offset.relative * h + offset.pixels);
                    let center = (f64::from(w) * 0.5, f64::from(h) * 0.5);
                    Affine::translate((center.0, center.1 + y))
                        * Affine::scale(0.95 + 0.05 * f64::from(opacity.get_val()))
                        * Affine::translate((-center.0, -center.1))
                }
            },
        ));
        Ok(Box::new(MessageScrollerButton {
            inner,
            owner,
            state,
            policy,
            pressed,
            size,
            action: Rc::new(RefCell::new(None)),
            attributes,
            _data: data,
            _host: host,
            configuration,
        }))
    })
}
fn before<W: Widget + StyleExt + 'static>(
    v: &mut MessageScrollerButton<W>,
    ctx: &mut BuildContext,
    visible: bool,
) -> Result<bool> {
    v.owner.validate(ctx)?;
    v.inner.before_compute_layout(ctx, visible)
}
fn after<W: Widget + StyleExt + 'static>(
    v: &mut MessageScrollerButton<W>,
    ctx: &mut SceneCtx,
) -> Result<bool> {
    let size = ctx.tree.layout(v.id())?.size;
    let next = (size.width, size.height);
    let changed = v.size.get_val() != next;
    v.size.set_if_changed(next);
    Ok(changed)
}
fn hit<W: Widget + StyleExt + 'static>(
    v: &MessageScrollerButton<W>,
    result: &mut BoxHitTestResult,
    point: (f32, f32),
    clip: Option<&ClipRegion>,
) -> Result<bool> {
    if v.state.get_val().active {
        v.inner.view.hit_test(result, point, clip)
    } else {
        Ok(false)
    }
}
fn portal_hit<W: Widget + StyleExt + 'static>(
    v: &MessageScrollerButton<W>,
    result: &mut BoxHitTestResult,
    point: (f32, f32),
) -> Result<bool> {
    if v.state.get_val().active {
        v.inner.hit_test_portals(result, point)
    } else {
        Ok(false)
    }
}
native_alias!([<W:Widget+StyleExt+'static>] MessageScrollerButton<W> => Surface<W>,build:build,before:before,hit:hit,after:after,portal_hit:portal_hit);

impl<W: Widget + StyleExt + 'static> MessageScrollerButton<W> {
    pub fn view(&self) -> &W {
        self.inner.view.as_ref()
    }
    pub fn view_mut(&mut self) -> &mut W {
        self.inner.view.as_mut()
    }
    pub fn state(&self) -> MessageScrollerButtonState {
        self.state.get_val()
    }
    pub fn render_state(&self) -> DerivedCell<MessageScrollerButtonState> {
        self.state.map(|state| state)
    }

    /// Install this handler on a custom view's normal native activation entry point.
    pub fn activation(&self) -> ButtonHandler {
        let (action, state) = (self.action.clone(), self.state.clone());
        Rc::new(move |e| {
            let state = state.get_val();
            if !state.active {
                return Ok(());
            }
            let Some(action) = action.borrow().clone() else {
                return Ok(());
            };
            let Some(provider) = action.provider.upgrade().filter(|p| p.alive.get()) else {
                return Ok(());
            };
            if let Some(before_scroll) = action.before_scroll
                && !before_scroll(e)?
            {
                return Ok(());
            }
            if e.is_focused(e.event.id) {
                e.request_clear_focus();
            }
            let provider = MessageScrollerProvider(provider);
            match state.direction {
                MessageScrollerButtonDirection::Start => {
                    provider.scroll_to_start(action.behavior)?
                }
                MessageScrollerButtonDirection::End => provider.scroll_to_end(action.behavior)?,
            };
            Ok(())
        })
    }

    /// Bind a caller-authored view to the same direction, inertness and scroll action as the default Button.
    pub fn bind_view(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        provider: &MessageScrollerProvider,
        props: MessageScrollerButtonProps<'_>,
        before_scroll: Option<MessageScrollerButtonHandler>,
    ) -> Result<()> {
        self.bind(ctx, theme, provider, props, before_scroll, None)
    }

    fn bind(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        provider: &MessageScrollerProvider,
        props: MessageScrollerButtonProps<'_>,
        before_scroll: Option<MessageScrollerButtonHandler>,
        control: Option<Control>,
    ) -> Result<()> {
        self.owner.validate(ctx)?;
        provider.validate(ctx)?;
        ctx.validate_owner(self.id())?;
        self.configuration.clear();
        let direction = props.direction;
        let start = direction == MessageScrollerButtonDirection::Start;
        let inset = LengthPercentageAuto::length(16.);
        self.inner
            .root
            .inset_top(if start {
                inset
            } else {
                LengthPercentageAuto::auto()
            })
            .inset_bottom(if start {
                LengthPercentageAuto::auto()
            } else {
                inset
            });
        *self.action.borrow_mut() = Some(Action {
            provider: provider.downgrade(),
            behavior: props.behavior,
            before_scroll,
        });
        let action = self.action.clone();
        self.configuration.on_retire(move || {
            action.borrow_mut().take();
        });
        let attrs = data::Attributes::default()
            .with("slot", "message-scroller-button")
            .with("direction", direction.name())
            .with("size", size_name(props.button.size));
        let attr = self.attributes.clone();
        let edge = provider.0.edges.clone();
        let variant = props
            .button
            .variant_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.button.variant));
        let input = self
            .configuration
            .cell([edge.dependency(), variant.dependency()], move || {
                (edge.get_val(), variant.get_val())
            });
        let semantics = self.view_mut().semantics_handle();
        let handle = self.view().interaction_handle();
        let (state, tab_stop) = (self.state.clone(), props.tab_stop);
        if let Some(control) = &control {
            let pressed = self.pressed.clone();
            let has_popup = props.button.has_popup;
            self.configuration.watch(&control.state, move |state| {
                pressed.set_if_changed(state.pressed && !state.disabled && !has_popup)
            });
        } else {
            self.pressed.set_if_changed(false);
        }
        let provider = provider.downgrade();
        self.configuration
            .watch(input.as_state(), move |(edges, variant)| {
                let active =
                    provider.upgrade().is_some_and(|p| p.alive.get()) && direction.available(edges);
                state.set_if_changed(MessageScrollerButtonState { active, direction });
                handle.set_focus_target(active);
                handle.set_activation_target(active);
                handle.set_tab_stop(active && tab_stop);
                semantics.set_excluded(!active);
                if !active && let Some(control) = &control {
                    control.cancel_press();
                }
                attr.set_if_changed(
                    attrs
                        .clone()
                        .with("variant", variant_name(variant))
                        .with("active", if active { "true" } else { "false" }),
                );
            });
        let policy = self.policy.clone();
        self.configuration
            .watch(&theme.motion, move |value| policy.set_if_changed(value));
        Ok(())
    }
}
impl MessageScrollerButton<Button> {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        provider: &MessageScrollerProvider,
        mut props: MessageScrollerButtonProps<'_>,
        before_scroll: Option<MessageScrollerButtonHandler>,
    ) -> Result<()> {
        self.owner.validate(ctx)?;
        provider.validate(ctx)?;
        ctx.validate_owner(self.id())?;
        let start = props.direction == MessageScrollerButtonDirection::Start;
        if props.button.label.is_empty()
            && props.button.leading_icon.is_none()
            && props.button.trailing_icon.is_none()
        {
            props.button.leading_icon = Some(DOWN);
        }
        if props.button.label.is_empty() && props.button.accessible_name.is_none() {
            props.button.accessible_name = Some(if start {
                "Scroll to start"
            } else {
                "Scroll to end"
            });
        }
        let events = ButtonEvents {
            on_activate: Some(self.activation()),
        };
        let control = self.inner.view.configure_with_palette(
            ctx,
            theme,
            props.button,
            events,
            Some(palette),
        )?;
        self.bind(ctx, theme, provider, props, before_scroll, Some(control))?;
        let size = props.button.size;
        let style = theme.style.clone();
        let rotation = self.configuration.cell([style.dependency()], move || {
            if start {
                let icon = f64::from(style.get_val().button(size, 0.).icon);
                Affine::new([-1., 0., 0., -1., icon, icon])
            } else {
                Affine::IDENTITY
            }
        });
        self.inner.view.leading.translate(&rotation);
        self.inner.view.trailing.translate(&rotation);
        Ok(())
    }
}
fn palette(
    tokens: Tokens,
    state: Interaction,
    invalid: bool,
    mut colors: ControlColors,
) -> ControlColors {
    colors.background = if state.hovered && !state.disabled {
        tokens.muted
    } else {
        tokens.background
    };
    colors.foreground = tokens.foreground;
    if !state.focused && !invalid {
        colors.border = tokens.border;
    }
    colors
}
fn variant_name(value: ButtonVariant) -> &'static str {
    match value {
        ButtonVariant::Default => "default",
        ButtonVariant::Secondary => "secondary",
        ButtonVariant::Outline => "outline",
        ButtonVariant::Destructive => "destructive",
        ButtonVariant::Ghost => "ghost",
        ButtonVariant::Link => "link",
    }
}
fn size_name(value: ButtonSize) -> &'static str {
    match value {
        ButtonSize::Xs => "xs",
        ButtonSize::Sm => "sm",
        ButtonSize::Default => "default",
        ButtonSize::Lg => "lg",
        ButtonSize::IconXs => "icon-xs",
        ButtonSize::IconSm => "icon-sm",
        ButtonSize::Icon => "icon",
        ButtonSize::IconLg => "icon-lg",
    }
}

#[cfg(test)]
mod tests;
