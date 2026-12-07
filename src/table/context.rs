//! Table membership and formatting facts follow committed native ancestry, cached by source changes.
use super::layout::{
    BlockLength, CellHeight, CellWidth, DeclaredColumn, GridHeight, SectionHeight, block_layout,
    columns,
};
use super::{TableBlockSizing, TableColumnVisibility, TableInlineSizing};
use crate::{
    layout_direction::LayoutDirection,
    part_index::{Entries, Family as IndexFamily},
};
use gfx_ui::{
    Color,
    build::BuildContext,
    ids::ElementId,
    lib::taffy::ExpandedLengthPercentageAuto,
    semantics::{SemanticTablePart, TableCellPosition},
};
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
    Column,
    ColumnGroup,
}
impl Kind {
    pub fn cell(self) -> bool {
        matches!(self, Self::Head | Self::Cell)
    }

    pub fn column(self) -> bool {
        matches!(self, Self::Column | Self::ColumnGroup)
    }

    fn row_group(self) -> bool {
        matches!(self, Self::Header | Self::Body | Self::Footer)
    }
}
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Scope {
    pub width: f32,
    pub min_content: Option<f32>,
    pub resolved_width: f32,
    pub height: f32,
    pub span: usize,
    pub row_span: usize,
    pub rule_color: Option<Color>,
    pub direction: LayoutDirection,
    pub inline_sizing: TableInlineSizing,
    pub inline_insets: f32,
    pub block_sizing: TableBlockSizing,
    pub block_basis: Option<f32>,
    pub percentage_inline_children: bool,
    pub percentage_block_children: bool,
    pub block_flow: bool,
    pub mixed_flow: bool,
    pub content_wrapping: bool,
    pub column_hidden: bool,
    pub column_visibility: TableColumnVisibility,
}
impl Default for Scope {
    fn default() -> Self {
        Self {
            width: 0.0,
            min_content: None,
            resolved_width: 0.0,
            height: 0.0,
            span: 1,
            row_span: 1,
            rule_color: None,
            direction: LayoutDirection::Ltr,
            inline_sizing: TableInlineSizing::default(),
            inline_insets: 0.0,
            block_sizing: TableBlockSizing::default(),
            block_basis: None,
            percentage_inline_children: false,
            percentage_block_children: false,
            block_flow: false,
            mixed_flow: false,
            content_wrapping: false,
            column_hidden: false,
            column_visibility: TableColumnVisibility::default(),
        }
    }
}
impl Scope {
    pub fn uses_allocated_inline_width(self, in_table: bool) -> bool {
        self.content_wrapping || (in_table && (self.block_flow || self.percentage_inline_children))
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Facts {
    pub width: Option<f32>,
    pub expanded_width: Option<f32>,
    pub fully_collapsed: bool,
    pub column_paint_owners: [Option<ElementId>; 2],
    pub column_paint_span: Option<[f32; 2]>,
    pub has_column_declarations: bool,
    pub height: Option<f32>,
    pub left: Option<f32>,
    pub top: f32,
    pub bottom: f32,
    pub rule: f32,
    pub captioned: bool,
    pub column_collapse: bool,
    pub rows: usize,
    pub footer: bool,
    pub in_table: bool,
    pub absolute_cells: bool,
    pub resolve_content_block_percentages: bool,
    pub order: i32,
    pub direction: LayoutDirection,
    pub table_part: Option<SemanticTablePart>,
}

struct Placement {
    id: ElementId,
    columns: std::ops::Range<usize>,
    rows: std::ops::Range<usize>,
    footer: bool,
}
pub(super) struct Family;
pub(super) type Part = crate::part_index::Part<Family>;
pub(super) const CAPTION_MARGIN_TOP: f32 = 16.0;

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
            if entry.kind.column() {
                continue;
            }
        }
        collect_parts(ctx, live, id, matches, out)?;
    }
    Ok(())
}

fn declared_columns(
    ctx: &BuildContext,
    live: &Entries<Family>,
    table: ElementId,
) -> anyhow::Result<Vec<DeclaredColumn>> {
    let mut parts = Vec::new();
    // Transparent native wrappers may contain declarations. Other table parts are boundaries.
    collect_parts(ctx, live, table, |_| true, &mut parts)?;
    let mut declarations = Vec::new();
    let mut children = Vec::new();
    let visible = |id: &ElementId| {
        let entry = &live[id];
        entry.kind.column() && !entry.scope.get().unwrap_or_default().column_hidden
    };
    for id in parts.into_iter().filter(visible) {
        let entry = &live[&id];
        let group = entry.scope.get().unwrap_or_default();
        let collapsed = group.column_visibility.is_collapsed(false);
        if entry.kind == Kind::ColumnGroup {
            collect_parts(ctx, live, id, |_| true, &mut children)?;
            children.retain(|id| live[id].kind == Kind::Column && visible(id));
        }
        if children.is_empty() {
            declarations.extend(std::iter::repeat_n(
                DeclaredColumn {
                    sizing: group.inline_sizing,
                    collapsed,
                    paint_owners: if entry.kind == Kind::ColumnGroup {
                        [Some(id), None]
                    } else {
                        [None, Some(id)]
                    },
                },
                group.span,
            ));
            continue;
        }
        // A pixel width on the group is the default for columns without a preferred width.
        // Chromium applies the group's percentage only to its implicit columns.
        let fallback = group
            .inline_sizing
            .width
            .filter(|width| matches!(width.expand(), ExpandedLengthPercentageAuto::Length(_)));
        for child in children.drain(..) {
            let scope = live[&child].scope.get().unwrap_or_default();
            let mut sizing = scope.inline_sizing;
            if sizing.width.is_none_or(|width| width.is_auto()) {
                sizing.width = fallback;
            }
            declarations.extend(std::iter::repeat_n(
                DeclaredColumn {
                    sizing,
                    collapsed: scope.column_visibility.is_collapsed(collapsed),
                    paint_owners: [Some(id), Some(child)],
                },
                scope.span,
            ));
        }
    }
    Ok(declarations)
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
            let scope = table.scope.get().unwrap_or_default();
            let mut captions = vec![];
            collect_parts(
                ctx,
                live,
                table.id,
                |kind| kind == Kind::Caption,
                &mut captions,
            )?;
            let captioned = !captions.is_empty();
            let table_allows_content_percentages = !matches!(
                BlockLength::from(scope.block_sizing.height),
                BlockLength::Auto
            );
            let mut explicit_block = scope.block_sizing != TableBlockSizing::default();
            let groups = row_groups(ctx, live, table.id)?;
            let rows: Vec<_> = groups
                .iter()
                .flat_map(|group| group.rows.iter().copied())
                .collect();
            let mut cells = vec![];
            let mut constraints = vec![];
            let declared = declared_columns(ctx, live, table.id)?;
            let mut count = declared.len();
            let mut borders = vec![0.0_f32; rows.len() + 1];
            let mut occupied_until = Vec::<usize>::new();
            let mut managed_rows = vec![false; rows.len()];
            let mut row_requests = Vec::with_capacity(rows.len());
            let mut section_ids = Vec::with_capacity(groups.len());
            let mut section_requests = Vec::with_capacity(groups.len());
            let mut group_start = 0;
            for group in groups {
                let kind = group.section.map(|id| live[&id].kind);
                let footer = kind == Some(Kind::Footer);
                let group_end = group_start + group.rows.len();
                let mut section_height = None;
                if let Some(id) = group.section {
                    section_height = live[&id]
                        .scope
                        .get()
                        .unwrap_or_default()
                        .block_sizing
                        .height;
                    let f = facts.get_mut(&id).unwrap();
                    f.order = group.order;
                    f.in_table = true;
                    f.captioned = captioned;
                    f.footer = footer;
                    if footer && !group.rows.is_empty() {
                        borders[group_start] = 1.0;
                        if group_start == 0 {
                            // An exterior footer rule has no preceding row to paint it.
                            f.rule = 1.0;
                        }
                    }
                }
                explicit_block |= section_height.is_some();
                section_ids.push(group.section);
                section_requests.push(SectionHeight {
                    rows: group_start..group_end,
                    requested: section_height.into(),
                    body: group.order == 0,
                });
                for (index, row) in group.rows.into_iter().enumerate() {
                    let height = live[&row]
                        .scope
                        .get()
                        .unwrap_or_default()
                        .block_sizing
                        .height;
                    explicit_block |= height.is_some();
                    row_requests.push(height.into());
                    let i = group_start + index;
                    let last = i + 1 == group_end;
                    borders[i + 1] = if last && matches!(kind, Some(Kind::Body | Kind::Footer)) {
                        0.0
                    } else {
                        1.0
                    };
                    let f = facts.get_mut(&row).unwrap();
                    f.footer = footer;
                    f.captioned = captioned && group.section.is_none();
                    let mut row_cells = vec![];
                    collect_parts(ctx, live, row, Kind::cell, &mut row_cells)?;
                    let mut column = 0;
                    for cell in row_cells {
                        let entry = &live[&cell];
                        let scope = entry.scope.get().unwrap_or_default();
                        let cell_height = scope.block_sizing.height;
                        let cell_allows_content_percentages =
                            matches!(BlockLength::from(cell_height), BlockLength::Pixels(_))
                                || (entry.kind == Kind::Head && cell_height.is_none());
                        let resolve_content_block_percentages = scope.percentage_block_children
                            && (table_allows_content_percentages
                                || cell_allows_content_percentages);
                        facts
                            .get_mut(&cell)
                            .unwrap()
                            .resolve_content_block_percentages = resolve_content_block_percentages;
                        explicit_block |= scope.block_sizing.height.is_some();
                        explicit_block |= resolve_content_block_percentages;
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
                            min_content: scope.min_content.unwrap_or(scope.width),
                            max_content: scope.width,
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
            let column_collapse = declared.iter().any(|track| track.collapsed);
            let caption_minimum = scope.resolved_width;
            let layout = columns(
                count,
                &constraints,
                &declared,
                scope.width,
                scope.inline_sizing,
                if captioned { caption_minimum } else { 0.0 },
            );
            let expanded_edges = edges(layout.widths.iter().copied());
            let collapsed_edges = column_collapse.then(|| {
                edges(layout.widths.iter().enumerate().map(|(i, &width)| {
                    if declared.get(i).is_some_and(|track| track.collapsed) {
                        0.0
                    } else {
                        width
                    }
                }))
            });
            let column_edges = collapsed_edges.as_deref().unwrap_or(&expanded_edges);
            let width = column_edges[count].max(if column_collapse {
                caption_minimum
            } else {
                layout.column_budget
            });
            // The owning column or group defines the background's positioning area.
            // A spanning cell uses these edges from its originating logical column.
            for (index, track) in declared.iter().enumerate() {
                let start = column_edges[index];
                let end = column_edges[index + 1];
                let (left, right) = match scope.direction {
                    LayoutDirection::Ltr => (start, end),
                    LayoutDirection::Rtl => (width - end, width - start),
                };
                for owner in track.paint_owners.into_iter().flatten() {
                    let span = &mut facts.get_mut(&owner).unwrap().column_paint_span;
                    let bounds = span.get_or_insert([left, right]);
                    bounds[0] = bounds[0].min(left);
                    bounds[1] = bounds[1].max(right);
                }
            }
            // Collapsed tracks still take part in the original row-height computation.
            let measure_all_rows = explicit_block || column_collapse;
            let heights =
                (measure_all_rows || managed_rows.iter().any(|&managed| managed)).then(|| {
                    let constraints: Vec<_> = cells
                        .iter()
                        .filter(|cell| measure_all_rows || managed_rows[cell.rows.start])
                        .map(|cell| {
                            let entry = &live[&cell.id];
                            let borders = (borders[cell.rows.start] + borders[cell.rows.end]) * 0.5;
                            let cell_scope = entry.scope.get().unwrap_or_default();
                            let height = cell_scope.block_sizing.height;
                            let requested = if entry.kind == Kind::Head && height.is_none() {
                                BlockLength::Pixels(40.0)
                            } else {
                                height.into()
                            };
                            CellHeight {
                                row: cell.rows.start,
                                span: cell.rows.len(),
                                intrinsic: cell_scope.height + borders,
                                requested,
                            }
                        })
                        .collect();
                    block_layout(
                        &row_requests,
                        &constraints,
                        &section_requests,
                        explicit_block.then_some(GridHeight {
                            sizing: scope.block_sizing,
                            viewport: scope.block_basis,
                            outside_borders: (borders[0] + borders[rows.len()]) * 0.5,
                        }),
                    )
                });
            let row_edges = heights
                .as_ref()
                .map(|layout| edges(layout.rows.iter().copied()));
            for cell in cells {
                let f = facts.get_mut(&cell.id).unwrap();
                f.table_part = Some(SemanticTablePart::Cell(TableCellPosition {
                    row: cell.rows.start,
                    column: cell.columns.start,
                    row_span: cell.rows.len(),
                    column_span: cell.columns.len(),
                }));
                let start = column_edges[cell.columns.start];
                let end = column_edges[cell.columns.end];
                f.width = Some(end - start);
                if let Some(track) = declared.get(cell.columns.start) {
                    f.column_paint_owners = track.paint_owners;
                }
                let declared_tracks = &declared
                    [cell.columns.start.min(declared.len())..cell.columns.end.min(declared.len())];
                if declared_tracks.iter().any(|track| track.collapsed) {
                    f.expanded_width =
                        Some(expanded_edges[cell.columns.end] - expanded_edges[cell.columns.start]);
                    f.fully_collapsed = declared_tracks.len() == cell.columns.len()
                        && declared_tracks.iter().all(|track| track.collapsed);
                }
                f.direction = scope.direction;
                f.top = borders[cell.rows.start] * 0.5;
                f.bottom = borders[cell.rows.end] * 0.5;
                f.footer = cell.footer;
                f.in_table = true;
                let spanning_group = managed_rows[cell.rows.start];
                if (measure_all_rows || spanning_group)
                    && let Some(edges) = &row_edges
                {
                    f.height = Some(edges[cell.rows.end] - edges[cell.rows.start]);
                }
                if spanning_group {
                    // Span cells are absolute but address the same logical tracks as flow cells.
                    f.left = Some(match scope.direction {
                        LayoutDirection::Ltr => start,
                        LayoutDirection::Rtl => width - end,
                    });
                    f.rule = borders[cell.rows.end];
                }
            }
            for (i, &row) in rows.iter().enumerate() {
                let f = facts.get_mut(&row).unwrap();
                f.table_part = Some(SemanticTablePart::Row(i));
                f.bottom = borders[i + 1];
                f.direction = scope.direction;
                f.absolute_cells = managed_rows[i];
                if (measure_all_rows || managed_rows[i])
                    && let Some(heights) = &heights
                {
                    f.height = Some(heights.rows[i]);
                }
                if !managed_rows[i] {
                    f.rule = f.bottom;
                }
                f.in_table = true;
            }
            if let Some(heights) = &heights {
                for (id, &height) in section_ids.into_iter().zip(&heights.sections) {
                    if let Some(id) = id {
                        facts.get_mut(&id).unwrap().height = Some(height);
                    }
                }
            }
            let bottom = borders[rows.len()] * 0.5;
            let caption_space = captions
                .iter()
                .map(|id| live[id].scope.get().unwrap_or_default().height + CAPTION_MARGIN_TOP)
                .sum::<f32>();
            for (index, id) in captions.into_iter().enumerate() {
                let f = facts.get_mut(&id).unwrap();
                f.in_table = true;
                f.direction = scope.direction;
                // Keep the exterior half rule before the first caption, outside the rows.
                f.top = if index == 0 { bottom } else { 0.0 };
            }
            let f = facts.get_mut(&table.id).unwrap();
            f.width = Some(if column_collapse {
                width
            } else {
                layout.column_budget
            });
            f.column_collapse = column_collapse;
            f.has_column_declarations = !declared.is_empty();
            f.height = heights
                .and_then(|layout| layout.grid)
                .map(|height| height + caption_space);
            f.rows = rows.len();
            f.table_part = Some(SemanticTablePart::Table {
                rows: f.rows,
                columns: count,
            });
            f.top = borders[0] * 0.5;
            f.bottom = if captioned { 0.0 } else { bottom };
            f.captioned = captioned;
        }
        Ok(facts)
    }
}

fn edges(lengths: impl Iterator<Item = f32>) -> Vec<f32> {
    std::iter::once(0.0)
        .chain(lengths.scan(0.0, |sum, value| {
            *sum += value;
            Some(*sum)
        }))
        .collect()
}
