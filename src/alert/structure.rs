use crate::{
    data,
    part_index::{Entries, Family},
};
use gfx_ui::{build::BuildContext, ids::ElementId};
use std::collections::HashMap;

pub(super) const ACTION_SLOT: &str = "alert-action";

#[derive(Clone, Copy)]
pub(super) enum Kind {
    Root { convenience_icon: ElementId },
    Description,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Facts {
    pub authored_icon: bool,
    pub action: bool,
    pub direct_description: bool,
}

pub(super) struct Alerts;

impl Family for Alerts {
    const NAME: &'static str = "Alert";
    const ATTRIBUTE_SELECTORS: bool = true;
    type Kind = Kind;
    type Scope = Option<ElementId>;
    type Facts = Facts;

    fn compute(
        ctx: &BuildContext,
        live: &Entries<Self>,
        data: &data::Reading,
    ) -> gfx_ui::errors::Result<HashMap<ElementId, Facts>> {
        let mut facts = HashMap::with_capacity(live.len());
        for (&id, entry) in live {
            let mut part = Facts::default();
            match entry.kind {
                Kind::Root { convenience_icon } => {
                    part.authored_icon = ctx.tree.node(id)?.child_ids().any(|child| {
                        // The convenience SVG always has a native node, even when AlertProps omits it.
                        child != convenience_icon
                            && ctx.tree.is_svg(child)
                            && data.is_mounted(ctx, child)
                    });
                }
                Kind::Description => {
                    // Factories configure before attachment and later moves can change directness.
                    let owner = entry.scope.get().flatten();
                    part.direct_description =
                        owner.is_some() && data.source_parent(ctx, id)? == owner;
                }
            }
            facts.insert(id, part);
        }
        // The official :has() matches a descendant marker regardless of its host or display.
        // Scan the attribute index once and visit only the matching nodes' ancestors.
        for (action, _) in data.matching_values(ctx, "slot", &[ACTION_SLOT]) {
            for ancestor in ctx.tree.node(action)?.ancestors().skip(1) {
                let id = ancestor.id();
                if live
                    .get(&id)
                    .is_some_and(|entry| matches!(entry.kind, Kind::Root { .. }))
                {
                    facts.get_mut(&id).unwrap().action = true;
                }
            }
        }
        Ok(facts)
    }
}
