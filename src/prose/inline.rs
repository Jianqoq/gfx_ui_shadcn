//! Shared inline formatting: one glyph source, independent native anchor owners.
mod anchor;
mod body;
mod content;
mod owner;
mod scroll;
use super::{ProseContext, TextLinkEvents};
use crate::{owner::Owner, theme::Theme};
pub use content::{InlineContent, InlineLink, InlineNode};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{DynMutationTicket, DynSlot},
    layout::StyleExt,
    lib::taffy::Display,
    macros::component,
    prelude::*,
};
#[component(hierarchy:root,initialize:initialize)]
pub struct InlineText {
    #[child]
    pub root: DynSlot,
    #[default(None)]
    owner: Option<Owner>,
}
impl InlineText {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.root
            .display(Display::Block)
            .width(pct(100.))
            .min_width(px(0.));
        self.owner = Some(Owner::new(ctx, self.root.as_ref(), "InlineText")?);
        Ok(())
    }
    /// Replace the paragraph atomically. Failed candidate construction preserves the previous
    /// source and every anchor callback; callers may observe the native mutation receipt.
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: Option<&ProseContext>,
        content: InlineContent,
        events: TextLinkEvents,
    ) -> gfx_ui::errors::Result<DynMutationTicket> {
        self.owner.as_ref().unwrap().validate(ctx)?;
        ctx.validate_owner(self.id())?;
        if let Some(context) = context {
            context.validate(ctx)?;
        }
        if content.anchors.iter().any(|anchor| anchor.href.is_some())
            && events.on_activate.is_none()
        {
            return Err(
                anyhow::anyhow!("inline destinations require a host navigation handler").into(),
            );
        }
        let formatter = self.id();
        let theme = theme.clone();
        let context = context.cloned();
        let (_, ticket) = self
            .root
            .handle()
            .set_with::<body::InlineBody, _>(move |body, ctx| {
                body.configure(ctx, &theme, context, content, events, formatter)
            })
            .map_err(anyhow::Error::new)?;
        Ok(ticket)
    }
}

#[cfg(test)]
mod tests;
