//! Native paragraph content and source descendant-style contexts, without a browser runtime.
mod context;
mod inline;
mod link;
mod paragraph;
pub use context::ProseContext;
pub(crate) use context::ProseScope;
pub use inline::{InlineContent, InlineLink, InlineNode, InlineText};
pub use link::{TextLink, TextLinkEvents, TextLinkHandler, TextLinkProps};
pub use paragraph::Paragraph;

#[cfg(test)]
mod tests;
