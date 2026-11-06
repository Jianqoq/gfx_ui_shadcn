//! A literal source text sequence with one native text layout owner.
use super::{InlineContent, InlineNode};
use crate::data::Provider;
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::Text,
    layout::StyleExt,
    macros::component,
    semantics::SemanticRole,
};

/// Literal text using the source's normal whitespace rules.
///
/// Supply one TextNode for each consecutive sequence of source strings. It occupies
/// native layout space when it has content and is transparent to element selectors.
#[component(hierarchy:root,initialize:initialize)]
pub struct TextNode {
    #[child]
    pub root: Text,
    #[default(None)]
    source: Option<Provider>,
}

impl TextNode {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.root.visible(false).semantic_role(SemanticRole::Label);
        self.source = Some(Provider::children_host(ctx, self.root.as_ref())?);
        Ok(())
    }

    pub fn set_text(&mut self, text: impl Into<String>) -> gfx_ui::errors::Result<()> {
        let content = InlineContent::new([InlineNode::text(text)])?;
        let text = content.text().to_owned();
        self.root
            .text(text.clone())
            .accessible_name(text)
            .visible(!content.is_empty());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gfx_ui::{
        elements::Rect,
        prelude::*,
        testing::{settled_semantic_snapshot, with_build_context},
    };

    #[component(hierarchy:root {before literal after})]
    struct Column {
        #[child]
        root: Rect,
        #[child]
        before: Rect,
        #[child]
        literal: TextNode,
        #[child]
        after: Rect,
    }

    #[test]
    fn collapsed_literal_whitespace_retires_the_anonymous_flex_item() {
        with_build_context(|ctx| {
            let mut column = Column::build(ctx).unwrap();
            column
                .root
                .flex_direction(flex_column())
                .gap(px(8.0))
                .width(px(200.0));
            column.before.height(px(20.0));
            column.after.height(px(20.0));
            column.literal.automation_id("literal");
            let id = column.literal.id();
            column.literal.set_text(" \t\n  ").unwrap();
            settled_semantic_snapshot(column.as_mut(), ctx, (200.0, 300.0)).unwrap();
            assert_eq!(ctx.tree.size(column.id()).unwrap().1, 48.0);

            column
                .literal
                .set_text(" First \t second\u{a0}word  ")
                .unwrap();
            let visible = settled_semantic_snapshot(column.as_mut(), ctx, (200.0, 300.0)).unwrap();
            let literal = visible.unique_node_by_automation_id("literal").unwrap();
            assert!(literal.visible);
            assert_eq!(literal.name.as_deref(), Some("First second\u{a0}word"));
            assert!(ctx.tree.size(column.id()).unwrap().1 > 48.0);

            column.literal.set_text("").unwrap();
            settled_semantic_snapshot(column.as_mut(), ctx, (200.0, 300.0)).unwrap();
            assert_eq!(column.literal.id(), id);
            assert_eq!(ctx.tree.size(column.id()).unwrap().1, 48.0);
        });
    }
}
