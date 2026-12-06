//! Unstyled native overlay button. Action siblings remain above its z-10 hit surface.
use super::context::{Kind, Part};
use crate::{button::ButtonEvents, data, interaction::Control};
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    elements::DynChildren,
    layout::StyleExt,
    macros::component,
    prelude::*,
    semantics::SemanticRole,
    var::{State, StateCell},
};
#[derive(Clone, Copy, Default)]
pub struct AttachmentTriggerProps<'a> {
    pub accessible_name: &'a str,
    pub disabled: Option<&'a StateCell<bool>>,
}
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct AttachmentTrigger {
    #[child]
    pub root: DynChildren,
    #[default(None)]
    part: Option<Part>,
    #[default(None)]
    data: Option<data::Provider>,
    #[default(Control::default())]
    control: Control,
    #[default(None)]
    availability: Option<crate::fieldset::Reading>,
}
impl AttachmentTrigger {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.availability = Some(crate::fieldset::Reading::new(ctx, self.root.as_ref())?);
        self.part = Some(Part::new(ctx, self.root.as_ref(), Kind::Trigger)?);
        self.data = Some(data::Provider::button(ctx, self.root.as_ref())?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.availability.as_ref().unwrap().prepare(ctx)?;
        self.part.as_ref().unwrap().prepare(ctx)
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        props: AttachmentTriggerProps<'_>,
        events: ButtonEvents,
    ) -> gfx_ui::errors::Result<()> {
        let part = self.part.as_ref().unwrap();
        part.validate(ctx)?;
        ctx.remove_events(self.id())?;
        part.bindings.clear();
        self.data.as_ref().unwrap().bind(
            ctx,
            &State::new(data::Attributes::default().with("slot", "attachment-trigger")),
        )?;
        self.root.paint_layer(10);
        self.root.cursor_icon(gfx_ui::input::CursorIcon::Default);
        self.root.position(absolute()).inset(px(0.));
        self.root.surface_mut().color(Color::TRANSPARENT);
        self.root.semantics_handle().set_role(SemanticRole::Button);
        let authored_name = !props.accessible_name.trim().is_empty();
        crate::label::LabelLink::use_native_reference(
            ctx,
            self.root.as_mut(),
            true,
            authored_name,
        )?;
        let semantics = self.root.semantics_handle();
        semantics.set_name_from_descendant_text(true);
        if authored_name {
            semantics.set_name(props.accessible_name);
        } else {
            semantics.clear_name();
        }
        let own_disabled = props.disabled.cloned().unwrap_or_default();
        let disabled = self
            .availability
            .as_ref()
            .unwrap()
            .bind_control_disabled(&part.bindings, &own_disabled);
        self.control
            .install(self.root.as_mut(), ctx, &part.bindings, &disabled);
        self.root.interaction_handle().set_focus_target(true);
        self.root.on_activated(ctx, move |e| {
            if let Some(handler) = &events.on_activate {
                handler(e)
            } else {
                Ok(())
            }
        });
        Ok(())
    }
}
