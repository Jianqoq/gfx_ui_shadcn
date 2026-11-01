//! Native paragraph content and source descendant-style contexts, without a browser runtime.
mod context;
mod paragraph;
pub use context::ProseContext;
pub(crate) use context::ProseScope;
pub use paragraph::Paragraph;

#[cfg(test)]
mod tests;
