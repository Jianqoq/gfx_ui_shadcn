//! Share the source Label declaration across its actual native descendants.
use crate::{bindings::Bindings, theme::Theme};
use gfx_ui::{
    Brush,
    build::BuildContext,
    ids::ElementId,
    text::{TextColorReading, TextColorScope, TextLineHeight, TextStyle, TextWeight},
    var::StateCell,
};

pub(crate) struct Typography {
    owner: ElementId,
    inherited: TextColorReading,
}
impl Typography {
    pub(crate) fn new(ctx: &mut BuildContext, owner: ElementId) -> gfx_ui::errors::Result<Self> {
        Ok(Self {
            owner,
            inherited: ctx.text_color_reader(owner, TextColorScope::Ancestors)?,
        })
    }
    pub(crate) fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.inherited.prepare(ctx)?;
        Ok(())
    }
    pub(crate) fn configure(
        &self,
        ctx: &mut BuildContext,
        bindings: &Bindings,
        theme: &Theme,
        line_height: TextLineHeight,
        invalid: Option<&StateCell<bool>>,
    ) -> gfx_ui::errors::Result<()> {
        self.prepare(ctx)?;
        let inherited = self.inherited.source();
        let tokens = theme.tokens.clone();
        let invalid = invalid.cloned().unwrap_or_default();
        ctx.provide_default_text_style(
            self.owner,
            bindings.value(
                [
                    inherited.dependency(),
                    tokens.dependency(),
                    invalid.dependency(),
                ],
                move || TextStyle {
                    font_size: Some(14.0),
                    line_height: Some(line_height),
                    weight: Some(TextWeight::MEDIUM),
                    // Read outside this owner to avoid feeding its declaration back into itself.
                    // Keep a non-solid authored brush intact and use theme ink only when unscoped.
                    color: Some(if invalid.get_val() {
                        Brush::Solid(tokens.get_val().destructive)
                    } else {
                        inherited
                            .get_ref()
                            .as_ref()
                            .cloned()
                            .unwrap_or_else(|| Brush::Solid(tokens.get_val().foreground))
                    }),
                    // Family, tracking, wrapping and alignment inherit normally; explicit child
                    // declarations still win. A leaf-only recipe missed arbitrary/late content
                    // and prevented an application from styling the actual Label root.
                    ..Default::default()
                },
            ),
        )?;
        Ok(())
    }
}
