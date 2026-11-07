//! Native equivalent of the imported shadcn body font/foreground defaults.
use super::{FONT_FAMILY, Theme};
use gfx_ui::{Brush, build::BuildContext, ids::ElementId, text::TextStyle};
impl Theme {
    /// Provide theme font family and foreground to arbitrary native descendants. Preserve outer
    /// size/line-height/weight declarations and explicit child overrides. Call at an application or
    /// light/dark surface root, just as the browser reference imports its global body styles.
    /// Authored fields at the same owner take priority, regardless of registration order.
    /// Rebinding and actual owner removal release the previous theme producer.
    pub fn provide_text_style(
        &self,
        ctx: &mut BuildContext,
        owner: ElementId,
    ) -> gfx_ui::errors::Result<()> {
        ctx.provide_default_text_style(
            owner,
            self.tokens.map_state(|tokens| TextStyle {
                family: Some(FONT_FAMILY),
                color: Some(Brush::Solid(tokens.foreground)),
                ..Default::default()
            }),
        )?;
        Ok(())
    }
}
