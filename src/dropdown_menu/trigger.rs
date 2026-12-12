use super::{DropdownMenuContext, DropdownMenuTriggerEvents, model::EntryFocus};
use crate::{
    button_group::{ButtonGroupItem, ButtonGroupMember},
    checkable::ChangeDecision,
    dialog::{DialogAction, DialogButton},
    popover::{PopoverTrigger, PopoverTriggerProps},
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget, WidgetEventBindings},
    input::{ElementState, Key, MouseButton, NamedKey},
    interaction::{PointerDevice, component_event::ActivationSource},
    macros::component,
    semantics::SemanticPopup,
};

fn opens_on_press(device: Option<PointerDevice>) -> bool {
    matches!(device, Some(PointerDevice::Mouse | PointerDevice::Pen))
}

/// Uses the caller's native action root, including its existing stateful style and children.
#[component(hierarchy:root,initialize:initialize)]
pub struct DropdownMenuTrigger<W: DialogAction = DialogButton> {
    #[child]
    pub root: PopoverTrigger<W>,
    #[default(WidgetEventBindings::default())]
    input: WidgetEventBindings,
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
            DropdownMenuTriggerEvents::new(move |event| {
                let decision = events
                    .on_activate
                    .as_ref()
                    .map(|callback| callback(event))
                    .transpose()?
                    .unwrap_or(ChangeDecision::Accept);
                // Base toggles on mouse down. Preserve the authored click callback,
                // but never propose a second toggle after a committed or vetoed press.
                Ok(if opens_on_press(event.pointer_device()) {
                    ChangeDecision::Cancel
                } else {
                    decision
                })
            }),
        )?;
        self.semantic_has_popup(SemanticPopup::Menu);
        let id = self.id();
        let menu = context.clone();
        // Retire the previous menu's mouse and arrow routes without replacing
        // caller handlers on the rendered action.
        let mut input = ctx.replace_widget_event_bindings(self.root.as_ref(), &mut self.input)?;
        let guard = disabled.clone();
        self.root
            .on_mouse_down(&mut input, MouseButton::Left, move |event| {
                let device = event.pointer().device();
                if opens_on_press(Some(device))
                    && !guard.get_val()
                    && event.is_element_available(id)
                    && let Some(model) = menu.model()
                {
                    let down = event.event;
                    model.press_trigger(
                        id,
                        ActivationSource::Pointer {
                            x: down.x,
                            y: down.y,
                            button: down.button,
                            modifiers: down.modifiers,
                        },
                        device,
                    )?;
                }
                Ok(())
            });
        let menu = context.clone();
        self.root
            .on_keyboard_input(&mut input, move |e, modifiers| {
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
    fn mouse_and_pen_toggle_on_press_while_touch_and_semantic_actions_wait() {
        assert!(opens_on_press(Some(PointerDevice::Mouse)));
        assert!(opens_on_press(Some(PointerDevice::Pen)));
        assert!(!opens_on_press(Some(PointerDevice::Touch)));
        assert!(!opens_on_press(None));
    }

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
