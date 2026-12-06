//! The pinned descendant and direct-child selectors over the mounted native tree.
use super::{CodeBlockOptions, CodeBlockSize, CodeBlockVariant};
use crate::{
    data::{self, Attributes},
    direction::Direction,
    part_index::{Entries, Family as PartFamily},
    style::Style,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    var::{State, StateCell},
};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Root,
    Header,
    Title,
    Actions,
    Copy,
    Content,
    Footer,
}
impl Kind {
    fn slot(self) -> &'static str {
        match self {
            Self::Root => "code-block",
            Self::Header => "code-block-header",
            Self::Title => "code-block-title",
            Self::Actions => "code-block-actions",
            Self::Copy => "code-block-copy-button",
            Self::Content => "code-block-content",
            Self::Footer => "code-block-footer",
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct RootScope {
    pub options: CodeBlockOptions,
    pub direction: Direction,
    pub hovered: bool,
    pub focused_within: bool,
}
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Scope {
    Root(RootScope),
    Content { focus_visible: bool },
}

#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Facts {
    pub root: RootScope,
    pub header: bool,
    pub footer: bool,
    pub focus_visible: bool,
    pub floating: bool,
    pub section: Option<Kind>,
}
impl Facts {
    pub fn destructive(self) -> bool {
        self.root.options.variant == CodeBlockVariant::Destructive
    }
    pub fn small(self) -> bool {
        self.root.options.size == CodeBlockSize::Sm
    }
    pub fn spacing(self, style: Style) -> f32 {
        match (style, self.small()) {
            (Style::Nova, false) | (Style::Vega, true) => 12.,
            (Style::Nova, true) => 10.,
            (Style::Vega, false) => 16.,
        }
    }
    pub fn font_size(self) -> f32 {
        if self.small() { 12. } else { 14. }
    }
    pub fn actions_visible(self) -> bool {
        !self.floating
            || self.root.options.coarse_pointer
            || self.root.hovered
            || self.root.focused_within
    }
}

pub(super) struct Family;
type Part = crate::part_index::Part<Family>;
impl PartFamily for Family {
    const NAME: &'static str = "Code Block";
    type Kind = Kind;
    type Scope = Scope;
    type Facts = Facts;
    fn compute(
        ctx: &BuildContext,
        live: &Entries<Self>,
        _: &data::Reading,
    ) -> gfx_ui::errors::Result<HashMap<ElementId, Facts>> {
        let mut roots = HashMap::new();
        let mut owners = HashMap::new();
        for (&id, entry) in live {
            if entry.kind == Kind::Root {
                let Some(Scope::Root(root)) = entry.scope.get() else {
                    continue;
                };
                roots.entry(id).or_insert_with(Facts::default).root = root;
                owners.insert(id, id);
                continue;
            }
            let node = ctx.tree.node(id)?;
            let root = node.ancestors().skip(1).find_map(|a| {
                live.get(&a.id())
                    .filter(|part| part.kind == Kind::Root)
                    .map(|part| part.id)
            });
            if let Some(root) = root {
                owners.insert(id, root);
                let facts = roots.entry(root).or_insert_with(Facts::default);
                facts.header |= entry.kind == Kind::Header;
                facts.footer |= entry.kind == Kind::Footer;
                facts.focus_visible |= node.parent().is_some_and(|parent| parent.id() == root)
                    && matches!(
                        entry.scope.get(),
                        Some(Scope::Content {
                            focus_visible: true
                        })
                    );
            }
        }
        live.iter()
            .map(|(&id, entry)| {
                let Some(&root) = owners.get(&id) else {
                    return Ok((id, Facts::default()));
                };
                let mut facts = roots[&root];
                let node = ctx.tree.node(id)?;
                facts.section = node
                    .ancestors()
                    .skip(1)
                    .take_while(|a| a.id() != root)
                    .find_map(|a| {
                        live.get(&a.id()).and_then(|entry| {
                            matches!(entry.kind, Kind::Header | Kind::Footer).then_some(entry.kind)
                        })
                    });
                facts.floating = match entry.kind {
                    Kind::Actions => node.parent().is_some_and(|parent| parent.id() == root),
                    Kind::Copy => node.parent().is_some_and(|parent| {
                        live.get(&parent.id())
                            .is_some_and(|part| part.kind == Kind::Actions)
                            && parent.parent().is_some_and(|block| block.id() == root)
                    }),
                    _ => false,
                };
                Ok((id, facts))
            })
            .collect()
    }
}

pub(super) struct CodePart {
    pub part: Part,
    data: data::Provider,
    kind: Kind,
}
impl CodePart {
    pub fn new(
        ctx: &mut BuildContext,
        root: &impl Widget,
        kind: Kind,
    ) -> gfx_ui::errors::Result<Self> {
        Self::with_data_target(ctx, root, root, kind)
    }

    pub fn with_data_target(
        ctx: &mut BuildContext,
        root: &impl Widget,
        data_target: &impl Widget,
        kind: Kind,
    ) -> gfx_ui::errors::Result<Self> {
        Ok(Self {
            part: Part::new(ctx, root, kind)?,
            data: data::Provider::new(ctx, data_target)?,
            kind,
        })
    }
    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.prepare(ctx)
    }
    pub fn facts(&self) -> StateCell<Facts> {
        self.part.facts()
    }
    pub fn attributes(&self) -> Attributes {
        Attributes::default().with("slot", self.kind.slot())
    }
    pub fn data(&self, ctx: &BuildContext, attributes: &State<Attributes>) -> anyhow::Result<()> {
        self.data.bind(ctx, attributes)
    }
}
