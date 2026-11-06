use crate::{
    data,
    part_index::{Entries, Family},
};
use gfx_ui::{build::BuildContext, ids::ElementId};
use std::collections::HashMap;

pub(super) struct Alerts;

impl Family for Alerts {
    const NAME: &'static str = "Alert";
    type Kind = ElementId;
    type Scope = ();
    type Facts = bool;

    fn compute(
        ctx: &BuildContext,
        live: &Entries<Self>,
        data: &data::Reading,
    ) -> gfx_ui::errors::Result<HashMap<ElementId, bool>> {
        let mut facts = HashMap::with_capacity(live.len());
        for (&id, entry) in live {
            let authored = ctx.tree.node(id)?.child_ids().any(|child| {
                // The convenience SVG always has a native node, even when AlertProps omits it.
                child != entry.kind && ctx.tree.is_svg(child) && data.is_mounted(ctx, child)
            });
            facts.insert(id, authored);
        }
        Ok(facts)
    }
}
