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
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Facts {
    pub anchor: bool,
    pub separator: bool,
}

pub(super) struct Family;
pub(super) type Part = crate::part_index::Part<Family>;
impl PartFamily for Family {
    const NAME: &'static str = "Marker";
    const ATTRIBUTE_SELECTORS: bool = true;
    type Kind = Kind;
    type Scope = ();
    type Facts = Facts;
    fn compute(
        ctx: &BuildContext,
        live: &Entries<Self>,
        data: &data::Reading,
    ) -> gfx_ui::errors::Result<HashMap<ElementId, Facts>> {
        let mut facts = HashMap::with_capacity(live.len());
        for (&id, entry) in live {
            // Named group selectors match any qualifying ancestor, including through a nested
            // default Marker; a physically detached Portal no longer has that ancestor.
            let separator = entry.kind == Kind::Content
                && data.source_ancestors(ctx, id)?.skip(1).any(|ancestor| {
                    live.get(&ancestor).is_some_and(|p| p.kind == Kind::Marker)
                        && data.matches(ctx, ancestor, "variant", "separator")
                });
            let anchor = entry.kind == Kind::Marker
                && data.element(ctx, id) == Some(data::SourceElement::Link);
            facts.insert(id, Facts { anchor, separator });
        }
        Ok(facts)
    }
}
