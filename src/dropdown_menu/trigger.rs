use super::{DropdownMenuContext, DropdownMenuTriggerEvents, model::EntryFocus};
use crate::{
    button_group::{ButtonGroupItem, ButtonGroupMember},
    dialog::{DialogAction, DialogButton},
    popover::{PopoverTrigger, PopoverTriggerProps},
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget, WidgetEventBindings},
    input::{ElementState, Key, NamedKey},
    macros::component,
    semantics::SemanticPopup,
};

/// Uses the caller's native action root, including its existing stateful style and children.
#[component(hierarchy:root,initialize:initialize)]
pub struct DropdownMenuTrigger<W: DialogAction = DialogButton> {
    #[child]
    pub root: PopoverTrigger<W>,
    #[default(WidgetEventBindings::default())]
    navigation: WidgetEventBindings,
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
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.root
            .inner
            .set_action_part(ctx, crate::dialog::ActionPart::DropdownMenuTrigger)?;
        Ok(())
    }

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
        // Rebinding the Button keeps external handlers. Retire the menu's own arrow route
        // explicitly so the previous menu cannot receive this trigger's next key.
        let mut navigation =
            ctx.replace_widget_event_bindings(self.root.as_ref(), &mut self.navigation)?;
        self.root
            .on_keyboard_input(&mut navigation, move |e, modifiers| {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{dialog::DialogButtonProps, dropdown_menu::DropdownMenu};
    use gfx_ui::testing::with_build_context;
    use std::rc::Rc;

    #[test]
    fn reassigning_a_trigger_releases_the_previous_menus_arrow_handler() {
        with_build_context(|ctx| {
            let first = DropdownMenu::build(ctx).unwrap();
            let second = DropdownMenu::build(ctx).unwrap();
            let first_model = first.context().model().unwrap();
            let mut trigger = DropdownMenuTrigger::<DialogButton>::build(ctx).unwrap();
            let initial = Rc::weak_count(&first_model);
            for menu in [&first, &second] {
                trigger
                    .configure(
                        ctx,
                        &Theme::default(),
                        &menu.context(),
                        DialogButtonProps {
                            label: "Actions",
                            ..Default::default()
                        },
                        DropdownMenuTriggerEvents::default(),
                    )
                    .unwrap();
            }
            // A stale ArrowUp/Down closure can still open the original menu while it lives.
            assert_eq!(Rc::weak_count(&first_model), initial);
        });
    }
}
