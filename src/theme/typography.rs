//! Native equivalent of the imported shadcn body font/foreground defaults.
use super::{FONT_FAMILY, Theme};
use gfx_ui::{Brush, build::BuildContext, ids::ElementId, text::TextStyle};

/// Resolve the pinned preflight/font-mono named fallback stack against loaded fonts.
/// A plain generic monospace declaration may select a different face and advance.
/// Resolve once during native configuration; no per-frame scan or metric compensation.
pub(crate) fn ui_monospace_family(
    fonts: &gfx_ui::lib::cosmic_text::FontSystem,
) -> gfx_ui::text::Family {
    use gfx_ui::lib::cosmic_text::{Family, fontdb::Query};
    for name in [
        "SFMono-Regular",
        "Menlo",
        "Monaco",
        "Consolas",
        "Liberation Mono",
        "Courier New",
    ] {
        if fonts
            .db()
            .query(&Query {
                families: &[Family::Name(name)],
                ..Default::default()
            })
            .is_some()
        {
            return gfx_ui::text::Family::Name(name);
        }
    }
    gfx_ui::text::Family::Monospace
}
#[cfg(test)]
#[path = "typography_tests.rs"]
mod tests;
impl Theme {
    /// Install the explicit document/window theme foundation used by ordinary content and
    /// actual document-body Portals. Call during window setup, outside dynamic child factories.
    /// App-authored body metrics belong to BuildContext::provide_window_text_style.
    /// Nested surface themes should continue using provide_text_style(ctx, local_owner).
    pub fn provide_window_text_style(&self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        ctx.provide_window_base_text_style(self.tokens.map_state(|tokens| TextStyle {
            family: Some(FONT_FAMILY),
            color: Some(Brush::Solid(tokens.foreground)),
            ..Default::default()
        }))?;
        Ok(())
    }
    /// Provide theme font family and foreground to arbitrary native descendants. Preserve outer
    /// size/line-height/weight declarations and explicit child overrides. Call at an application or
    /// light/dark surface root, just as the browser reference imports its global body styles.
    /// Component recipes and authored fields at the same owner take priority over this
    /// foundation, regardless of registration order. Applying a theme never replaces a recipe.
    /// Rebinding and actual owner removal release the previous theme producer.
    pub fn provide_text_style(
        &self,
        ctx: &mut BuildContext,
        owner: ElementId,
    ) -> gfx_ui::errors::Result<()> {
        ctx.provide_base_text_style(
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
