//! Table membership and formatting facts follow committed native ancestry, cached by source changes.
use super::layout::{CellWidth, columns};
use crate::part_index::{Entries, Family as IndexFamily};
use gfx_ui::{build::BuildContext, ids::ElementId};
use std::collections::HashMap;
#[derive(Clone, Copy, PartialEq, Eq)]
#[doc(hidden)]
pub enum Kind {
    Table,
    Header,
    Body,
    Footer,
    Row,
    Head,
    Cell,
    Caption,
}
impl Kind {
    pub fn cell(self) -> bool {
        matches!(self, Self::Head | Self::Cell)
    }
}
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Scope {
    pub width: f32,
    pub height: f32,
    pub span: usize,
}
impl Default for Scope {
    fn default() -> Self {
        Self {
            width: 0.0,
            height: 0.0,
            span: 1,
        }
    }
}
#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Facts {
    pub width: Option<f32>,
    pub top: f32,
    pub bottom: f32,
    pub caption_space: f32,
    pub caption_bottom: f32,
    pub rows: usize,
    pub footer: bool,
    pub in_table: bool,
    pub order: usize,
}
pub(super) struct Family;
pub(super) type Part = crate::part_index::Part<Family>;
fn descendants(
    ctx: &BuildContext,
    live: &Entries<Family>,
    root: ElementId,
    target: Kind,
    out: &mut Vec<ElementId>,
) -> anyhow::Result<()> {
    for id in ctx.tree.node(root)?.child_ids() {
        let node = ctx.tree.node(id)?;
        if !node.is_visible() {
            continue;
        }
        if let Some(entry) = live.get(&id) {
            if entry.kind == Kind::Table {
                continue;
            }
            if entry.kind == target || (target == Kind::Cell && entry.kind.cell()) {
                out.push(id);
                continue;
            }
        }
        descendants(ctx, live, id, target, out)?;
    }
    Ok(())
}
fn group(
    ctx: &BuildContext,
    live: &Entries<Family>,
    id: ElementId,
) -> anyhow::Result<Option<ElementId>> {
    for n in ctx.tree.node(id)?.ancestors().skip(1) {
        if let Some(entry) = live.get(&n.id()) {
            if entry.kind == Kind::Table {
                break;
            }
            if matches!(entry.kind, Kind::Header | Kind::Body | Kind::Footer) {
                return Ok(Some(n.id()));
            }
        }
    }
    Ok(None)
}
impl IndexFamily for Family {
    const NAME: &'static str = "Table";
    type Kind = Kind;
    type Scope = Scope;
    type Facts = Facts;
    fn compute(
        ctx: &BuildContext,
        live: &Entries<Self>,
        _data: &crate::data::Reading,
    ) -> gfx_ui::errors::Result<HashMap<ElementId, Facts>> {
        let mut facts: HashMap<_, _> = live.keys().map(|&id| (id, Facts::default())).collect();
        for table in live.values().filter(|e| e.kind == Kind::Table) {
            let mut rows = vec![];
            descendants(ctx, live, table.id, Kind::Row, &mut rows)?;
            let mut groups = HashMap::new();
            for &row in &rows {
                groups.insert(row, group(ctx, live, row)?);
            }
            rows.sort_by_key(|id| {
                groups[id].map_or(1, |g| match live[&g].kind {
                    Kind::Header => 0,
                    Kind::Footer => 2,
                    _ => 1,
                })
            });
            let mut cells = vec![];
            let mut constraints = vec![];
            let mut count = 0;
            let mut borders = vec![0.0_f32; rows.len() + 1];
            for (i, &row) in rows.iter().enumerate() {
                let group = groups[&row];
                let footer = group.is_some_and(|g| live[&g].kind == Kind::Footer);
                let last = rows.get(i + 1).is_none_or(|next| groups[next] != group);
                borders[i + 1] = if last
                    && group.is_some_and(|g| matches!(live[&g].kind, Kind::Body | Kind::Footer))
                {
                    0.0
                } else {
                    1.0
                };
                if footer && (i == 0 || groups[&rows[i - 1]] != group) {
                    borders[i] = 1.0;
                }
                let mut row_cells = vec![];
                descendants(ctx, live, row, Kind::Cell, &mut row_cells)?;
                let mut column = 0;
                for cell in row_cells {
                    let scope = live[&cell].scope.get().unwrap_or_default();
                    let span = scope.span.clamp(1, 1000);
                    constraints.push(CellWidth {
                        column,
                        span,
                        intrinsic: scope.width,
                    });
                    cells.push((cell, column, span, i, footer));
                    column += span;
                }
                count = count.max(column);
                facts.get_mut(&row).unwrap().footer = footer;
                if let Some(group) = group {
                    facts.get_mut(&group).unwrap().in_table = true;
                    facts.get_mut(&group).unwrap().footer = footer;
                }
            }
            let available = table.scope.get().unwrap_or_default().width;
            let widths = columns(count, &constraints, available);
            let width = widths.iter().sum::<f32>().max(available);
            for (cell, column, span, row, footer) in cells {
                let f = facts.get_mut(&cell).unwrap();
                f.width = Some(widths[column..column + span].iter().sum());
                f.top = borders[row] * 0.5;
                f.bottom = borders[row + 1] * 0.5;
                f.footer = footer;
                f.in_table = true;
            }
            for (i, &row) in rows.iter().enumerate() {
                let f = facts.get_mut(&row).unwrap();
                f.bottom = borders[i + 1];
                f.in_table = true;
            }
            let mut captions = vec![];
            descendants(ctx, live, table.id, Kind::Caption, &mut captions)?;
            let caption_space = captions
                .iter()
                .map(|id| live[id].scope.get().unwrap_or_default().height + 16.0)
                .sum::<f32>();
            // Captions are ordered boxes outside the grid. Reserve every measured box,
            // then position each above its following captions rather than overlapping at zero.
            let mut following = 0.0;
            for id in captions.into_iter().rev() {
                let f = facts.get_mut(&id).unwrap();
                f.in_table = true;
                f.caption_bottom = following;
                following += live[&id].scope.get().unwrap_or_default().height + 16.0;
            }
            let f = facts.get_mut(&table.id).unwrap();
            f.width = Some(width);
            f.rows = rows.len();
            f.top = borders[0] * 0.5;
            f.bottom = borders[rows.len()] * 0.5;
            f.caption_space = caption_space;
            let mut order = 0;
            for &row in &rows {
                let id = groups[&row].unwrap_or(row);
                if facts[&id].order == 0 {
                    order += 1;
                    facts.get_mut(&id).unwrap().order = order;
                }
            }
        }
        Ok(facts)
    }
}
