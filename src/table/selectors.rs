//! Source descendants style rows and cells independently of measured table tracks.
use super::context::Kind;
use crate::part_index::{Entries, Family as IndexFamily};
use gfx_ui::{build::BuildContext, ids::ElementId};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Facts {
    pub checkbox: bool,
    pub expanded: bool,
    pub row_header: bool,
}

pub(super) struct Family;
pub(super) type Part = crate::part_index::Part<Family>;

struct Cell {
    id: ElementId,
    header: bool,
    populated_data: bool,
}

fn infer_headers(
    ctx: &BuildContext,
    live: &Entries<Family>,
    data: &crate::data::Reading,
    facts: &mut HashMap<ElementId, Facts>,
) -> gfx_ui::errors::Result<()> {
    let mut rows = HashSet::new();
    for head in live.values().filter(|entry| entry.kind == Kind::Head) {
        if let Some(parent) = data.source_parent(ctx, head.id)?
            && live
                .get(&parent)
                .is_some_and(|entry| entry.kind == Kind::Row)
        {
            rows.insert(parent);
        }
    }
    for row in rows {
        let mut cells = Vec::new();
        data.visit_source_children(ctx, row, |id| {
            if let Some(cell) = live.get(&id).filter(|cell| cell.kind.cell()) {
                cells.push(Cell {
                    id,
                    header: cell.kind == Kind::Head,
                    populated_data: false,
                });
            }
        })?;
        for cell in cells.iter_mut().filter(|cell| !cell.header) {
            cell.populated_data = data.source_child_edges(ctx, cell.id)?.is_some();
        }
        // Chromium gives priority to a heading flanked by other headings. Otherwise
        // authored data in a neighboring cell or near either edge indicates a row label.
        let data_at_edge = cells
            .iter()
            .take(2)
            .chain(cells.iter().rev().take(2))
            .any(|cell| cell.populated_data);
        for (index, cell) in cells.iter().enumerate().filter(|(_, cell)| cell.header) {
            let neighbors = [cells[..index].last(), cells.get(index + 1)];
            let between_headers = neighbors
                .iter()
                .all(|cell| cell.is_some_and(|cell| cell.header));
            let beside_data = neighbors
                .into_iter()
                .flatten()
                .any(|cell| cell.populated_data);
            facts.get_mut(&cell.id).unwrap().row_header =
                !between_headers && (beside_data || data_at_edge);
        }
    }
    Ok(())
}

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
        infer_headers(ctx, live, data, &mut facts)?;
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
