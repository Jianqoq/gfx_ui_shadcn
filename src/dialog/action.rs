//! Native counterpart of Base's render prop: one root and one composed activation transaction.
use super::{DialogChangeReason, DialogContext};
use crate::{
    bindings::Bindings,
    button::{Button, ButtonEvents, ButtonProps},
    checkable::ChangeDecision,
    interaction::Control,
    theme::{FONT_FAMILY, Theme},
};
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    elements::{Rect, Text},
    interaction::component_event::Activated,
    layout::StyleExt,
    macros::component,
    prelude::*,
    scene::event_ctx::EventCtx,
    semantics::SemanticRole,
    text::TextWeight,
    var::StateCell,
};
use std::rc::Rc;

pub struct DialogActionState<'a> {
    pub disabled: &'a StateCell<bool>,
    pub expanded: Option<&'a StateCell<bool>>,
    pub has_popup: bool,
}
/// Native render adapter. It installs the supplied activation on the existing root, never a
/// nested button. Custom native controls can implement this instead of being wrapped in a hit box.
pub trait DialogAction: Widget + StyleExt + 'static {
    type Props<'a>;
    fn disabled(props: &Self::Props<'_>) -> StateCell<bool>;
    fn configure_action(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: Self::Props<'_>,
        state: DialogActionState<'_>,
        events: ButtonEvents,
    ) -> gfx_ui::errors::Result<()>;
}
impl DialogAction for Button {
    type Props<'a> = ButtonProps<'a>;
    fn disabled(props: &ButtonProps<'_>) -> StateCell<bool> {
        props.disabled.cloned().unwrap_or_default()
    }
    fn configure_action(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: ButtonProps<'_>,
        state: DialogActionState<'_>,
        events: ButtonEvents,
    ) -> gfx_ui::errors::Result<()> {
        // Reborrow props so the context-owned sources live through this configuration call.
        self.configure(
            ctx,
            theme,
            ButtonProps {
                disabled: Some(state.disabled),
                expanded: state.expanded,
                has_popup: state.has_popup,
                ..props
            },
            events,
        )
    }
}
#[derive(Clone, Copy, Default)]
pub struct DialogButtonProps<'a> {
    pub label: &'a str,
    pub accessible_name: Option<&'a str>,
    pub disabled: Option<&'a StateCell<bool>>,
}
/// Base's default unstyled native button. Use DialogTrigger<Button> for shadcn Button rendering.
#[component(hierarchy:root {label},initialize:initialize,prepare:prepare)]
pub struct DialogButton {
    #[child]
    pub root: Rect,
    #[child]
    pub label: Text,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(Control::default())]
    control: Control,
    #[default(None)]
    availability: Option<crate::fieldset::Reading>,
}
impl DialogButton {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.availability = Some(crate::fieldset::Reading::new(ctx, self.root.as_ref())?);
        self.bindings.attach(ctx, self.id())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.availability.as_ref().unwrap().prepare(ctx)
    }
}
impl DialogAction for DialogButton {
    type Props<'a> = DialogButtonProps<'a>;
    fn disabled(props: &DialogButtonProps<'_>) -> StateCell<bool> {
        props.disabled.cloned().unwrap_or_default()
    }
    fn configure_action(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: DialogButtonProps<'_>,
        state: DialogActionState<'_>,
        events: ButtonEvents,
    ) -> gfx_ui::errors::Result<()> {
        if props.label.is_empty() && props.accessible_name.is_none() {
            return Err(anyhow::anyhow!("A Dialog button requires an accessible name").into());
        }
        self.availability.as_ref().unwrap().validate(ctx)?;
        self.bindings.clear();
        self.root
            .color(Color::TRANSPARENT)
            .flex_direction(flex_row())
            .align_items(align_center())
            .semantic_role(SemanticRole::Button)
            .accessible_name(props.accessible_name.unwrap_or(props.label).to_owned());
        if let Some(expanded) = state.expanded {
            self.root.semantic_expanded(expanded);
        } else {
            self.root.semantics_handle().clear_expanded();
        }
        self.label
            .text(props.label.to_owned())
            .family(FONT_FAMILY)
            .font_size(14.0)
            .line_height(20.0)
            .weight(TextWeight::NORMAL);
        let tokens = theme.tokens.clone();
        self.label
            .color(self.bindings.value([tokens.dependency()], move || {
                gfx_ui::Brush::Solid(tokens.get_val().foreground)
            }));
        let control = self.control.clone();
        let bindings = self.bindings.clone();
        // Default Dialog actions render native buttons. A logical Dialog context must not
        // erase the button's physical FieldSet ancestry or mutate the authored disabled prop.
        let disabled = self
            .availability
            .as_ref()
            .unwrap()
            .bind_disabled(&bindings, state.disabled);
        control.install(self.as_mut(), ctx, &bindings, &disabled);
        self.on_activated(ctx, move |e| {
            if let Some(f) = &events.on_activate {
                f(e)?;
            }
            Ok(())
        });
        Ok(())
    }
}
pub type DialogActionHandler =
    Rc<dyn Fn(&mut EventCtx<Activated>) -> anyhow::Result<ChangeDecision>>;
#[derive(Clone, Default)]
pub struct DialogActionEvents {
    pub on_activate: Option<DialogActionHandler>,
}
impl DialogActionEvents {
    pub fn new(
        f: impl Fn(&mut EventCtx<Activated>) -> anyhow::Result<ChangeDecision> + 'static,
    ) -> Self {
        Self {
            on_activate: Some(Rc::new(f)),
        }
    }
}
#[component(hierarchy:root,initialize:initialize)]
pub struct DialogTrigger<W: DialogAction = DialogButton, P: Clone + 'static = ()> {
    #[child]
    pub root: W,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(std::marker::PhantomData)]
    payload_type: std::marker::PhantomData<P>,
}
impl<W: DialogAction, P: Clone + 'static> DialogTrigger<W, P> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &DialogContext<P>,
        props: W::Props<'_>,
        payload: Option<P>,
        events: DialogActionEvents,
    ) -> gfx_ui::errors::Result<()> {
        let model = context.validate(ctx)?;
        let id = self.id();
        let disabled = W::disabled(&props);
        let guard = disabled.clone();
        let expanded = StateCell::new(false);
        let weak = context.clone();
        self.root.configure_action(
            ctx,
            theme,
            props,
            DialogActionState {
                disabled: &disabled,
                expanded: Some(&expanded),
                has_popup: true,
            },
            ButtonEvents::new(move |e| {
                if guard.get_val() {
                    return Ok(());
                }
                if let Some(f) = &events.on_activate
                    && f(e)? == ChangeDecision::Cancel
                {
                    return Ok(());
                }
                if !guard.get_val() {
                    weak.model()?.trigger(id, e.event.source)?;
                }
                Ok(())
            }),
        )?;
        self.bindings.clear();
        model.register_trigger(ctx, id, payload, disabled, &self.bindings, expanded);
        Ok(())
    }
}
#[component(hierarchy:root,initialize:initialize)]
pub struct DialogClose<W: DialogAction = DialogButton> {
    #[child]
    pub root: W,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl<W: DialogAction> DialogClose<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure<P: Clone + 'static>(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &DialogContext<P>,
        props: W::Props<'_>,
        events: DialogActionEvents,
    ) -> gfx_ui::errors::Result<()> {
        let model = context.validate(ctx)?;
        let disabled = W::disabled(&props);
        let guard = disabled.clone();
        let weak = context.clone();
        self.root.configure_action(
            ctx,
            theme,
            props,
            DialogActionState {
                disabled: &disabled,
                expanded: None,
                has_popup: false,
            },
            ButtonEvents::new(move |e| {
                if guard.get_val() {
                    return Ok(());
                }
                if let Some(f) = &events.on_activate
                    && f(e)? == ChangeDecision::Cancel
                {
                    return Ok(());
                }
                let model = weak.model()?;
                if !guard.get_val() && model.state().open.get_val() {
                    model.request(
                        false,
                        DialogChangeReason::ClosePress,
                        None,
                        None,
                        Some(e.event.source),
                    )?;
                }
                Ok(())
            }),
        )?;
        self.bindings.clear();
        model.register_close(ctx, self.id(), &self.bindings);
        Ok(())
    }
}

// A render anchor preserves native link keyboard/URL semantics rather than becoming a button.
impl DialogAction for crate::prose::TextLink {
    type Props<'a> = crate::prose::TextLinkProps<'a>;
    fn disabled(_: &Self::Props<'_>) -> StateCell<bool> {
        StateCell::new(false)
    }
    fn configure_action(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: Self::Props<'_>,
        state: DialogActionState<'_>,
        events: ButtonEvents,
    ) -> gfx_ui::errors::Result<()> {
        let callback = events.on_activate;
        let placeholder = callback.clone();
        let navigation = if props.href.is_some() {
            crate::prose::TextLinkEvents::new(move |_, e| {
                if let Some(callback) = &callback {
                    callback(e)?;
                }
                Ok(())
            })
        } else {
            crate::prose::TextLinkEvents::default()
        };
        self.configure(ctx, theme, None, props, navigation)?;
        if props.href.is_none() {
            // An <a> placeholder still receives ordinary clicks, but is neither a link nor a
            // keyboard focus target. Keep that distinction when adapting semantic activation.
            self.root.on_activated(ctx, move |e| {
                if let Some(callback) = &placeholder {
                    callback(e)?;
                }
                Ok(())
            });
            self.root.interaction_handle().set_focus_target(false);
        }
        if let Some(expanded) = state.expanded {
            self.root.semantic_expanded(expanded);
        } else {
            self.root.semantics_handle().clear_expanded();
        }
        Ok(())
    }
}
