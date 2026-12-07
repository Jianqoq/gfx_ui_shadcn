//! Automatic block sizing for rows, spans, and row groups.
use crate::table::TableBlockSizing;
use gfx_ui::lib::taffy::{ExpandedLengthPercentageAuto, LengthPercentageAuto};
use std::ops::Range;

#[derive(Clone, Copy, Default)]
pub(in crate::table) enum BlockLength {
    #[default]
    Auto,
    Pixels(f64),
    Percent(f64),
}

impl From<Option<LengthPercentageAuto>> for BlockLength {
    fn from(value: Option<LengthPercentageAuto>) -> Self {
        match value.map(LengthPercentageAuto::expand) {
            Some(ExpandedLengthPercentageAuto::Length(value)) => Self::Pixels(f64::from(value)),
            Some(ExpandedLengthPercentageAuto::Percent(value)) => Self::Percent(f64::from(value)),
            _ => Self::Auto,
        }
    }
}

impl BlockLength {
    fn resolve(self, basis: Option<f64>) -> Option<f64> {
        match self {
            Self::Auto => None,
            Self::Pixels(value) => Some(value),
            Self::Percent(value) => basis.map(|basis| basis * value),
        }
    }
}

#[derive(Clone, Copy, Default)]
pub(in crate::table) struct CellHeight {
    pub row: usize,
    pub span: usize,
    pub intrinsic: f32,
    pub requested: BlockLength,
}

pub(in crate::table) struct SectionHeight {
    pub rows: Range<usize>,
    pub requested: BlockLength,
    pub body: bool,
}

pub(in crate::table) struct GridHeight {
    pub sizing: TableBlockSizing,
    pub viewport: Option<f32>,
    pub outside_borders: f32,
}

pub(in crate::table) struct BlockLayout {
    pub rows: Vec<f32>,
    pub sections: Vec<f32>,
    pub grid: Option<f32>,
}

#[derive(Clone, Copy, Default)]
struct Track {
    height: f64,
    fixed: bool,
    percent: Option<f64>,
    body: bool,
}

impl Track {
    fn include(&mut self, requested: BlockLength) {
        match requested {
            BlockLength::Auto => {}
            BlockLength::Pixels(height) => {
                self.fixed = true;
                self.height = self.height.max(height);
            }
            BlockLength::Percent(fraction) => {
                self.percent = Some(self.percent.map_or(fraction, |old| old.max(fraction)));
            }
        }
    }
}

pub(in crate::table) fn block_layout(
    row_requests: &[BlockLength],
    cells: &[CellHeight],
    groups: &[SectionHeight],
    grid: Option<GridHeight>,
) -> BlockLayout {
    let mut rows = row_minima(row_requests, cells);
    let mut sections = Vec::new();
    let grid = grid.map(|grid| {
        let mut tracks = Vec::with_capacity(groups.len());
        for group in groups {
            let rows = &mut rows[group.rows.clone()];
            clamp_row_percentages(rows);
            let mut section = Track {
                height: total_height(rows),
                body: group.body,
                ..Track::default()
            };
            section.include(group.requested);
            grow_rows(rows, section.height);
            tracks.push(section);
        }

        let borders = f64::from(grid.outside_borders);
        let natural = total_height(&tracks) + borders;
        let basis = grid.viewport.map(f64::from);
        let minimum = BlockLength::from(Some(grid.sizing.min))
            .resolve(basis)
            .unwrap_or(0.0)
            .max(natural);
        let maximum = BlockLength::from(Some(grid.sizing.max))
            .resolve(basis)
            .unwrap_or(f64::INFINITY);
        let height = BlockLength::from(grid.sizing.height)
            .resolve(basis)
            .unwrap_or(natural)
            .min(maximum)
            .max(minimum);
        grow_sections(&mut tracks, height - borders);
        for (group, section) in groups.iter().zip(tracks) {
            grow_rows(&mut rows[group.rows.clone()], section.height);
            sections.push(section.height as f32);
        }
        height as f32
    });
    BlockLayout {
        rows: rows.into_iter().map(|row| row.height as f32).collect(),
        sections,
        grid,
    }
}

fn row_minima(requests: &[BlockLength], cells: &[CellHeight]) -> Vec<Track> {
    let mut rows: Vec<_> = requests
        .iter()
        .map(|&request| {
            let mut track = Track::default();
            track.include(request);
            track
        })
        .collect();
    for cell in cells.iter().filter(|cell| cell.span == 1) {
        let row = &mut rows[cell.row];
        row.height = row.height.max(f64::from(cell.intrinsic));
        row.include(cell.requested);
    }

    let mut spans: Vec<_> = cells
        .iter()
        .filter(|cell| cell.span > 1)
        .map(|cell| {
            let measured = f64::from(cell.intrinsic);
            (
                cell,
                cell.requested
                    .resolve(None)
                    .unwrap_or(measured)
                    .max(measured),
            )
        })
        .collect();
    let mut origins = vec![false; rows.len()];
    for (cell, _) in &spans {
        origins[cell.row] = true;
    }
    // Nested row spans contribute before the ranges enclosing them.
    spans.sort_by(|(a, a_size), (b, b_size)| {
        (a.row + a.span, std::cmp::Reverse(a.row))
            .cmp(&(b.row + b.span, std::cmp::Reverse(b.row)))
            .then_with(|| b_size.total_cmp(a_size))
    });
    for (cell, minimum) in spans {
        let end = cell.row + cell.span;
        let covered = &mut rows[cell.row..end];
        let total = total_height(covered);
        let extra = minimum - total;
        if extra <= 0.0 {
            continue;
        }
        let inner_origins = &origins[cell.row + 1..end];
        let recipients = inner_origins.iter().filter(|&&origin| origin).count();
        if recipients > 0 {
            let share = extra / recipients as f64;
            for (row, &origin) in covered[1..].iter_mut().zip(inner_origins) {
                if origin {
                    row.height += share;
                }
            }
        } else if total == 0.0 {
            covered[cell.span - 1].height = minimum;
        } else {
            let flexible = |row: &Track| !row.fixed && row.height > 0.0;
            let has_flexible = covered.iter().any(flexible);
            grow_selected(covered, extra, |row| !has_flexible || flexible(row));
        }
    }
    rows
}

fn clamp_row_percentages(rows: &mut [Track]) {
    let mut remaining = 1.0;
    for row in rows {
        if let Some(fraction) = &mut row.percent {
            *fraction = fraction.min(remaining);
            remaining -= *fraction;
        }
    }
}

fn grow_rows(rows: &mut [Track], target: f64) {
    let extra = grow_percentages(rows, target);
    if extra <= 0.0 || rows.is_empty() {
        return;
    }
    let auto = |row: &Track| row.percent.is_none() && !row.fixed;
    let flexible = |row: &Track| row.height > 0.0 && auto(row);
    if rows.iter().any(flexible) {
        grow_selected(rows, extra, flexible);
    } else if rows.iter().any(|row| row.height == 0.0) {
        let has_auto_empty = rows.iter().any(|row| row.height == 0.0 && auto(row));
        grow_selected(rows, extra, |row| {
            row.height == 0.0 && (!has_auto_empty || auto(row))
        });
    } else {
        grow_selected(rows, extra, |_| true);
    }
}

fn grow_sections(sections: &mut [Track], target: f64) {
    let extra = grow_percentages(sections, target);
    if extra <= 0.0 || sections.is_empty() {
        return;
    }
    let has_body = sections.iter().any(|section| section.body);
    let eligible = |section: &Track| !has_body || section.body;
    let auto = |section: &Track| eligible(section) && section.percent.is_none() && !section.fixed;
    let fixed = |section: &Track| eligible(section) && section.percent.is_none();
    if sections.iter().any(auto) {
        grow_selected(sections, extra, auto);
    } else if sections.iter().any(fixed) {
        grow_selected(sections, extra, fixed);
    } else {
        grow_selected(sections, extra, eligible);
    }
}

fn grow_percentages(tracks: &mut [Track], target: f64) -> f64 {
    let extra = target - total_height(tracks);
    if extra <= 0.0 {
        return 0.0;
    }
    let deficit = |track: &Track| {
        track
            .percent
            .map_or(0.0, |percent| (target * percent - track.height).max(0.0))
    };
    let total: f64 = tracks.iter().map(deficit).sum();
    if total == 0.0 {
        return extra;
    }
    let assigned = extra.min(total);
    let share = assigned / total;
    for track in tracks {
        track.height += deficit(track) * share;
    }
    extra - assigned
}

fn grow_selected(tracks: &mut [Track], extra: f64, select: impl Fn(&Track) -> bool) {
    let eligible = tracks.iter().filter(|track| select(track));
    let count = eligible.clone().count();
    let total: f64 = eligible.map(|track| track.height).sum();
    for track in tracks.iter_mut().filter(|track| select(track)) {
        let fraction = if total > 0.0 {
            track.height / total
        } else {
            1.0 / count as f64
        };
        track.height += extra * fraction;
    }
}

fn total_height(tracks: &[Track]) -> f64 {
    tracks.iter().map(|track| track.height).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn definite_grid(height: f32, outside_borders: f32) -> GridHeight {
        GridHeight {
            sizing: TableBlockSizing::new(
                Some(LengthPercentageAuto::length(height)),
                LengthPercentageAuto::auto(),
                LengthPercentageAuto::auto(),
            )
            .unwrap(),
            viewport: None,
            outside_borders,
        }
    }

    #[test]
    fn grid_surplus_prefers_the_automatic_body_over_fixed_and_specialized_groups() {
        let cells: [_; 3] = std::array::from_fn(|row| CellHeight {
            row,
            span: 1,
            intrinsic: 36.5,
            ..Default::default()
        });
        let groups = [
            SectionHeight {
                rows: 0..1,
                requested: BlockLength::Auto,
                body: false,
            },
            SectionHeight {
                rows: 1..2,
                requested: BlockLength::Pixels(90.0),
                body: true,
            },
            SectionHeight {
                rows: 2..3,
                requested: BlockLength::Auto,
                body: true,
            },
        ];
        let layout = block_layout(
            &[BlockLength::Auto; 3],
            &cells,
            &groups,
            Some(definite_grid(300.0, 0.5)),
        );
        assert_eq!(layout.sections, [36.5, 90.0, 173.0]);
        assert_eq!(layout.rows, layout.sections);
    }

    #[test]
    fn an_empty_section_can_own_grid_height_without_inventing_rows() {
        let groups = [
            SectionHeight {
                rows: 0..0,
                requested: BlockLength::Pixels(80.0),
                body: true,
            },
            SectionHeight {
                rows: 0..1,
                requested: BlockLength::Auto,
                body: true,
            },
        ];
        let cells = [CellHeight {
            row: 0,
            span: 1,
            intrinsic: 36.0,
            requested: BlockLength::Auto,
        }];
        let layout = block_layout(
            &[BlockLength::Auto],
            &cells,
            &groups,
            Some(definite_grid(220.0, 0.0)),
        );
        assert_eq!(layout.sections, [80.0, 140.0]);
        assert_eq!(layout.rows, [140.0]);
        assert_eq!(layout.grid, Some(220.0));
    }
}
