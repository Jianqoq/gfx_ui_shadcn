//! Table membership and formatting facts follow committed native ancestry, cached by source changes.
use super::TableInlineSizing;
use super::layout::{CellHeight, CellWidth, columns, rows as row_heights};
use crate::{
    layout_direction::LayoutDirection,
    part_index::{Entries, Family as IndexFamily},
};
use gfx_ui::{Color, build::BuildContext, ids::ElementId};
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

    fn row_group(self) -> bool {
        matches!(self, Self::Header | Self::Body | Self::Footer)
    }
}
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Scope {
    pub width: f32,
    pub height: f32,
    pub span: usize,
    pub row_span: usize,
    pub rule_color: Option<Color>,
    pub direction: LayoutDirection,
    pub inline_sizing: TableInlineSizing,
    pub inline_insets: f32,
}
impl Default for Scope {
    fn default() -> Self {
        Self {
            width: 0.0,
            height: 0.0,
            span: 1,
            row_span: 1,
            rule_color: None,
            direction: LayoutDirection::Ltr,
            inline_sizing: TableInlineSizing::default(),
            inline_insets: 0.0,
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
    pub order: i32,
    pub direction: LayoutDirection,
}

struct Placement {
    id: ElementId,
    columns: std::ops::Range<usize>,
    rows: std::ops::Range<usize>,
    footer: bool,
}
pub(super) struct Family;
pub(super) type Part = crate::part_index::Part<Family>;

fn collect_parts(
    ctx: &BuildContext,
    live: &Entries<Family>,
    root: ElementId,
    matches: impl Fn(Kind) -> bool + Copy,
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
            if matches(entry.kind) {
                out.push(id);
                continue;
            }
        }
        collect_parts(ctx, live, id, matches, out)?;
    }
    Ok(())
}

#[derive(Default)]
struct RowGroup {
    section: Option<ElementId>,
    rows: Vec<ElementId>,
    order: i32,
}

fn row_groups(
    ctx: &BuildContext,
    live: &Entries<Family>,
    table: ElementId,
) -> anyhow::Result<Vec<RowGroup>> {
    let mut parts = Vec::new();
    collect_parts(
        ctx,
        live,
        table,
        |kind| kind.row_group() || matches!(kind, Kind::Row | Kind::Caption),
        &mut parts,
    )?;
    let mut body = Vec::new();
    let mut header = None;
    let mut footer = None;
    let mut bare = RowGroup::default();
    for id in parts {
        let kind = live[&id].kind;
        if kind == Kind::Row {
            bare.rows.push(id);
            continue;
        }
        if !bare.rows.is_empty() {
            body.push(std::mem::take(&mut bare));
        }
        if kind == Kind::Caption {
            continue;
        }
        let mut group = RowGroup {
            section: Some(id),
            ..RowGroup::default()
        };
        collect_parts(ctx, live, id, |kind| kind == Kind::Row, &mut group.rows)?;
        // CSS gives each specialized position to the first visible section in source order.
        // Even an empty section keeps that position and separates neighboring bare row runs.
        match kind {
            Kind::Header if header.is_none() => {
                group.order = -1;
                header = Some(group);
            }
            Kind::Footer if footer.is_none() => {
                group.order = 1;
                footer = Some(group);
            }
            _ => body.push(group),
        }
    }
    if !bare.rows.is_empty() {
        body.push(bare);
    }
    Ok(header.into_iter().chain(body).chain(footer).collect())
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
            let groups = row_groups(ctx, live, table.id)?;
            let rows: Vec<_> = groups
                .iter()
                .flat_map(|group| group.rows.iter().copied())
                .collect();
            let mut cells = vec![];
            let mut constraints = vec![];
            let mut count = 0;
            let mut borders = vec![0.0_f32; rows.len() + 1];
            let mut occupied_until = Vec::<usize>::new();
            let mut managed_rows = vec![false; rows.len()];
            let mut group_start = 0;
            for group in groups {
                let kind = group.section.map(|id| live[&id].kind);
                let footer = kind == Some(Kind::Footer);
                let group_end = group_start + group.rows.len();
                if let Some(id) = group.section {
                    let f = facts.get_mut(&id).unwrap();
                    f.order = group.order;
                    f.in_table = true;
                    f.footer = footer;
                    if footer && !group.rows.is_empty() {
                        borders[group_start] = 1.0;
                        if group_start == 0 {
                            // An exterior footer rule has no preceding row to paint it.
                            f.rule = 1.0;
                        }
                    }
                }
                for (index, row) in group.rows.into_iter().enumerate() {
                    let i = group_start + index;
                    let last = i + 1 == group_end;
                    borders[i + 1] = if last && matches!(kind, Some(Kind::Body | Kind::Footer)) {
                        0.0
                    } else {
                        1.0
                    };
                    let f = facts.get_mut(&row).unwrap();
                    f.footer = footer;
                    let mut row_cells = vec![];
                    collect_parts(ctx, live, row, Kind::cell, &mut row_cells)?;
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
                            insets: scope.inline_insets,
                            sizing: scope.inline_sizing,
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
                }
                group_start = group_end;
            }
            let scope = table.scope.get().unwrap_or_default();
            let layout = columns(count, &constraints, scope.width, scope.inline_sizing);
            let column_edges = edges(&layout.widths);
            let width = column_edges[count].max(layout.width);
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
                let start = column_edges[cell.columns.start];
                let end = column_edges[cell.columns.end];
                f.width = Some(end - start);
                f.direction = scope.direction;
                f.top = borders[cell.rows.start] * 0.5;
                f.bottom = borders[cell.rows.end] * 0.5;
                f.footer = cell.footer;
                f.in_table = true;
                if managed_rows[cell.rows.start]
                    && let Some(edges) = &row_edges
                {
                    // Span cells are absolute but address the same logical tracks as flow cells.
                    f.left = Some(match scope.direction {
                        LayoutDirection::Ltr => start,
                        LayoutDirection::Rtl => width - end,
                    });
                    f.height = Some(edges[cell.rows.end] - edges[cell.rows.start]);
                    f.rule = borders[cell.rows.end];
                }
            }
            for (i, &row) in rows.iter().enumerate() {
                let f = facts.get_mut(&row).unwrap();
                f.bottom = borders[i + 1];
                f.direction = scope.direction;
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
            collect_parts(
                ctx,
                live,
                table.id,
                |kind| kind == Kind::Caption,
                &mut captions,
            )?;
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
