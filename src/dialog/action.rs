//! Native counterpart of Base's render prop: one root and one composed activation transaction.
use super::{DialogChangeReason, DialogContext};
use crate::{
    bindings::Bindings,
    button::{
        Button, ButtonContent, ButtonContentSurface, ButtonEvents, ButtonProps, ButtonRender,
        ButtonRenderProps,
    },
    button_group::{ButtonGroupItem, ButtonGroupMember},
    checkable::ChangeDecision,
    dialog_action::{DialogAction, DialogActionState},
    interaction::Control,
    theme::{FONT_FAMILY, Theme},
};
use gfx_ui::{
    Color,
    build::{BuildContext, Widget, WidgetEventBindings},
    elements::{Rect, Text},
    interaction::{ActivationKeys, component_event::Activated},
    layout::StyleExt,
    macros::component,
    prelude::*,
    scene::event_ctx::EventCtx,
    semantics::SemanticRole,
    text::TextWeight,
    var::StateCell,
};
use std::rc::Rc;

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
        self.configure(ctx, theme, button_props(props, state), events)
    }
}
// The render action must receive the transaction's disabled and expanded sources,
// regardless of whether its visual policy is the recipe or an application style.
fn button_props<'a>(props: ButtonProps<'a>, state: DialogActionState<'a>) -> ButtonProps<'a> {
    ButtonProps {
        disabled: Some(state.disabled),
        expanded: state.expanded,
        has_popup: state.has_popup,
        ..props
    }
}

impl<W: ButtonContentSurface> DialogAction for ButtonContent<W> {
    type Props<'a> = ButtonProps<'a>;

    fn disabled(props: &ButtonProps<'_>) -> StateCell<bool> {
        Button::disabled(props)
    }

    fn configure_action(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: ButtonProps<'_>,
        state: DialogActionState<'_>,
        events: ButtonEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.configure(ctx, theme, button_props(props, state), events)
    }
}

impl<W: ButtonContentSurface> DialogAction for ButtonRender<W> {
    type Props<'a> = ButtonRenderProps<'a>;

    fn disabled(props: &ButtonRenderProps<'_>) -> StateCell<bool> {
        Button::disabled(&props.button)
    }

    fn rendered_attributes(
        props: &ButtonRenderProps<'_>,
    ) -> Option<gfx_ui::var::State<crate::data::Attributes>> {
        props.attributes.cloned()
    }

    fn configure_action(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: ButtonRenderProps<'_>,
        state: DialogActionState<'_>,
        events: ButtonEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.configure(
            ctx,
            theme,
            ButtonRenderProps {
                button: button_props(props.button, state),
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
    #[default(WidgetEventBindings::default())]
    events: WidgetEventBindings,
    #[default(Control::default())]
    control: Control,
    #[default(None)]
    availability: Option<crate::fieldset::Reading>,
    #[default(StateCell::new(false))]
    external_outline: StateCell<bool>,
    #[default(None)]
    _source_element: Option<crate::data::Provider>,
    #[default(None)]
    group: Option<ButtonGroupItem>,
}
impl DialogButton {
    pub(crate) fn use_external_outline(&self, external: bool) {
        self.external_outline.set_if_changed(external);
    }

    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.availability = Some(crate::fieldset::Reading::new(ctx, self.root.as_ref())?);
        self._source_element = Some(crate::data::Provider::button(ctx, self.root.as_ref())?);
        self.bindings.attach(ctx, self.id())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.availability.as_ref().unwrap().prepare(ctx)
    }
}
impl ButtonGroupMember for DialogButton {
    fn set_button_group_item(&mut self, item: ButtonGroupItem) {
        self.group = Some(item);
    }

    fn manages_group_focus() -> bool {
        true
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
        self.availability.as_ref().unwrap().validate(ctx)?;
        self.bindings.clear();
        let authored_name = props.accessible_name.filter(|name| !name.trim().is_empty());
        crate::label::LabelLink::use_native_reference(
            ctx,
            self.root.as_mut(),
            true,
            authored_name.is_some(),
        )?;
        self.root
            .color(Color::TRANSPARENT)
            .flex_direction(flex_row())
            .align_items(align_center())
            // Base's default HTML button centers its caption, including an authored fixed width.
            // Preserve that default in the native action; later explicit caller alignment still wins.
            .justify_content(justify_center())
            .semantic_role(SemanticRole::Button)
            .accessible_name(authored_name.unwrap_or(props.label));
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
            .bind_control_disabled(&bindings, state.disabled);
        // Keep author-owned handlers and retire the earlier popup action on reconfiguration.
        let mut registration =
            ctx.replace_widget_event_bindings(self.root.as_ref(), &mut self.events)?;
        let interaction = self.root.interaction_handle();
        interaction.set_focus_target(true);
        interaction.set_activation_target(true);
        control.install_with_keys(
            self.root.as_mut(),
            &mut registration,
            &bindings,
            &disabled,
            ActivationKeys::EnterAndSpace,
        );
        registration.set_component_action(move |event| {
            if let Some(callback) = &events.on_activate {
                callback(event)?;
            }
            Ok(())
        });
        if let Some(group) = &self.group {
            // The default source button has no shadcn border. Joining still gives its
            // trailing slot the group's radius and projects its own visible focus.
            let base = self
                .bindings
                .cell([], || gfx_ui::props::BorderRadius::all(0.0));
            self.root
                .border_radius(&group.radius(&self.bindings, &base, false));
            group.watch_focus(&self.bindings, &self.control.state, |state| state.focused);
        }
        let interaction = self.control.state.clone();
        let palette = theme.tokens.clone();
        let external = self.external_outline.clone();
        self.root.outlines(self.bindings.value(
            [
                interaction.dependency(),
                palette.dependency(),
                external.dependency(),
            ],
            move || {
                let state = interaction.get_val();
                if state.focused && !state.disabled && !external.get_val() {
                    // The source's native auto outline straddles the border box. Keep its
                    // two strokes independent of authored shadows/rings and inherited corners.
                    // Neutral dark tokens do not opt into a CSS dark color-scheme.
                    vec![
                        gfx_ui::props::RectOutlineLayer::new(
                            2.,
                            crate::theme::alpha(palette.get_val().ring, 0.5),
                        )
                        .minimum_radius(3.),
                        gfx_ui::props::RectOutlineLayer::new(2., Color::WHITE)
                            .offset(1.)
                            .minimum_radius(3.),
                    ]
                } else {
                    Vec::new()
                }
            },
        ));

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
pub struct DialogClose<W: DialogAction = DialogButton> {
    #[child]
    pub root: W,
    #[default(None)]
    source: Option<super::action_source::ActionSource>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl<W: DialogAction> DialogClose<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.source = Some(super::action_source::ActionSource::new(
            ctx,
            self.root.as_ref(),
        )?);
        self.bindings.attach(ctx, self.id())
    }
    pub(crate) fn set_action_part(
        &mut self,
        ctx: &BuildContext,
        part: super::ActionPart,
    ) -> anyhow::Result<()> {
        self.source.as_mut().unwrap().set_part(ctx, part)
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
        let authored = W::rendered_attributes(&props);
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
        self.source.as_ref().unwrap().bind(
            ctx,
            &self.bindings,
            &model,
            &disabled,
            None,
            authored,
        )?;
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
    fn inline_anchor_source(
        &self,
    ) -> Option<(&gfx_ui::elements::Text, gfx_ui::elements::TextSelection)> {
        use gfx_ui::{elements::TextSelection, lib::cosmic_text::Cursor};
        let buffer = self.label.get_buffer();
        let last = buffer.lines.len().checked_sub(1)?;
        Some((
            &self.label,
            TextSelection::new(
                Some(Cursor::new(0, 0)),
                Some(Cursor::new(last, buffer.lines[last].text().len())),
            ),
        ))
    }
    fn configure_action(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: Self::Props<'_>,
        state: DialogActionState<'_>,
        events: ButtonEvents,
    ) -> gfx_ui::errors::Result<()> {
        let mut registration = self.configure_anchor(ctx, theme, None, props, state.disabled)?;
        if let Some(callback) = events.on_activate {
            // An anchor without href can take a pointer action without becoming a Tab stop.
            self.root.interaction_handle().set_activation_target(true);
            registration.set_component_action(move |event| callback(event));
        }
        if let Some(expanded) = state.expanded {
            self.root.semantic_expanded(expanded);
        } else {
            self.root.semantics_handle().clear_expanded();
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
