use gfx_ui_shadcn::{
    button_group::ButtonGroupTextSurface,
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        interaction::ActivationKeys,
        macros::component,
        semantics::SemanticRole,
        var::StateCell,
    },
};

#[component(hierarchy:root {caption})]
pub struct AuthoredAction {
    #[child]
    pub root: Rect,
    #[child]
    pub caption: Text,
}

impl AuthoredAction {
    pub fn configure(&mut self, ctx: &mut BuildContext, presses: &StateCell<u32>) {
        self.root
            .automation_id("rendered")
            .semantic_role(SemanticRole::Button)
            .accessible_name("Authored action");
        self.root.interaction_handle().set_focus_target(true);
        self.root
            .interaction_handle()
            .set_activation_keys(ActivationKeys::EnterAndSpace);
        let presses = presses.clone();
        self.root.on_activated(ctx, move |_| {
            presses.set(presses.get_val() + 1);
            Ok(())
        });
        self.caption
            .text("Action".to_owned())
            .automation_id("render-label");
    }
}

impl ButtonGroupTextSurface for AuthoredAction {
    fn group_text_surface_mut(&mut self) -> &mut Rect {
        self.root.as_mut()
    }
}
