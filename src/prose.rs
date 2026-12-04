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

#[cfg(test)]
mod tests;
