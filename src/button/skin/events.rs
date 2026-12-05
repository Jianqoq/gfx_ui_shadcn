use super::{Bindings, ButtonAvailability, ButtonEvents, Control, Rect, StateCell, Widget};
use gfx_ui::{build::EventHandler, interaction::ActivationKeys};

pub(super) struct Handlers<'a> {
    pub control: &'a Control,
    pub bindings: &'a Bindings,
    pub availability: &'a ButtonAvailability,
    pub link: bool,
    pub composite: bool,
    pub keys: ActivationKeys,
    pub focus: StateCell<bool>,
    pub events: ButtonEvents,
}

impl Handlers<'_> {
    pub fn install(self, root: &mut Rect, registration: &mut impl EventHandler) {
        if self.link {
            self.control.install_link(
                root,
                registration,
                self.bindings,
                &self.availability.native_disabled,
            );
        } else {
            self.control.install_button(
                root,
                registration,
                self.bindings,
                self.availability,
                self.keys,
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
        root.on_activated(registration, move |event| {
            if let Some(callback) = &self.events.on_activate {
                callback(event)?;
            }
            Ok(())
        });
    }
}
