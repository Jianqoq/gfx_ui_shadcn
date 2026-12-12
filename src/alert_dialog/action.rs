//! The confirmation action is a Button with its own slot. Only Cancel owns a close transaction.
use crate::{
    button::{Button, ButtonEvents, ButtonProps},
    button_group::{ButtonGroupItem, ButtonGroupMember},
    data::Provider,
    dialog::{DialogAction, DialogActionState},
    theme::Theme,
};
use gfx_ui::{build::BuildContext, macros::component, var::StateCell};
use std::ops::{Deref, DerefMut};

#[component(hierarchy:button,initialize:initialize)]
pub struct AlertDialogAction {
    #[child]
    pub button: Button,
    #[default(None)]
    slot: Option<Provider>,
}

impl AlertDialogAction {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.slot = Some(Provider::slot(
            ctx,
            self.button.as_ref(),
            "alert-dialog-action",
        )?);
        Ok(())
    }
}

impl Deref for AlertDialogAction {
    type Target = Box<Button>;
    fn deref(&self) -> &Self::Target {
        &self.button
    }
}
impl DerefMut for AlertDialogAction {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.button
    }
}

impl ButtonGroupMember for AlertDialogAction {
    fn set_button_group_item(&mut self, item: ButtonGroupItem) {
        self.button.set_button_group_item(item);
    }
    fn manages_group_focus() -> bool {
        Button::manages_group_focus()
    }
}

impl DialogAction for AlertDialogAction {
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
        self.button
            .configure_action(ctx, theme, props, state, events)
    }
}
