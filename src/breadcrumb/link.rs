//! Reuse the new library's native anchor input, URL and focus semantics without another hit root.
use super::{BreadcrumbLinkEvents, BreadcrumbLinkProps};
use crate::{bindings::Bindings, prose::TextLink, theme::Theme};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    macros::component,
    text::TextStyle,
};
#[component(hierarchy:root, initialize:initialize)]
pub struct BreadcrumbLink {
    #[child]
    pub root: TextLink,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl BreadcrumbLink {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: BreadcrumbLinkProps<'_>,
        events: BreadcrumbLinkEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.root.configure(ctx, theme, None, props, events)?;
        self.bindings.clear();
        let (state, tokens) = (self.root.interaction_state(), theme.tokens.clone());
        ctx.provide_text_style(
            self.id(),
            self.bindings
                .value([state.dependency(), tokens.dependency()], move || {
                    TextStyle {
                        color: state
                            .get_val()
                            .hovered
                            .then(|| Brush::Solid(tokens.get_val().foreground)),
                        ..Default::default()
                    }
                }),
        )?;
        Ok(())
    }
}
