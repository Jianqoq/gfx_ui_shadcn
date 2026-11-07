use crate::{
    data,
    part_index::{Entries, Family},
};
use gfx_ui::{build::BuildContext, ids::ElementId};
use std::collections::HashMap;

#[derive(Clone, Copy)]
pub(super) enum Kind {
    Root { convenience_icon: ElementId },
    Description,
}

pub(super) struct Alerts;

impl Family for Alerts {
    const NAME: &'static str = "Alert";
    const ATTRIBUTE_SELECTORS: bool = true;
    type Kind = Kind;
    type Scope = Option<ElementId>;
    type Facts = bool;

    fn compute(
        ctx: &BuildContext,
        live: &Entries<Self>,
        data: &data::Reading,
    ) -> gfx_ui::errors::Result<HashMap<ElementId, bool>> {
        let mut facts = HashMap::with_capacity(live.len());
        for (&id, entry) in live {
            let applies = match entry.kind {
                Kind::Root { convenience_icon } => ctx.tree.node(id)?.child_ids().any(|child| {
                    // The convenience SVG always has a native node, even when AlertProps omits it.
                    child != convenience_icon
                        && ctx.tree.is_svg(child)
                        && data.is_mounted(ctx, child)
                }),
                Kind::Description => {
                    // Resolve after attachment. A factory can configure the description while its
                    // real native parent is still unknown, and later moves can change the selector.
                    let owner = entry.scope.get().flatten();
                    owner.is_some() && data.source_parent(ctx, id)? == owner
                }
            };
            facts.insert(id, applies);
        }
        Ok(facts)
    }
}
