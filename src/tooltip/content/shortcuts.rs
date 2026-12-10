//! Popup padding follows the recipe's descendant data-slot selector.
use crate::{
    data,
    part_index::{Entries, Family},
};
use gfx_ui::{build::BuildContext, ids::ElementId};
use std::collections::HashMap;

pub(super) struct Shortcuts;
pub(super) type Part = crate::part_index::Part<Shortcuts>;

impl Family for Shortcuts {
    const NAME: &'static str = "Tooltip shortcuts";
    const ATTRIBUTE_SELECTORS: bool = true;
    type Kind = ();
    type Scope = ();
    type Facts = bool;

    fn compute(
        ctx: &BuildContext,
        live: &Entries<Self>,
        data: &data::Reading,
    ) -> gfx_ui::errors::Result<HashMap<ElementId, bool>> {
        let mut facts: HashMap<_, _> = live.keys().map(|&id| (id, false)).collect();
        if !facts.is_empty() {
            for (key, _) in data.matching_values(ctx, "slot", &["kbd"]) {
                // Native logical ownership may continue across a portal; CSS ancestry ends there.
                for popup in data.source_ancestors(ctx, key)?.skip(1) {
                    if let Some(matched) = facts.get_mut(&popup) {
                        *matched = true;
                    }
                }
            }
        }
        Ok(facts)
    }
}
