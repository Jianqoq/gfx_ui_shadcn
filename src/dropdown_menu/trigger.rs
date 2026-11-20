use super::{DropdownMenuContext, DropdownMenuTriggerEvents, model::EntryFocus};
use crate::{
    button_group::{ButtonGroupItem, ButtonGroupMember},
    dialog::{DialogAction, DialogButton},
    popover::{PopoverTrigger, PopoverTriggerProps},
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    input::{ElementState, Key, NamedKey},
    macros::component,
    semantics::SemanticPopup,
};

/// Uses the caller's native action root, including its existing stateful style and children.
#[component(hierarchy:root)]
pub struct DropdownMenuTrigger<W: DialogAction = DialogButton> {
    #[child]
    pub root: PopoverTrigger<W>,
}
impl<W: DialogAction + ButtonGroupMember> ButtonGroupMember for DropdownMenuTrigger<W> {
    fn set_button_group_item(&mut self, item: ButtonGroupItem) {
        self.root.set_button_group_item(item);
    }

    fn manages_group_focus() -> bool {
        W::manages_group_focus()
    }
}

impl<W: DialogAction> DropdownMenuTrigger<W> {
    pub fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &DropdownMenuContext,
        props: W::Props<'_>,
        events: DropdownMenuTriggerEvents,
    ) -> gfx_ui::errors::Result<()> {
        let model = context.validate(ctx)?;
        let disabled = W::disabled(&props);
        self.root.configure(
            ctx,
            theme,
            &model.dialog,
            PopoverTriggerProps::new(props),
            events,
        )?;
        self.semantic_has_popup(SemanticPopup::Menu);
        let id = self.id();
        let menu = context.clone();
        self.on_keyboard_input(ctx, move |e, modifiers| {
            if e.event.state != ElementState::Pressed
                || disabled.get_val()
                || modifiers.alt_key()
                || modifiers.control_key()
                || modifiers.super_key()
            {
                return Ok(());
            }
            let edge = match e.event.logical_key {
                Key::Named(NamedKey::ArrowDown) => EntryFocus::First,
                Key::Named(NamedKey::ArrowUp) => EntryFocus::Last,
                _ => return Ok(()),
            };
            if let Some(model) = menu.model()
                && model.open_at(id, edge)?
                && let Some(row) = model.focus_edge(&e.build_context()?, edge)?
                && e.request_focus(row)
            {
                model.entry.set(None);
            }
            Ok(())
        });
        Ok(())
    }
}
