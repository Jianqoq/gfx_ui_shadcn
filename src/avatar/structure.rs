//! Source selectors follow physical ancestry, including display:none descendants.
use super::AvatarSize;
use crate::part_index::{Entries, Family as IndexFamily};
use gfx_ui::{build::BuildContext, ids::ElementId};
use std::collections::HashMap;
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Avatar,
    Fallback,
    Badge,
    Group,
    Count,
}
#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Facts {
    pub size: AvatarSize,
    pub ancestor_size: Option<AvatarSize>,
    pub group_ring: bool,
}
pub(super) struct Family;
pub(super) type Part = crate::part_index::Part<Family>;

impl IndexFamily for Family {
    const NAME: &'static str = "Avatar";
    const ATTRIBUTE_SELECTORS: bool = true;
    type Kind = Kind;
    type Scope = AvatarSize;
    type Facts = Facts;
    fn compute(
        ctx: &BuildContext,
        live: &Entries<Self>,
        data: &crate::data::Reading,
    ) -> gfx_ui::errors::Result<HashMap<ElementId, Facts>> {
        let mut out: HashMap<_, _> = live.keys().map(|&id| (id, Facts::default())).collect();
        let sizes: HashMap<_, _> = live
            .iter()
            .filter(|(_, entry)| entry.kind == Kind::Avatar)
            .map(|(&id, entry)| {
                let size = data
                    .read_declaration(ctx, id, "size", source_size)
                    .map_or_else(
                        || Some(entry.scope.get().unwrap_or_default()),
                        Option::flatten,
                    );
                (id, size)
            })
            .collect();
        let mut groups: HashMap<_, _> = live
            .iter()
            .filter(|(_, entry)| entry.kind == Kind::Group)
            .map(|(&id, _)| (id, AvatarSize::Default))
            .collect();
        if !groups.is_empty() {
            // :has([data-size]) matches mounted source descendants regardless of widget type.
            let avatar_sizes = sizes.iter().filter_map(|(&id, &size)| {
                size.filter(|size| *size != AvatarSize::Default)
                    .map(|size| (id, size))
            });
            let other_sizes = data
                .matching_values(ctx, "size", &["sm", "lg"])
                .into_iter()
                .filter(|(id, _)| !sizes.contains_key(id))
                .filter_map(|(id, value)| source_size(value).map(|size| (id, size)));
            for (id, size) in avatar_sizes.chain(other_sizes) {
                for ancestor in data.source_ancestors(ctx, id)?.skip(1) {
                    if let Some(group) = groups.get_mut(&ancestor) {
                        *group = cascade_size(*group, size);
                    }
                }
            }
        }
        for (&id, entry) in live {
            let mut ancestor_size = None;
            let mut count_size = AvatarSize::Default;
            // Base Avatar context remains logical. Its CSS selectors match
            // physical source ancestors and stop at a source Portal.
            for ancestor in data.source_ancestors(ctx, id)?.skip(1) {
                if let Some(Some(size)) = sizes.get(&ancestor) {
                    ancestor_size = Some(cascade_size(ancestor_size.unwrap_or_default(), *size));
                }
                if entry.kind == Kind::Count
                    && let Some(group) = groups.get(&ancestor)
                {
                    count_size = cascade_size(count_size, *group);
                }
            }
            let f = out.get_mut(&id).unwrap();
            f.size = if entry.kind == Kind::Count {
                count_size
            } else {
                sizes.get(&id).copied().flatten().unwrap_or_default()
            };
            f.ancestor_size = ancestor_size;
            f.group_ring = entry.kind == Kind::Avatar
                && data
                    .source_parent(ctx, id)?
                    .is_some_and(|parent| groups.contains_key(&parent))
                && data
                    .read_declaration(ctx, id, "slot", |slot| slot == "avatar")
                    .is_none_or(|slot| slot == Some(true));
        }
        Ok(out)
    }
}

fn source_size(value: &str) -> Option<AvatarSize> {
    match value {
        "default" => Some(AvatarSize::Default),
        "sm" => Some(AvatarSize::Sm),
        "lg" => Some(AvatarSize::Lg),
        _ => None,
    }
}

fn cascade_size(current: AvatarSize, candidate: AvatarSize) -> AvatarSize {
    use AvatarSize::{Default, Lg, Sm};
    // All matching ancestor selectors participate. In both pinned styles the
    // small rule wins over large, and large wins over default.
    match (current, candidate) {
        (Sm, _) | (_, Sm) => Sm,
        (Lg, _) | (_, Lg) => Lg,
        _ => Default,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::source::Portal;
    use gfx_ui::{build::Widget, elements::Rect, testing::with_build_context, var::StateCell};

    #[test]
    fn group_size_follows_source_portals_without_reparenting() {
        with_build_context(|ctx| {
            let group = Rect::build(ctx).unwrap();
            let count = Rect::build(ctx).unwrap();
            let owner = Rect::build(ctx).unwrap();
            let surface = Rect::build(ctx).unwrap();
            let small = Rect::build(ctx).unwrap();
            ctx.tree
                .set_children(group.id(), &[count.id(), owner.id()])
                .unwrap();
            ctx.tree.set_children(owner.id(), &[surface.id()]).unwrap();
            ctx.tree.set_children(surface.id(), &[small.id()]).unwrap();
            let _group = Part::new(ctx, group.as_ref(), Kind::Group).unwrap();
            let count = Part::new(ctx, count.as_ref(), Kind::Count).unwrap();
            let avatar = Part::new(ctx, small.as_ref(), Kind::Avatar).unwrap();
            avatar.bind_scope_source(&StateCell::new(AvatarSize::Sm));

            let revision = ctx.tree.structure_generation();
            let assert_count = |ctx: &BuildContext<'_>, size| {
                count.prepare(ctx).unwrap();
                let facts = count.facts().get_val();
                assert_eq!(facts.size, size);
                assert_eq!(ctx.tree.structure_generation(), revision);
            };
            assert_count(ctx, AvatarSize::Sm);
            let portal = Portal::new(ctx, owner.as_ref(), surface.as_ref()).unwrap();
            assert_count(ctx, AvatarSize::Default);
            drop(portal);
            assert_count(ctx, AvatarSize::Sm);
        });
    }
}
