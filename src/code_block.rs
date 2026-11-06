//! Native composition of the pinned Base Code Block.
mod chrome;
mod content;
mod copy;
mod document;
mod family;

pub use chrome::{CodeBlock, CodeBlockActions, CodeBlockFooter, CodeBlockHeader, CodeBlockTitle};
pub use content::{CodeBlockContent, CodeBlockContentOptions, CodeBlockContentState};
pub use copy::{CodeBlockActionStyle, CodeBlockCopyButton, CodeBlockCopyButtonProps};
pub use document::{CodeBlockLine, CodeBlockLineVariant, CodeBlockSource, CodeBlockSpan};

use gfx_ui::var::StateCell;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CodeBlockVariant {
    #[default]
    Default,
    Destructive,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CodeBlockSize {
    #[default]
    Default,
    Sm,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CodeBlockOptions {
    pub variant: CodeBlockVariant,
    pub size: CodeBlockSize,
    /// A coarse-pointer surface keeps floating actions exposed, like the source media query.
    pub coarse_pointer: bool,
}

pub type CodeBlockState = StateCell<CodeBlockOptions>;

#[cfg(test)]
mod tests;
