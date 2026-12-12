use super::{Bindings, ButtonAvailability, ButtonEvents, Control, Rect, StateCell, Widget};
use gfx_ui::{
    build::WidgetEventWriter,
    input::{ElementState, Key, NamedKey},
    interaction::ActivationKeys,
};

pub(super) struct Handlers<'a> {
    pub control: &'a Control,
    pub bindings: &'a Bindings,
    pub availability: &'a ButtonAvailability,
    pub bare_link: bool,
    pub rendered_link: bool,
    pub authored_root: bool,
    pub composite: bool,
    pub keys: ActivationKeys,
    pub focus: StateCell<bool>,
    pub events: ButtonEvents,
}

impl Handlers<'_> {
    pub fn install(self, root: &mut Rect, registration: &mut WidgetEventWriter<'_>) {
        if self.bare_link {
            self.control.install_link(
                root,
                registration,
                self.bindings,
                &self.availability.native_disabled,
            );
        } else {
            let keys = match (self.rendered_link, self.keys) {
                (true, ActivationKeys::EnterAndSpace) => ActivationKeys::Enter,
                (true, ActivationKeys::Space) => ActivationKeys::None,
                (_, keys) => keys,
            };
            self.control.install_button(
                root,
                registration,
                self.bindings,
                self.availability,
                keys,
                self.composite,
            );
        }
        root.interaction_handle().set_enter_activation_repeats(true);
        let focus = self.focus.clone();
        root.on_focused(registration, move |_| {
            focus.set_if_changed(true);
            Ok(())
        });
        root.on_blurred(registration, move |_| {
            self.focus.set_if_changed(false);
            Ok(())
        });
        if self.rendered_link
            && matches!(
                self.keys,
                ActivationKeys::EnterAndSpace | ActivationKeys::Space
            )
            && let Some(callback) = self.events.on_activate.clone()
        {
            let owner = root.id();
            root.on_passive_keyboard_input(registration, move |event, _| {
                if event.event.logical_key == Key::Named(NamedKey::Space)
                    && event.event.state == ElementState::Released
                {
                    event.run_keyboard_component_action(owner, |event| callback(event))?;
                }
                Ok(())
            });
        }
        let action = move |event: &mut gfx_ui::scene::event_ctx::EventCtx<_>| {
            if !event.component_action_prevented()
                && let Some(callback) = &self.events.on_activate
            {
                callback(event)?;
            }
            Ok(())
        };
        if self.authored_root {
            // A render-provided handler gets the event before the recipe acts, even if
            // it was registered after configuration. Native link/form defaults stay separate.
            let interaction = root.interaction_handle();
            interaction.set_focus_target(true);
            interaction.set_activation_target(true);
            registration.set_component_action(action);
        } else {
            root.on_activated(registration, action);
        }
    }
}
