use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::Rect,
        macros::component,
    },
    popover::{PopoverContext, PopoverDescription, PopoverHeader, PopoverTitle},
};

#[component(hierarchy:root {header {title description} action})]
pub(crate) struct Body {
    #[child]
    root: Rect,
    #[child]
    pub(crate) header: PopoverHeader,
    #[child]
    title: PopoverTitle,
    #[child]
    description: PopoverDescription,
    #[child]
    action: Button,
}
impl Body {
    pub(crate) fn configure(
        &mut self,
        ctx: &mut BuildContext,
        context: &PopoverContext,
        action: ButtonEvents,
    ) -> gfx_ui::errors::Result<()> {
        let theme = context.theme()?;
        self.header.configure(ctx, &theme)?;
        self.header.automation_id("header");
        self.title.configure_in(ctx, &theme, context)?;
        self.title
            .root
            .text("Dimensions".to_owned())
            .automation_id("title");
        self.description.configure_in(ctx, &theme, context)?;
        self.description
            .root
            .text("Set the dimensions for the layer.".to_owned())
            .automation_id("description");
        self.action.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Apply",
                ..Default::default()
            },
            action,
        )?;
        self.action.automation_id("action");
        Ok(())
    }
}
