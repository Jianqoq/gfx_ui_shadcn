//! Marker descendant selectors reuse the common window-local part index and data cascade.
use crate::{
    data,
    part_index::{Entries, Family as PartFamily},
};
use gfx_ui::{build::BuildContext, ids::ElementId};
use std::collections::HashMap;
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Marker,
    Icon,
    Content,
}
pub(super) struct Family;
pub(super) type Part = crate::part_index::Part<Family>;
impl PartFamily for Family {
    const NAME: &'static str = "Marker";
    const ATTRIBUTE_SELECTORS: bool = true;
    type Kind = Kind;
    type Scope = ();
    type Facts = bool;
    fn compute(
        ctx: &BuildContext,
        live: &Entries<Self>,
        data: &data::Reading,
    ) -> gfx_ui::errors::Result<HashMap<ElementId, bool>> {
        let mut facts = HashMap::with_capacity(live.len());
        for (&id, entry) in live {
            // Named group selectors match any qualifying ancestor, including through a nested
            // default Marker; they are not a nearest-provider inheritance/reset mechanism.
            let separator = entry.kind == Kind::Content
                && ctx.tree.node(id)?.ancestors().skip(1).any(|a| {
                    live.get(&a.id()).is_some_and(|p| p.kind == Kind::Marker)
                        && data.matches(ctx, a.id(), "variant", "separator")
                });
            facts.insert(id, separator);
        }
        Ok(facts)
    }
}
