//! Card-specific selector rules; common membership, caching and retirement live in part_index.
use super::{CardProps, CardSize};
use crate::{
    part_index::{Entries, Family as PartFamily},
    theme::Theme,
};
use gfx_ui::{build::BuildContext, ids::ElementId, var::StateCell};
use std::collections::HashMap;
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
    spacing: f32,
    small: bool,
}
pub(super) struct Family;
pub(super) type Part = crate::part_index::Part<Family>;
impl PartFamily for Family {
    const NAME: &'static str = "Card";
    type Kind = Kind;
    type Scope = Scope;
    type Facts = Structure;
    fn compute(
        ctx: &BuildContext,
        live: &Entries<Self>,
        _data: &crate::data::Reading,
    ) -> gfx_ui::errors::Result<HashMap<ElementId, Structure>> {
        let mut facts: HashMap<_, Structure> =
            live.keys().map(|&id| (id, Structure::default())).collect();
        for (&id, entry) in live {
            let mut nearest = None;
            let mut small = false;
            for ancestor in ctx.tree.node(id)?.ancestors().skip(1) {
                let Some(parent) = live.get(&ancestor.id()) else {
                    continue;
                };
                if parent.kind == Kind::Card {
                    if let Some(scope) = parent.scope.get() {
                        nearest = nearest.or(Some(scope));
                        small |= scope.small;
                    }
                    if entry.kind == Kind::Footer {
                        facts.get_mut(&parent.id).unwrap().footer = true;
                    }
                }
                if parent.kind == Kind::Header {
                    let f = facts.get_mut(&parent.id).unwrap();
                    f.action |= entry.kind == Kind::Action;
                    f.description |= entry.kind == Kind::Description;
                }
            }
            let f = facts.get_mut(&id).unwrap();
            f.spacing = if entry.kind == Kind::Card {
                entry.scope.get().map_or(0.0, |s| s.spacing)
            } else {
                nearest.map_or(0.0, |s| s.spacing)
            };
            f.small = small;
            if entry.kind == Kind::Image
                && let Some(parent) = ctx.tree.node(id)?.parent()
                && live.get(&parent.id()).is_some_and(|e| e.kind == Kind::Card)
            {
                let mut children = parent.child_ids();
                let first = children.next() == Some(id);
                let last = parent.child_ids().last() == Some(id);
                let image = facts.get_mut(&id).unwrap();
                image.image_first = first;
                image.image_last = last;
                if first {
                    facts.get_mut(&parent.id()).unwrap().leading_image = true;
                }
            }
        }
        Ok(facts)
    }
}
impl Part {
    pub fn bind_scope(&self, theme: &Theme, props: CardProps<'_>) {
        let size = props
            .size_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.size));
        let style = theme.style.clone();
        let spacing = props.spacing;
        let scope = self
            .bindings
            .cell([size.dependency(), style.dependency()], move || {
                let small = size.get_val() == CardSize::Sm;
                Scope {
                    spacing: spacing.unwrap_or_else(|| style.get_val().card_spacing(small)),
                    small,
                }
            });
        self.bind_scope_source(scope.as_state());
    }
}
