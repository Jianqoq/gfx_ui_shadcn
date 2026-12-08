//! One native render action and one popup activation transaction, with optional Button styling.
use super::{DialogAction, DialogActionEvents, DialogActionState, DialogButton, DialogContext};
use crate::{
    bindings::Bindings,
    button::{Button, ButtonEvents, ButtonProps, ButtonStyle},
    button_group::{ButtonGroupItem, ButtonGroupMember},
    checkable::ChangeDecision,
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    macros::component,
    semantics::{SemanticPopup, SemanticTargets},
    var::StateCell,
};

#[component(hierarchy:root,initialize:initialize)]
pub struct DialogTrigger<W: DialogAction = DialogButton, P: Clone + 'static = ()> {
    #[child]
    pub root: W,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    source: Option<crate::data::Provider>,
    #[default(std::marker::PhantomData)]
    payload_type: std::marker::PhantomData<P>,
}
impl<W: DialogAction, P: Clone + 'static> DialogTrigger<W, P> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.source = Some(crate::data::Provider::new(ctx, self.root.as_ref())?);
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
        self.configure_action(
            ctx,
            context,
            props,
            payload,
            events,
            |action, ctx, props, state, events| {
                action.configure_action(ctx, theme, props, state, events)
            },
        )
    }

    fn configure_action<'a>(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        context: &DialogContext<P>,
        props: W::Props<'a>,
        payload: Option<P>,
        events: DialogActionEvents,
        configure: impl FnOnce(
            &mut Box<W>,
            &mut BuildContext,
            W::Props<'a>,
            DialogActionState<'_>,
            ButtonEvents,
        ) -> gfx_ui::errors::Result<()>,
    ) -> gfx_ui::errors::Result<()> {
        let model = context.validate(ctx)?;
        let id = self.id();
        // Validate the window before evaluating arbitrary render-action props, as the
        // original transaction did. Both visual paths must preserve that guard ordering.
        let disabled = W::disabled(&props);
        let guard = disabled.clone();
        let expanded = StateCell::new(false);
        let weak = context.clone();
        configure(
            &mut self.root,
            ctx,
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
                    weak.model()?
                        .trigger(id, e.event.source, e.pointer_device())?;
                }
                Ok(())
            }),
        )?;
        // UIA treats an expanded-state button as a disclosure and omits InvokePattern.
        // Both disclosure actions must reach the same guarded activation as pointer and keys.
        self.semantic_has_popup(SemanticPopup::Dialog)
            .semantic_expandable(&expanded);
        let popup = context.clone();
        self.semantic_controls(SemanticTargets::computed(move || {
            popup
                .model()
                .ok()
                .and_then(|model| model.trigger_popup_target(id))
                .into_iter()
                .collect()
        }));
        self.bindings.clear();
        self.source
            .as_ref()
            .unwrap()
            .bind_source_expanded(Some(&expanded));
        model.register_trigger(ctx, id, payload, disabled, &self.bindings, expanded);
        Ok(())
    }
}

impl<W: DialogAction + ButtonGroupMember, P: Clone + 'static> ButtonGroupMember
    for DialogTrigger<W, P>
{
    fn set_button_group_item(&mut self, item: ButtonGroupItem) {
        self.root.set_button_group_item(item);
    }

    fn manages_group_focus() -> bool {
        W::manages_group_focus()
    }
}

impl<P: Clone + 'static> DialogTrigger<Button, P> {
    /// Style the existing Button while retaining popup activation and managed visual state.
    ///
    /// This uses the same ButtonStyle contract and Motion binding as Button::configure_with_style.
    /// Reconfiguration retires the previous style's color and metrics dependencies.
    #[allow(clippy::too_many_arguments)]
    pub fn configure_with_style(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &DialogContext<P>,
        props: ButtonProps<'_>,
        payload: Option<P>,
        events: DialogActionEvents,
        style: impl ButtonStyle,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_action(
            ctx,
            context,
            props,
            payload,
            events,
            |action, ctx, props, state, events| {
                action.configure_with_style(
                    ctx,
                    theme,
                    super::action::button_props(props, state),
                    events,
                    style,
                )
            },
        )
    }
}
