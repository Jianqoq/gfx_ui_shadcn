//! Card selectors follow physical source ancestry; logical ownership can cross Portals.
use super::{CardProps, CardSize, CardSpacing, container::HeaderContainer};
use crate::{
    data::{Attributes, Provider, Reading, SourceElement},
    layout_direction::{LayoutDirection, LayoutDirectionReading, use_layout_direction},
    part_index::{Entries, Family as PartFamily},
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynChildren,
    ids::ElementId,
    layout::StyleExt,
    lib::taffy::Position,
    text::{TextStyle, TextStyleReading, TextStyleScope},
    var::{DerivedCell, State, StateCell},
};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Card,
    Header,
    Title,
    Description,
    Action,
    Content,
    Footer,
    Image,
}

impl Kind {
    fn slot(self) -> Option<&'static str> {
        Some(match self {
            Self::Card => "card",
            Self::Header => "card-header",
            Self::Title => "card-title",
            Self::Description => "card-description",
            Self::Action => "card-action",
            Self::Content => "card-content",
            Self::Footer => "card-footer",
            Self::Image => return None,
        })
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Structure {
    pub spacing: f32,
    pub small: bool,
    pub footer: bool,
    pub action: bool,
    pub description: bool,
    pub leading_image: bool,
    pub image_first: bool,
    pub image_last: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Scope {
    regular: f32,
    small: f32,
}

impl Scope {
    fn spacing(self, small: bool) -> f32 {
        if small { self.small } else { self.regular }
    }
}

pub(super) struct Family;
pub(super) type Part = crate::part_index::Part<Family>;

impl PartFamily for Family {
    const NAME: &'static str = "Card";
    const ATTRIBUTE_SELECTORS: bool = true;
    type Kind = Kind;
    type Scope = Scope;
    type Facts = Structure;

    fn compute(
        ctx: &BuildContext,
        live: &Entries<Self>,
        data: &Reading,
    ) -> gfx_ui::errors::Result<HashMap<ElementId, Structure>> {
        let cards: HashMap<_, _> = live
            .values()
            .filter(|entry| entry.kind == Kind::Card)
            .map(|entry| {
                let small = data.matches(ctx, entry.id, "size", "sm");
                (
                    entry.id,
                    (entry.scope.get().map(|scope| scope.spacing(small)), small),
                )
            })
            .collect();
        let mut facts: HashMap<_, _> = live.keys().map(|&id| (id, Structure::default())).collect();

        for &id in live.keys() {
            let mut nearest = None;
            let mut small = false;
            for ancestor in data.source_ancestors(ctx, id)?.skip(1) {
                if let Some(&(spacing, ancestor_small)) = cards.get(&ancestor) {
                    nearest = nearest.or(spacing);
                    small |= ancestor_small;
                }
            }
            let f = facts.get_mut(&id).unwrap();
            f.spacing = cards
                .get(&id)
                .map_or(nearest, |&(spacing, _)| spacing)
                .unwrap_or(0.0);
            f.small = small;
        }

        // The upstream :has selectors match effective attributes on any real descendant,
        // including caller-authored hosts and hidden elements. A renamed part keeps its skin.
        let slots = ["card-action", "card-description", "card-footer"];
        for (id, slot) in data.matching_values(ctx, "slot", &slots) {
            for ancestor in data.source_ancestors(ctx, id)?.skip(1) {
                let Some(parent) = live.get(&ancestor) else {
                    continue;
                };
                let f = facts.get_mut(&parent.id).unwrap();
                match (parent.kind, slot) {
                    (Kind::Header, "card-action") => f.action = true,
                    (Kind::Header, "card-description") => f.description = true,
                    (Kind::Card, "card-footer") => f.footer = true,
                    _ => {}
                }
            }
        }

        // >img:first-child matches the effective source tag, including a custom image
        // or an outer alias overriding CardImage. Only direct image owners need an edge scan.
        let mut image_cards = HashSet::new();
        for id in data.elements(ctx, SourceElement::Image) {
            if let Some(parent) = data.source_parent(ctx, id)?
                && cards.contains_key(&parent)
            {
                image_cards.insert(parent);
            }
        }
        for parent in image_cards {
            let Some((first, last)) = data.source_child_edges(ctx, parent)? else {
                continue;
            };
            if data.element(ctx, first) == Some(SourceElement::Image) {
                facts.get_mut(&parent).unwrap().leading_image = true;
                if let Some(image) = facts.get_mut(&first) {
                    image.image_first = true;
                }
            }
            if data.element(ctx, last) == Some(SourceElement::Image)
                && let Some(image) = facts.get_mut(&last)
            {
                image.image_last = true;
            }
        }

        Ok(facts)
    }
}

pub(super) struct CardPart {
    pub part: Part,
    attributes: Provider,
    layout: LayoutDirectionReading,
    header: Option<HeaderContainer>,
    inherited_text: Option<TextStyleReading>,
}

impl CardPart {
    pub fn new(
        ctx: &mut BuildContext,
        root: &mut DynChildren,
        kind: Kind,
    ) -> gfx_ui::errors::Result<Self> {
        // The official parts are static divs. Install the default once so reconfiguring
        // spacing or theme does not overwrite a caller's authored containing block.
        root.position(Position::Static);
        let mut part = Part::new(ctx, root, kind)?;
        // Any part can supply inherited spacing to caller-authored styles. Reconcile the
        // committed facts if a later child or sibling changes what this part already used.
        part.verify_layout_inputs(ctx)?;
        let attributes = Provider::new(ctx, root)?;
        let mut values =
            Attributes::default().with("slot", kind.slot().expect("Card export has a slot"));
        if kind == Kind::Card {
            values = values.with("size", "default");
        }
        attributes.bind(ctx, &State::new(values))?;
        let layout = use_layout_direction(ctx, root)?;
        let inherited_text = matches!(kind, Kind::Card | Kind::Title | Kind::Description)
            .then(|| ctx.text_style_reader(root.id(), TextStyleScope::Ancestors))
            .transpose()?;
        let header = (kind == Kind::Header)
            .then(|| HeaderContainer::new(ctx, root))
            .transpose()?;
        Ok(Self {
            part,
            attributes,
            layout,
            header,
            inherited_text,
        })
    }

    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.prepare(ctx)?;
        self.layout.prepare(ctx)?;
        if let Some(inherited) = &self.inherited_text {
            inherited.prepare(ctx)?;
        }
        if let Some(header) = &self.header {
            header.prepare(ctx)?;
        }
        Ok(())
    }

    pub fn inherited_text(&self) -> State<TextStyle> {
        self.inherited_text
            .as_ref()
            .expect("text-bearing Card part")
            .source()
    }

    pub fn layout_direction(&self) -> StateCell<Option<LayoutDirection>> {
        self.layout.source()
    }

    pub fn resolved_spacing(&self) -> DerivedCell<f32> {
        let facts = self.part.facts();
        DerivedCell::computed_eq([facts.dependency()], move || facts.get_val().spacing)
    }

    pub fn bind_card(
        &self,
        ctx: &BuildContext,
        theme: &Theme,
        props: CardProps<'_>,
        spacing: CardSpacing,
    ) -> gfx_ui::errors::Result<()> {
        let size = props
            .size_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.size));
        let attributes = self.part.bindings.value([size.dependency()], move || {
            Attributes::default().with("slot", "card").with(
                "size",
                match size.get_val() {
                    CardSize::Default => "default",
                    CardSize::Sm => "sm",
                },
            )
        });
        self.attributes.bind(ctx, attributes.as_state())?;
        let style = theme.style.clone();
        let live_spacing = props.spacing_source.cloned();
        let inputs = std::iter::once(style.dependency())
            .chain(live_spacing.as_ref().map(StateCell::dependency));
        let scope = self.part.bindings.cell(inputs, move || {
            let style = style.get_val();
            let spacing = live_spacing.as_ref().map_or(spacing, StateCell::get_val).0;
            Scope {
                regular: spacing.unwrap_or_else(|| style.card_spacing(false)),
                small: spacing.unwrap_or_else(|| style.card_spacing(true)),
            }
        });
        self.part.bind_scope_source(scope.as_state());
        Ok(())
    }
}
