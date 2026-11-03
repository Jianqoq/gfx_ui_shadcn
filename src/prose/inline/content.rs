//! One normalized paragraph, with explicit anchor keys and source cursor ranges.
use gfx_ui::{
    elements::TextSelection,
    lib::cosmic_text::Cursor,
    text::{RichText, TextSpan, TextSpanStyle},
};
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq)]
pub enum InlineNode {
    Text {
        text: String,
        style: TextSpanStyle,
    },
    Break,
    /// A structural inline group. Leaf declarations retain their explicit typography.
    Group(Vec<InlineNode>),
    Link(InlineLink),
}
impl InlineNode {
    pub fn text(text: impl Into<String>) -> Self {
        Self::styled(text, TextSpanStyle::default())
    }
    pub fn styled(text: impl Into<String>, style: TextSpanStyle) -> Self {
        Self::Text {
            text: text.into(),
            style,
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct InlineLink {
    pub id: String,
    /// None creates an anchor placeholder; an empty string remains a navigable destination.
    pub href: Option<String>,
    pub accessible_name: Option<String>,
    pub children: Vec<InlineNode>,
}
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Anchor {
    pub id: String,
    pub href: Option<String>,
    pub name: String,
    pub metadata: usize,
    pub direct: bool,
    pub range: TextSelection,
}
/// Immutable CSS-normal inline text. Collapse applies across spans and anchors; explicit Break
/// nodes remain hard breaks. Nonbreaking spaces and every non-collapsible Unicode scalar survive.
#[derive(Clone, Debug, PartialEq)]
pub struct InlineContent {
    source: RichText,
    text: String,
    empty: bool,
    pub(super) anchors: Vec<Anchor>,
}
impl InlineContent {
    pub fn new(nodes: impl IntoIterator<Item = InlineNode>) -> anyhow::Result<Self> {
        let mut compiler = Compiler::default();
        for node in nodes {
            compiler.node(node, 0, 0)?;
        }
        // A terminal <br> ends the current line; it does not create an additional final strut.
        if let Some(last) = compiler.spans.last_mut()
            && last.text.ends_with('\n')
        {
            last.text.pop();
            if last.text.is_empty() {
                compiler.spans.pop();
            }
        }
        let source = RichText::new(compiler.spans)?;
        let mut text = String::new();
        let mut cursor = Cursor::new(0, 0);
        let mut started = vec![false; compiler.anchors.len()];
        for span in source.spans() {
            let start = cursor;
            for ch in span.text.chars() {
                if ch == '\n' {
                    cursor = Cursor::new(cursor.line + 1, 0);
                } else {
                    cursor.index += ch.len_utf8();
                }
            }
            if span.metadata > 0 {
                let i = span.metadata - 1;
                let anchor = &mut compiler.anchors[i];
                anchor.range = TextSelection::new(
                    if started[i] {
                        anchor.range.anchor()
                    } else {
                        Some(start)
                    },
                    Some(cursor),
                );
                started[i] = true;
                if compiler.default_names[i] {
                    anchor.name.push_str(&span.text);
                }
            }
            text.push_str(&span.text);
        }
        for (anchor, default_name) in compiler.anchors.iter_mut().zip(compiler.default_names) {
            if default_name {
                anchor.name = anchor.name.split_whitespace().collect::<Vec<_>>().join(" ");
            }
        }
        Ok(Self {
            empty: text.is_empty() && !compiler.has_break,
            source,
            text,
            anchors: compiler.anchors,
        })
    }
    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn source(&self) -> &RichText {
        &self.source
    }
    pub fn is_empty(&self) -> bool {
        self.empty
    }
    pub fn link_ids(&self) -> impl Iterator<Item = &str> {
        self.anchors.iter().map(|anchor| anchor.id.as_str())
    }
    pub fn link_count(&self) -> usize {
        self.anchors.len()
    }
}
impl Default for InlineContent {
    fn default() -> Self {
        Self::new([]).expect("empty inline content is valid")
    }
}
#[derive(Default)]
struct Compiler {
    spans: Vec<TextSpan>,
    pending: Option<TextSpan>,
    line_has_text: bool,
    has_break: bool,
    ids: HashSet<String>,
    anchors: Vec<Anchor>,
    default_names: Vec<bool>,
}
impl Compiler {
    fn append(&mut self, text: &str, style: &TextSpanStyle, metadata: usize) {
        if let Some(last) = self.spans.last_mut()
            && last.metadata == metadata
            && last.style == *style
        {
            last.text.push_str(text);
        } else {
            self.spans.push(TextSpan {
                text: text.to_owned(),
                style: style.clone(),
                metadata,
            });
        }
    }
    fn node(&mut self, node: InlineNode, metadata: usize, depth: usize) -> anyhow::Result<()> {
        match node {
            InlineNode::Text { text, style } => {
                // Validate authored metrics even if all text collapses away. Only construction
                // validates declarations; hover/focus never recompiles this immutable source.
                RichText::new([TextSpan {
                    text: String::new(),
                    style: style.clone(),
                    metadata,
                }])?;
                for ch in text.chars() {
                    if matches!(ch, ' ' | '\t' | '\r' | '\n' | '\x0c') {
                        if self.line_has_text && self.pending.is_none() {
                            self.pending = Some(TextSpan {
                                text: " ".to_owned(),
                                style: style.clone(),
                                metadata,
                            });
                        }
                    } else {
                        if let Some(pending) = self.pending.take() {
                            self.append(&pending.text, &pending.style, pending.metadata);
                        }
                        self.append(ch.encode_utf8(&mut [0; 4]), &style, metadata);
                        self.line_has_text = true;
                    }
                }
            }
            InlineNode::Break => {
                self.pending = None;
                self.append("\n", &TextSpanStyle::default(), metadata);
                self.line_has_text = false;
                self.has_break = true;
            }
            InlineNode::Group(nodes) => {
                for child in nodes {
                    self.node(child, metadata, depth + 1)?;
                }
            }
            InlineNode::Link(link) => {
                anyhow::ensure!(metadata == 0, "inline anchors cannot be nested");
                anyhow::ensure!(
                    !link.id.is_empty() && self.ids.insert(link.id.clone()),
                    "inline anchor ids must be nonempty and unique"
                );
                let next = self.anchors.len() + 1;
                self.default_names.push(link.accessible_name.is_none());
                self.anchors.push(Anchor {
                    id: link.id,
                    href: link.href,
                    name: link.accessible_name.unwrap_or_default(),
                    metadata: next,
                    direct: depth == 0,
                    range: TextSelection::default(),
                });
                for child in link.children {
                    self.node(child, next, depth + 1)?;
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn link(id: &str, nodes: Vec<InlineNode>) -> InlineNode {
        InlineNode::Link(InlineLink {
            id: id.to_owned(),
            href: Some("#docs".to_owned()),
            accessible_name: None,
            children: nodes,
        })
    }
    #[test]
    fn collapse_crosses_styles_and_anchor_edges_without_losing_unicode_or_source_identity() {
        let content = InlineContent::new([
            InlineNode::text(" \t Read  "),
            link("docs", vec![InlineNode::text(" \n é资料 ")]),
            InlineNode::text("  now\u{a0}please \n "),
        ])
        .unwrap();
        assert_eq!(content.text(), "Read é资料 now\u{a0}please");
        let anchor = &content.anchors[0];
        assert_eq!(anchor.name, "é资料");
        assert_eq!(
            anchor.range,
            TextSelection::new(Some(Cursor::new(0, 5)), Some(Cursor::new(0, 14)))
        );
        assert!(anchor.direct);
        assert!(
            content
                .source()
                .spans()
                .iter()
                .any(|s| s.metadata == anchor.metadata)
        );
    }
    #[test]
    fn hard_breaks_drop_adjacent_collapsible_spaces_but_keep_empty_lines_and_terminal_struts() {
        let content = InlineContent::new([
            InlineNode::text(" A "),
            InlineNode::Break,
            InlineNode::text("  B "),
            InlineNode::Break,
            InlineNode::Break,
        ])
        .unwrap();
        assert_eq!(content.text(), "A\nB\n");
        assert!(!InlineContent::new([InlineNode::Break]).unwrap().is_empty());
        assert!(
            InlineContent::new([InlineNode::text(" \n \t")])
                .unwrap()
                .is_empty()
        );
        assert!(InlineContent::default().is_empty());
    }
    #[test]
    fn nested_groups_keep_anchor_depth_but_nested_anchors_and_duplicate_ids_are_rejected() {
        let content = InlineContent::new([InlineNode::Group(vec![link(
            "nested",
            vec![InlineNode::text("notes")],
        )])])
        .unwrap();
        assert!(!content.anchors[0].direct);
        assert!(InlineContent::new([link("outer", vec![link("inner", vec![])])]).is_err());
        assert!(InlineContent::new([link("same", vec![]), link("same", vec![])]).is_err());
        let invalid = TextSpan {
            text: "   ".to_owned(),
            style: TextSpanStyle {
                font_size: Some(f32::NAN),
                ..Default::default()
            },
            metadata: 0,
        };
        assert!(InlineContent::new([InlineNode::styled(invalid.text, invalid.style)]).is_err());
    }
}
