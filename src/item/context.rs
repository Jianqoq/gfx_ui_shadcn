//! Structural selectors use actual native descendants and metadata, not authored padding hints.
use super::ItemMediaVariant;
use crate::{
    data::Reading,
    part_index::{Entries, Family as PartFamily},
};
use gfx_ui::{build::BuildContext, ids::ElementId};
use std::collections::HashMap;
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Group,
    Item,
    Media,
    Content,
    Title,
    Description,
    Actions,
    Header,
    Footer,
    Icon,
    Image,
}
impl Kind {
    pub fn slot(self) -> &'static str {
        match self {
            Self::Group => "item-group",
            Self::Item => "item",
            Self::Media => "item-media",
            Self::Content => "item-content",
            Self::Title => "item-title",
            Self::Description => "item-description",
            Self::Actions => "item-actions",
            Self::Header => "item-header",
            Self::Footer => "item-footer",
            Self::Icon => "svg",
            Self::Image => "img",
        }
    }
}
#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Facts {
    pub small: bool,
    pub xs: bool,
    pub description: bool,
    pub adjacent: bool,
    pub icon_sized: bool,
    pub image_sized: bool,
    pub dropdown: bool,
}
pub(super) struct Family;
pub(super) type Part = crate::part_index::Part<Family>;
impl PartFamily for Family {
    const NAME: &'static str = "Item";
    const ATTRIBUTE_SELECTORS: bool = true;
    type Kind = Kind;
    type Scope = ItemMediaVariant;
    type Facts = Facts;
    fn compute(
        ctx: &BuildContext,
        live: &Entries<Self>,
        data: &Reading,
    ) -> gfx_ui::errors::Result<HashMap<ElementId, Facts>> {
        let mut facts: HashMap<_, _> = live.keys().map(|&id| (id, Facts::default())).collect();
        for (&id, entry) in live {
            if !matches!(entry.kind, Kind::Group | Kind::Item) {
                continue;
            }
            let mut descendants = ctx.tree.children(id)?;
            while let Some(child) = descendants.pop() {
                let f = facts.get_mut(&id).unwrap();
                if entry.kind == Kind::Group {
                    f.small |= data.matches(ctx, child, "size", "sm");
                    f.xs |= data.matches(ctx, child, "size", "xs");
                } else {
                    f.description |= data.matches(ctx, child, "slot", "item-description");
                }
                descendants.extend(ctx.tree.children(child)?);
            }
        }
        for (&id, entry) in live {
            let mut inherited = Facts::default();
            for ancestor in ctx.tree.node(id)?.ancestors().skip(1) {
                inherited.dropdown |=
                    data.matches(ctx, ancestor.id(), "slot", "dropdown-menu-content");
                if let Some(parent) = live.get(&ancestor.id()) {
                    if parent.kind == Kind::Item {
                        inherited.small |= data.matches(ctx, parent.id, "size", "sm");
                        inherited.xs |= data.matches(ctx, parent.id, "size", "xs");
                        inherited.description |= facts[&parent.id].description;
                    }
                    if parent.kind == Kind::Media {
                        // Descendant rules come from the Media variant class, not data-variant.
                        inherited.icon_sized |= parent.scope.get() == Some(ItemMediaVariant::Icon);
                        inherited.image_sized |=
                            parent.scope.get() == Some(ItemMediaVariant::Image);
                    }
                }
            }
            let f = facts.get_mut(&id).unwrap();
            if entry.kind != Kind::Group {
                f.small = inherited.small;
                f.xs = inherited.xs;
            }
            if entry.kind != Kind::Item {
                f.description = inherited.description;
            }
            f.icon_sized = inherited.icon_sized;
            f.image_sized = inherited.image_sized;
            f.dropdown = inherited.dropdown;
            if entry.kind == Kind::Content
                && data.matches(ctx, id, "slot", "item-content")
                && let Some(parent) = ctx.tree.node(id)?.parent()
            {
                let children = parent.child_ids().collect::<Vec<_>>();
                if let Some(index) = children.iter().position(|&child| child == id)
                    && index > 0
                {
                    f.adjacent = live
                        .get(&children[index - 1])
                        .is_some_and(|previous| previous.kind == Kind::Content);
                }
            }
        }
        Ok(facts)
    }
}
