//! Inline group text retains arbitrary caller text/vector children and inherits its weight.
use crate::{
    bindings::Bindings,
    layout_direction::{LayoutDirectionReading, use_layout_direction},
    owner::Owner,
    theme::Theme,
};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    elements::DynChildren,
    layout::StyleExt,
    macros::component,
    prelude::*,
    text::TextStyle,
};
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct InputGroupText {
    #[child]
    pub root: DynChildren,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    owner: Option<Owner>,
    #[default(None)]
    direction: Option<LayoutDirectionReading>,
}
impl InputGroupText {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        self.owner = Some(Owner::new(ctx, self.root.as_ref(), "InputGroupText")?);
        self.direction = Some(use_layout_direction(ctx, self.root.as_ref())?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.direction.as_ref().unwrap().prepare(ctx)
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.as_ref().unwrap().validate(ctx)?;
        self.bindings.clear();
        let direction = self.direction.as_ref().unwrap();
        direction.prepare(ctx)?;
        self.root
            .flex_direction(flex_row())
            .align_items(align_center())
            .layout_direction(&direction.flow(&self.bindings))
            .gap(px(8.));
        let tokens = theme.tokens.clone();
        // The source has no data-slot and no font-weight declaration. An addon's medium weight
        // must inherit, while standalone text retains its caller's normal/bold weight.
        ctx.provide_default_text_style(
            self.id(),
            self.bindings
                .value([tokens.dependency()], move || TextStyle {
                    font_size: Some(14.),
                    line_height: Some(20.0.into()),
                    color: Some(Brush::Solid(tokens.get_val().muted_foreground)),
                    ..Default::default()
                }),
        )?;
        Ok(())
    }
}
