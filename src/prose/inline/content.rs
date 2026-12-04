//! One normalized paragraph, with explicit anchor keys and source cursor ranges.
use crate::source_whitespace::{ZERO_WIDTH_SPACE, keep_collapsed_space};
use gfx_ui::{
    elements::TextSelection,
    lib::cosmic_text::Cursor,
    text::{RichText, TextSpan, TextSpanStyle},
};
use std::collections::HashSet;

const OBJECT: char = '\u{fffc}';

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
    /// A live native widget supplied through InlineText::configure_with_widgets.
    Widget(String),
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
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Atom {
    pub key: String,
    pub metadata: usize,
    anchor: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Part {
    Anchor,
    Widget(usize),
}

/// Immutable CSS-normal inline text. Collapse applies across spans and anchors; explicit Break
/// nodes remain hard breaks. Nonbreaking spaces and every non-collapsible Unicode scalar survive.
#[derive(Clone, Debug, PartialEq)]
pub struct InlineContent {
    source: RichText,
    text: String,
    empty: bool,
    pub(super) anchors: Vec<Anchor>,
    pub(super) widgets: Vec<Atom>,
    pub(super) parts: Vec<Part>,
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
            let atom = compiler.widgets.get(usize::MAX - span.metadata);
            let anchor_metadata = atom.map_or(span.metadata, |atom| atom.anchor);
            if anchor_metadata > 0 {
                let i = anchor_metadata - 1;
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
                if compiler.default_names[i] && atom.is_none() {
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
            widgets: compiler.widgets,
            parts: compiler.parts,
        })
    }
    pub fn text(&self) -> &str {
        &self.text
    }
    pub(super) fn semantic_text(&self) -> String {
        if self.widgets.is_empty() {
            return self.text.clone();
        }
        // Only generated replacement characters belong to separately exposed controls.
        self.source
            .spans()
            .iter()
            .filter(|span| usize::MAX - span.metadata >= self.widgets.len())
            .map(|span| span.text.as_str())
            .collect()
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
    pending: Option<PendingSpace>,
    previous: Option<char>,
    has_break: bool,
    ids: HashSet<String>,
    anchors: Vec<Anchor>,
    default_names: Vec<bool>,
    scope_count: usize,
    widgets: Vec<Atom>,
    widget_keys: HashSet<String>,
    parts: Vec<Part>,
}
struct PendingSpace {
    style: TextSpanStyle,
    metadata: usize,
    segment_break: bool,
    scope: usize,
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
    fn children(&mut self, children: Vec<InlineNode>, metadata: usize) -> anyhow::Result<()> {
        self.scope_count += 1;
        let scope = self.scope_count;
        for child in children {
            self.node(child, metadata, scope)?;
        }
        Ok(())
    }

    fn node(&mut self, node: InlineNode, metadata: usize, scope: usize) -> anyhow::Result<()> {
        match node {
            InlineNode::Text { text, style } => {
                // Validate authored metrics even if all text collapses away. Only construction
                // validates declarations; hover/focus never recompiles this immutable source.
                RichText::new([TextSpan {
                    text: String::new(),
                    style: style.clone(),
                    metadata,
                }])?;
                if text.is_empty() {
                    return Ok(());
                }
                let is_collapsible = |ch| matches!(ch, ' ' | '\t' | '\r' | '\n' | '\x0c');
                if let Some(pending) = &self.pending {
                    let erased_break =
                        pending.segment_break && self.previous == Some(ZERO_WIDTH_SPACE);
                    // A whitespace-only sibling cannot replace a preceding collapsible run.
                    // After a removed newline, a later item with its own context starts a new run.
                    if text.chars().all(is_collapsible) && (!erased_break || pending.scope == scope)
                    {
                        return Ok(());
                    }
                    if erased_break {
                        self.pending = None;
                    }
                }
                for ch in text.chars() {
                    if is_collapsible(ch) {
                        if self.previous.is_some() {
                            let pending = self.pending.get_or_insert_with(|| PendingSpace {
                                style: style.clone(),
                                metadata,
                                segment_break: false,
                                scope,
                            });
                            pending.segment_break |= ch == '\n';
                        }
                        continue;
                    }
                    if let Some(pending) = self.pending.take()
                        && keep_collapsed_space(pending.segment_break, self.previous, ch)
                    {
                        self.append(" ", &pending.style, pending.metadata);
                    }
                    self.append(ch.encode_utf8(&mut [0; 4]), &style, metadata);
                    self.previous = Some(ch);
                }
            }
            InlineNode::Break => {
                self.pending = None;
                self.append("\n", &TextSpanStyle::default(), metadata);
                self.previous = None;
                self.has_break = true;
            }
            InlineNode::Group(nodes) => self.children(nodes, metadata)?,
            InlineNode::Widget(key) => {
                anyhow::ensure!(
                    !key.is_empty() && self.widget_keys.insert(key.clone()),
                    "inline widget keys must be nonempty and unique"
                );
                if let Some(pending) = self.pending.take()
                    && keep_collapsed_space(pending.segment_break, self.previous, OBJECT)
                {
                    self.append(" ", &pending.style, pending.metadata);
                }
                let index = self.widgets.len();
                let object_metadata = usize::MAX - index;
                self.widgets.push(Atom {
                    key,
                    metadata: object_metadata,
                    anchor: metadata,
                });
                self.parts.push(Part::Widget(index));
                self.append(
                    OBJECT.encode_utf8(&mut [0; 4]),
                    &TextSpanStyle::default(),
                    object_metadata,
                );
                self.previous = Some(OBJECT);
            }
            InlineNode::Link(link) => {
                anyhow::ensure!(metadata == 0, "inline anchors cannot be nested");
                anyhow::ensure!(
                    !link.id.is_empty() && self.ids.insert(link.id.clone()),
                    "inline anchor ids must be nonempty and unique"
                );
                let next = self.anchors.len() + 1;
                self.default_names.push(link.accessible_name.is_none());
                self.parts.push(Part::Anchor);
                self.anchors.push(Anchor {
                    id: link.id,
                    href: link.href,
                    name: link.accessible_name.unwrap_or_default(),
                    metadata: next,
                    direct: scope == 0,
                    range: TextSelection::default(),
                });
                self.children(link.children, next)?;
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
    fn widget_markers_preserve_source_order_and_do_not_erase_authored_characters() {
        let content = InlineContent::new([
            InlineNode::text("A\u{fffc} \n "),
            InlineNode::Widget("badge".into()),
            InlineNode::text(" "),
            link("docs", vec![InlineNode::text("read")]),
            InlineNode::Widget("button".into()),
        ])
        .unwrap();
        assert_eq!(content.text(), "A\u{fffc} \u{fffc} read\u{fffc}");
        assert_eq!(content.semantic_text(), "A\u{fffc}  read");
        assert_eq!(
            content.parts,
            [Part::Widget(0), Part::Anchor, Part::Widget(1)]
        );
        assert_eq!(
            content.anchors[0].range,
            TextSelection::new(Some(Cursor::new(0, 9)), Some(Cursor::new(0, 13)))
        );
        assert!(InlineContent::new([InlineNode::Widget("".into())]).is_err());
        assert!(
            InlineContent::new([
                InlineNode::Widget("badge".into()),
                InlineNode::Widget("badge".into())
            ])
            .is_err()
        );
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
    fn zero_width_segment_breaks_do_not_add_visible_space_or_extend_anchor_ranges() {
        let content = InlineContent::new([
            InlineNode::text("A\u{200b}"),
            link(
                "docs",
                vec![InlineNode::Group(vec![InlineNode::text("\n\tB")])],
            ),
            InlineNode::text(" C"),
        ])
        .unwrap();
        assert_eq!(content.text(), "A\u{200b}B C");
        assert_eq!(
            content.anchors[0].range,
            TextSelection::new(Some(Cursor::new(0, 4)), Some(Cursor::new(0, 5)))
        );

        let content = InlineContent::new([
            InlineNode::text("A\t"),
            InlineNode::Group(vec![InlineNode::text("\n \u{200b} B")]),
        ])
        .unwrap();
        assert_eq!(content.text(), "A\u{200b} B");
    }
    #[test]
    fn a_whitespace_only_leaf_preserves_the_pending_source_space() {
        for (pieces, expected) in [
            (&["A\u{200b} ", "\n", "B"][..], "A\u{200b} B"),
            (&["A\u{200b}", "\n", " ", "B"][..], "A\u{200b}B"),
            (&["A ", "\n", "\u{200b}B"][..], "A \u{200b}B"),
            (&["A\n", " ", "\u{200b}B"][..], "A\u{200b}B"),
            (&["A\u{200b}", "\rB"][..], "A\u{200b} B"),
            (&["A\u{200b}", " \tB"][..], "A\u{200b} B"),
        ] {
            let content = InlineContent::new(pieces.iter().copied().map(InlineNode::text)).unwrap();
            assert_eq!(content.text(), expected, "{pieces:?}");
        }
    }
    #[test]
    fn removing_a_segment_break_preserves_the_next_text_items_own_space() {
        let content = InlineContent::new([
            InlineNode::text("A\u{200b}\n"),
            link("docs", vec![InlineNode::text(" B")]),
        ])
        .unwrap();
        assert_eq!(content.text(), "A\u{200b} B");
        assert_eq!(
            content.anchors[0].range,
            TextSelection::new(Some(Cursor::new(0, 4)), Some(Cursor::new(0, 6)))
        );

        let content = InlineContent::new([
            InlineNode::text("A\u{200b}\n"),
            InlineNode::Group(vec![InlineNode::text(" ")]),
            InlineNode::text("B"),
        ])
        .unwrap();
        assert_eq!(content.text(), "A\u{200b} B");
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
