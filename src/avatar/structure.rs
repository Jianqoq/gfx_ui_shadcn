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
    Icon,
}
#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Facts {
    pub size: AvatarSize,
    pub small: bool,
    pub large: bool,
    pub group_ring: bool,
    pub overlap: bool,
    pub icon_size: f32,
    pub hide_icon: bool,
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
        let mut groups: HashMap<ElementId, (bool, bool)> = HashMap::new();
        for (&id, entry) in live {
            let mut small = false;
            let mut large = false;
            let mut size = entry.scope.get().unwrap_or_default();
            let mut nearest = false;
            for node in ctx.tree.node(id)?.ancestors().skip(1) {
                if let Some(parent) = live.get(&node.id()) {
                    if parent.kind == Kind::Avatar {
                        let s = parent.scope.get().unwrap_or_default();
                        small |= s == AvatarSize::Sm;
                        large |= s == AvatarSize::Lg;
                        if !nearest {
                            size = s;
                            nearest = true;
                        }
                    }
                    if parent.kind == Kind::Group && entry.kind == Kind::Avatar {
                        let flags = groups.entry(parent.id).or_default();
                        let own = entry.scope.get().unwrap_or_default();
                        flags.0 |= own == AvatarSize::Sm;
                        flags.1 |= own == AvatarSize::Lg;
                    }
                }
            }
            let f = out.get_mut(&id).unwrap();
            f.size = size;
            f.small = small;
            f.large = large;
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
            let mut small = false;
            let mut large = false;
            for n in ctx.tree.node(id)?.ancestors().skip(1) {
                if let Some((s, l)) = groups.get(&n.id()) {
                    small |= *s;
                    large |= *l;
                }
            }
            out.get_mut(&id).unwrap().size = if small {
                AvatarSize::Sm
            } else if large {
                AvatarSize::Lg
            } else {
                AvatarSize::Default
            };
        }
        for (&id, entry) in live {
            if entry.kind != Kind::Icon {
                continue;
            }
            if let Some(parent) = ctx.tree.node(id)?.parent()
                && let Some(p) = live.get(&parent.id())
            {
                let parent_f = out[&parent.id()];
                let f = out.get_mut(&id).unwrap();
                match p.kind {
                    Kind::Badge => {
                        f.icon_size = 8.0;
                        f.hide_icon = parent_f.small;
                    }
                    Kind::Count => {
                        f.icon_size = match parent_f.size {
                            AvatarSize::Sm => 12.0,
                            AvatarSize::Default => 16.0,
                            AvatarSize::Lg => 20.0,
                        };
                    }
                    _ => {}
                }
            }
        }
        Ok(out)
    }
}
