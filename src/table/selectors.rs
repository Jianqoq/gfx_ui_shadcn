//! Source descendants style rows and cells independently of measured table tracks.
use super::context::Kind;
use crate::part_index::{Entries, Family as IndexFamily};
use gfx_ui::{build::BuildContext, ids::ElementId};
use std::collections::HashMap;

#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Facts {
    pub checkbox: bool,
    pub expanded: bool,
}

pub(super) struct Family;
pub(super) type Part = crate::part_index::Part<Family>;

impl IndexFamily for Family {
    const NAME: &'static str = "Table descendant selectors";
    const SOURCE_ARIA_SELECTORS: bool = true;
    type Kind = Kind;
    type Scope = ();
    type Facts = Facts;

    fn compute(
        ctx: &BuildContext,
        live: &Entries<Self>,
        data: &crate::data::Reading,
    ) -> gfx_ui::errors::Result<HashMap<ElementId, Facts>> {
        let mut facts: HashMap<_, _> = live.keys().map(|&id| (id, Facts::default())).collect();
        for marker in data.aria_markers(ctx) {
            for owner in data.source_ancestors(ctx, marker.id)?.skip(1) {
                let Some(entry) = live.get(&owner) else {
                    continue;
                };
                let result = facts.get_mut(&owner).unwrap();
                if entry.kind.cell() {
                    result.checkbox |= marker.checkbox;
                }
                if entry.kind == Kind::Row {
                    result.expanded |= marker.expanded;
                }
            }
        }
        Ok(facts)
    }
}
