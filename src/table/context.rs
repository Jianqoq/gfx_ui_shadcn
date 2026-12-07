//! Table membership and formatting facts follow committed native ancestry, cached by source changes.
use super::layout::{CellHeight, CellWidth, columns, rows as row_heights};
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
    pub row_span: usize,
}
impl Default for Scope {
    fn default() -> Self {
        Self {
            width: 0.0,
            height: 0.0,
            span: 1,
            row_span: 1,
        }
    }
}
#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Facts {
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub left: Option<f32>,
    pub top: f32,
    pub bottom: f32,
    pub rule: f32,
    pub caption_space: f32,
    pub caption_bottom: f32,
    pub rows: usize,
    pub footer: bool,
    pub in_table: bool,
    pub order: usize,
}

struct Placement {
    id: ElementId,
    columns: std::ops::Range<usize>,
    rows: std::ops::Range<usize>,
    footer: bool,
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
            let mut occupied_until = Vec::<usize>::new();
            let mut managed_rows = vec![false; rows.len()];
            let mut group_start = 0;
            let mut group_end = 0;
            for (i, &row) in rows.iter().enumerate() {
                let group = groups[&row];
                let footer = group.is_some_and(|g| live[&g].kind == Kind::Footer);
                if i == group_end {
                    group_start = i;
                    group_end += rows[i..]
                        .iter()
                        .take_while(|&&row| groups[&row] == group)
                        .count();
                }
                let last = i + 1 == group_end;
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
                    while occupied_until.get(column).is_some_and(|&end| end > i) {
                        column += 1;
                    }
                    let stop = if scope.row_span == 0 {
                        group_end
                    } else {
                        i + scope.row_span.min(group_end - i)
                    };
                    let end_column = column + span;
                    if stop > i + 1 {
                        if end_column > occupied_until.len() {
                            occupied_until.resize(end_column, 0);
                        }
                        for occupied in &mut occupied_until[column..end_column] {
                            *occupied = (*occupied).max(stop);
                        }
                        if !managed_rows[i] {
                            managed_rows[group_start..group_end].fill(true);
                        }
                    }
                    constraints.push(CellWidth {
                        column,
                        span,
                        intrinsic: scope.width,
                    });
                    cells.push(Placement {
                        id: cell,
                        columns: column..end_column,
                        rows: i..stop,
                        footer,
                    });
                    column = end_column;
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
            let column_edges = edges(&widths);
            let width = column_edges[count].max(available);
            let heights = managed_rows.iter().any(|&managed| managed).then(|| {
                let constraints: Vec<_> = cells
                    .iter()
                    .filter(|cell| managed_rows[cell.rows.start])
                    .map(|cell| {
                        let entry = &live[&cell.id];
                        let borders = (borders[cell.rows.start] + borders[cell.rows.end]) * 0.5;
                        let intrinsic = entry.scope.get().unwrap_or_default().height + borders;
                        CellHeight {
                            row: cell.rows.start,
                            span: cell.rows.len(),
                            intrinsic: if entry.kind == Kind::Head {
                                intrinsic.max(40.0)
                            } else {
                                intrinsic
                            },
                        }
                    })
                    .collect();
                row_heights(rows.len(), &constraints)
            });
            let row_edges = heights.as_deref().map(edges);
            for cell in cells {
                let f = facts.get_mut(&cell.id).unwrap();
                let left = column_edges[cell.columns.start];
                f.width = Some(column_edges[cell.columns.end] - left);
                f.top = borders[cell.rows.start] * 0.5;
                f.bottom = borders[cell.rows.end] * 0.5;
                f.footer = cell.footer;
                f.in_table = true;
                if managed_rows[cell.rows.start]
                    && let Some(edges) = &row_edges
                {
                    f.left = Some(left);
                    f.height = Some(edges[cell.rows.end] - edges[cell.rows.start]);
                    f.rule = borders[cell.rows.end];
                }
            }
            for (i, &row) in rows.iter().enumerate() {
                let f = facts.get_mut(&row).unwrap();
                f.bottom = borders[i + 1];
                if managed_rows[i]
                    && let Some(heights) = &heights
                {
                    f.height = Some(heights[i]);
                } else {
                    f.rule = f.bottom;
                }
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

fn edges(lengths: &[f32]) -> Vec<f32> {
    std::iter::once(0.0)
        .chain(lengths.iter().scan(0.0, |sum, value| {
            *sum += value;
            Some(*sum)
        }))
        .collect()
}
