//! Source AttachmentAction is the shared Button with ghost/icon-xs defaults.
use super::context::{Kind, Part};
use crate::{
    button::{Button, ButtonEvents, ButtonProps, ButtonSize, ButtonVariant},
    data,
    theme::Theme,
};
use gfx_ui::{
    build::BuildContext,
    macros::component,
    var::{State, StateCell},
};
#[derive(Clone, Copy)]
pub struct AttachmentActionProps<'a> {
    pub label: &'a str,
    pub variant: ButtonVariant,
    pub variant_source: Option<&'a StateCell<ButtonVariant>>,
    pub size: ButtonSize,
    pub activation_keys: gfx_ui::interaction::ActivationKeys,
    pub expanded: Option<&'a StateCell<bool>>,
    pub has_popup: bool,
    pub disabled: Option<&'a StateCell<bool>>,
    pub invalid: Option<&'a StateCell<bool>>,
    pub leading_icon: Option<&'a str>,
    pub trailing_icon: Option<&'a str>,
    pub accessible_name: Option<&'a str>,
}
impl Default for AttachmentActionProps<'_> {
    fn default() -> Self {
        Self {
            label: "",
            variant: ButtonVariant::Ghost,
            variant_source: None,
            size: ButtonSize::IconXs,
            activation_keys: Default::default(),
            expanded: None,
            has_popup: false,
            disabled: None,
            invalid: None,
            leading_icon: None,
            trailing_icon: None,
            accessible_name: None,
        }
    }
}
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct AttachmentAction {
    #[child]
    pub root: Button,
    #[default(None)]
    data: Option<data::Provider>,
    #[default(None)]
    part: Option<Part>,
}
impl AttachmentAction {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.data = Some(data::Provider::new(ctx, self.root.as_ref())?);
        self.part = Some(Part::new(ctx, self.root.as_ref(), Kind::Action)?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().prepare(ctx)
    }
    pub fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: AttachmentActionProps<'_>,
        events: ButtonEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.root.configure(
            ctx,
            theme,
            ButtonProps {
                label: props.label,
                variant: props.variant,
                variant_source: props.variant_source,
                size: props.size,
                activation_keys: props.activation_keys,
                expanded: props.expanded,
                has_popup: props.has_popup,
                disabled: props.disabled,
                invalid: props.invalid,
                leading_icon: props.leading_icon,
                trailing_icon: props.trailing_icon,
                accessible_name: props.accessible_name,
                ..Default::default()
            },
            events,
        )?;
        self.data.as_ref().unwrap().bind(
            ctx,
            &State::new(data::Attributes::default().with("slot", "attachment-action")),
        )?;
        Ok(())
    }
}
