//! Native paragraph content and source descendant-style contexts, without a browser runtime.
mod context;
mod inline;
mod link;
mod paragraph;
mod text_node;
pub use context::ProseContext;
pub(crate) use context::ProseScope;
pub use inline::{InlineContent, InlineLink, InlineNode, InlineText, InlineWidget};
pub use link::{TextLink, TextLinkEvents, TextLinkHandler, TextLinkProps};
pub use paragraph::Paragraph;
pub use text_node::TextNode;

pub(crate) fn description_wrap(viewport_width: f32) -> gfx_ui::text::TextWrapStyle {
    use gfx_ui::text::TextWrapStyle;
    if viewport_width < 768.0 {
        TextWrapStyle::Balance
    } else {
        TextWrapStyle::Pretty
    }
}

#[cfg(test)]
mod tests;
