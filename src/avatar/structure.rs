//! Source selectors follow committed native ancestry, including display:none descendants.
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
}
pub(super) struct Family;
pub(super) type Part = crate::part_index::Part<Family>;
impl IndexFamily for Family {
    const NAME: &'static str = "Avatar";
    type Kind = Kind;
    type Scope = AvatarSize;
    type Facts = Facts;
    fn compute(
        ctx: &BuildContext,
        live: &Entries<Self>,
        _data: &crate::data::Reading,
    ) -> gfx_ui::errors::Result<HashMap<ElementId, Facts>> {
        let mut out: HashMap<_, _> = live.keys().map(|&id| (id, Facts::default())).collect();
        let mut groups = HashMap::new();
        for (&id, entry) in live {
            let size = entry.scope.get().unwrap_or_default();
            let mut ancestor_size = None;
            for node in ctx.tree.node(id)?.ancestors().skip(1) {
                if let Some(parent) = live.get(&node.id()) {
                    if parent.kind == Kind::Avatar {
                        ancestor_size = Some(cascade_size(
                            ancestor_size.unwrap_or_default(),
                            parent.scope.get().unwrap_or_default(),
                        ));
                    }
                    if parent.kind == Kind::Group && entry.kind == Kind::Avatar {
                        let group = groups.entry(parent.id).or_default();
                        *group = cascade_size(*group, size);
                    }
                }
            }
            let f = out.get_mut(&id).unwrap();
            f.size = size;
            f.ancestor_size = ancestor_size;
            if let Some(parent) = ctx.tree.node(id)?.parent()
                && live
                    .get(&parent.id())
                    .is_some_and(|e| e.kind == Kind::Group)
            {
                f.overlap = parent.child_ids().last() != Some(id);
                f.group_ring = entry.kind == Kind::Avatar;
            }
        }
        for (&id, entry) in live {
            if entry.kind != Kind::Count {
                continue;
            }
            let mut size = AvatarSize::Default;
            for n in ctx.tree.node(id)?.ancestors().skip(1) {
                if let Some(group) = groups.get(&n.id()) {
                    size = cascade_size(size, *group);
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
