//! Component change and platform defaults have separate cancellation and key routes.
use crate::checkable::CheckableContext;
use gfx_ui::{
    build::{Widget, WidgetEventWriter},
    input::{ElementState, Key, NamedKey},
    interaction::{ActivationKeys, component_event::Activated},
    scene::event_ctx::EventCtx,
    var::StateCell,
};

#[derive(Clone)]
pub(super) struct Click {
    pub context: CheckableContext,
    pub disabled: StateCell<bool>,
    pub read_only: StateCell<bool>,
}

impl Click {
    pub fn install(
        self,
        root: &mut impl Widget,
        registration: &mut WidgetEventWriter<'_>,
        keys: ActivationKeys,
    ) {
        let click = self.clone();
        registration.set_component_action(move |event| click.run(event));
        if keys == ActivationKeys::EnterAndSpace {
            return;
        }
        let owner = root.id();
        root.on_passive_keyboard_input(registration, move |event, _| {
            // A link's native Enter and a button's Enter/Space go through the authored click.
            // Base's custom-root keyboard fallback runs the component action only.
            let activate = match (&event.event.logical_key, event.event.state) {
                (Key::Named(NamedKey::Enter), ElementState::Pressed) => {
                    keys == ActivationKeys::None
                }
                (Key::Named(NamedKey::Space), ElementState::Released) => true,
                _ => false,
            };
            if activate {
                event.run_keyboard_component_action(owner, |event| self.run(event))?;
            }
            Ok(())
        });
    }

    fn run(&self, event: &mut EventCtx<Activated>) -> anyhow::Result<()> {
        if self.disabled.get_val() {
            event.prevent_default();
        } else if !self.read_only.get_val() {
            // Cancel the platform action before proposing the change. A rejected or
            // controlled proposal still consumed this click in Base UI.
            event.prevent_default();
            self.context.activate(event)?;
        }
        Ok(())
    }
}
