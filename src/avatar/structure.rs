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
    pub overlap: bool,
    pub has_badge: bool,
}
pub(super) struct Family;
pub(super) type Part = crate::part_index::Part<Family>;

struct GroupFacts {
    size: AvatarSize,
    last_child: Option<ElementId>,
    has_badge: bool,
}

impl IndexFamily for Family {
    const NAME: &'static str = "Avatar";
    type Kind = Kind;
    type Scope = AvatarSize;
    type Facts = Facts;
    fn compute(
        ctx: &BuildContext,
        live: &Entries<Self>,
        data: &crate::data::Reading,
    ) -> gfx_ui::errors::Result<HashMap<ElementId, Facts>> {
        let mut out: HashMap<_, _> = live.keys().map(|&id| (id, Facts::default())).collect();
        let mut groups = HashMap::new();
        for (&id, entry) in live {
            if entry.kind == Kind::Group {
                groups.insert(
                    id,
                    GroupFacts {
                        size: AvatarSize::Default,
                        last_child: data.source_child_edges(ctx, id)?.map(|(_, last)| last),
                        has_badge: false,
                    },
                );
            }
        }
        for (&id, entry) in live {
            let size = entry.scope.get().unwrap_or_default();
            let mut ancestor_size = None;
            let mut badge_scope_found = false;
            // Base Avatar context remains logical. Its CSS selectors match
            // physical source ancestors and stop at a source Portal.
            for ancestor in data.source_ancestors(ctx, id)?.skip(1) {
                if let Some(parent) = live.get(&ancestor)
                    && parent.kind == Kind::Avatar
                {
                    ancestor_size = Some(cascade_size(
                        ancestor_size.unwrap_or_default(),
                        parent.scope.get().unwrap_or_default(),
                    ));
                }
                if let Some(group) = groups.get_mut(&ancestor) {
                    if entry.kind == Kind::Avatar {
                        group.size = cascade_size(group.size, size);
                    }
                    if entry.kind == Kind::Badge && !badge_scope_found {
                        group.has_badge = true;
                        badge_scope_found = true;
                    }
                }
            }
            let f = out.get_mut(&id).unwrap();
            f.size = size;
            f.ancestor_size = ancestor_size;
            if let Some(parent) = data.source_parent(ctx, id)?
                && let Some(group) = groups.get(&parent)
            {
                f.overlap = group.last_child != Some(id);
                f.group_ring = entry.kind == Kind::Avatar;
            }
        }
        for (&id, group) in &groups {
            out.get_mut(&id).unwrap().has_badge = group.has_badge;
        }
        for (&id, entry) in live {
            if entry.kind != Kind::Count {
                continue;
            }
            let mut size = AvatarSize::Default;
            for ancestor in data.source_ancestors(ctx, id)?.skip(1) {
                if let Some(group) = groups.get(&ancestor) {
                    size = cascade_size(size, group.size);
                }
            }
            out.get_mut(&id).unwrap().size = size;
        }
        Ok(out)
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
    fn group_presence_and_last_child_follow_source_portals_without_reparenting() {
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
            let assert_count = |ctx: &BuildContext<'_>, size, overlap| {
                count.prepare(ctx).unwrap();
                let facts = count.facts().get_val();
                assert_eq!(facts.size, size);
                assert_eq!(facts.overlap, overlap);
                assert_eq!(ctx.tree.structure_generation(), revision);
            };
            assert_count(ctx, AvatarSize::Sm, true);
            let portal = Portal::new(ctx, owner.as_ref(), surface.as_ref()).unwrap();
            assert_count(ctx, AvatarSize::Default, false);
            drop(portal);
            assert_count(ctx, AvatarSize::Sm, true);
        });
    }
}
