//! Automatic inline table sizing. Cells supply intrinsic measures and independent declarations.
use crate::table::TableInlineSizing;
use gfx_ui::lib::taffy::{ExpandedLengthPercentageAuto, LengthPercentageAuto};

#[derive(Clone, Copy, Debug)]
pub(in crate::table) struct CellWidth {
    pub column: usize,
    pub span: usize,
    pub min_content: f32,
    pub max_content: f32,
    pub insets: f32,
    pub sizing: TableInlineSizing,
}

#[derive(Clone, Copy)]
pub(in crate::table) struct DeclaredColumn {
    pub sizing: TableInlineSizing,
    pub collapsed: bool,
    pub paint_owners: [Option<gfx_ui::ids::ElementId>; 2],
}

pub(in crate::table) struct ColumnLayout {
    pub widths: Vec<f32>,
    pub column_budget: f32,
}

#[derive(Clone, Copy, Default)]
struct Measure {
    minimum: f64,
    preferred: f64,
    fraction: Option<f64>,
    specified: bool,
}

// The order is the order of the bounded CSS Tables sizing guesses.
#[derive(Clone, Copy, PartialEq)]
enum WidthKind {
    Percentage,
    Specified,
    Automatic,
}

impl Measure {
    fn from_column(sizing: TableInlineSizing) -> Self {
        let minimum = pixels(sizing.min).unwrap_or(0.0);
        let explicit = sizing.width.and_then(pixels);
        // A declared width is a preferred size. An undersized grid can still reach
        // its cell minima. Chromium does not use max-width on column boxes.
        Self {
            minimum,
            preferred: explicit.unwrap_or(minimum).max(minimum),
            fraction: sizing.width.and_then(percentage),
            specified: explicit.is_some(),
        }
    }

    fn from_cell(cell: &CellWidth) -> Self {
        let insets = f64::from(cell.insets);
        let lower = pixels(cell.sizing.min).unwrap_or(0.0).max(insets);
        let upper = pixels(cell.sizing.max).unwrap_or(f64::INFINITY).max(lower);
        let minimum = f64::from(cell.min_content).clamp(lower, upper);
        let explicit = cell.sizing.width.and_then(pixels);
        let preferred = explicit
            .unwrap_or(f64::from(cell.max_content))
            .clamp(minimum, upper);
        let fraction = cell
            .sizing
            .width
            .and_then(percentage)
            .map(|fraction| fraction.min(percentage(cell.sizing.max).unwrap_or(f64::INFINITY)));
        Self {
            minimum,
            preferred,
            fraction,
            specified: explicit.is_some(),
        }
    }

    fn merge(&mut self, cell: Self) {
        self.minimum = self.minimum.max(cell.minimum);
        self.preferred = self.preferred.max(cell.preferred);
        self.fraction = match (self.fraction, cell.fraction) {
            (Some(a), Some(b)) => Some(a.max(b)),
            (a, b) => a.or(b),
        };
        self.specified |= cell.specified;
    }

    fn kind(self) -> WidthKind {
        if self.fraction.is_some() {
            WidthKind::Percentage
        } else if self.specified {
            WidthKind::Specified
        } else {
            WidthKind::Automatic
        }
    }

    fn desired(self, table: f64) -> f64 {
        self.fraction
            .map_or(self.preferred, |fraction| table * fraction)
            .max(self.minimum)
    }
}

pub(in crate::table) fn columns(
    count: usize,
    cells: &[CellWidth],
    declared: &[DeclaredColumn],
    viewport: f32,
    sizing: TableInlineSizing,
    resolved_width: f32,
) -> ColumnLayout {
    let mut tracks = vec![Measure::default(); count];
    for (track, declaration) in tracks.iter_mut().zip(declared) {
        *track = Measure::from_column(declaration.sizing);
    }
    for cell in cells.iter().filter(|cell| cell.span == 1) {
        tracks[cell.column].merge(Measure::from_cell(cell));
    }
    let mut spans: Vec<_> = cells.iter().filter(|cell| cell.span > 1).collect();
    spans.sort_by_key(|cell| (cell.span, cell.column));
    for cell in spans {
        let end = (cell.column + cell.span).min(count);
        include_span(&mut tracks[cell.column..end], Measure::from_cell(cell));
    }
    let mut remaining = 1.0;
    for track in &mut tracks {
        if let Some(fraction) = &mut track.fraction {
            *fraction = fraction.min(remaining);
            remaining -= *fraction;
        }
    }
    let viewport = f64::from(viewport);
    let width = match sizing.width {
        None => viewport,
        Some(width) => resolve(width, viewport)
            .unwrap_or_else(|| viewport.min(intrinsic_preferred(&tracks, remaining))),
    };
    let minimum = tracks
        .iter()
        .map(|track| track.minimum)
        .sum::<f64>()
        .max(resolve(sizing.min, viewport).unwrap_or(0.0));
    let maximum = resolve(sizing.max, viewport).unwrap_or(f64::INFINITY);
    let column_budget = width.min(maximum).max(minimum);
    ColumnLayout {
        widths: distribute(&tracks, column_budget.max(f64::from(resolved_width)), true)
            .into_iter()
            .map(|width| width as f32)
            .collect(),
        column_budget: column_budget as f32,
    }
}

fn include_span(tracks: &mut [Measure], span: Measure) {
    if let Some(fraction) = span.fraction {
        let surplus = fraction
            - tracks
                .iter()
                .filter_map(|track| track.fraction)
                .sum::<f64>();
        if surplus > 0.0 {
            let unassigned = tracks.iter().filter(|track| track.fraction.is_none());
            let count = unassigned.clone().count();
            let total = unassigned.map(|track| track.preferred).sum();
            for track in tracks.iter_mut().filter(|track| track.fraction.is_none()) {
                track.fraction = Some(surplus * share(track.preferred, total, count));
            }
        }
    }
    let minimum = distribute(tracks, span.minimum, true);
    for (track, width) in tracks.iter_mut().zip(minimum) {
        track.minimum = track.minimum.max(width);
    }
    let preferred = distribute(tracks, span.preferred, span.specified);
    for (track, width) in tracks.iter_mut().zip(preferred) {
        track.preferred = track.preferred.max(track.minimum).max(width);
    }
}

fn intrinsic_preferred(tracks: &[Measure], remaining: f64) -> f64 {
    let mut total = 0.0;
    let mut non_percent = 0.0;
    let mut percent_estimate = 0.0_f64;
    for track in tracks {
        total += track.preferred;
        match track.fraction {
            Some(fraction) if fraction > 0.0 => {
                percent_estimate = percent_estimate.max(track.preferred / fraction);
            }
            _ => non_percent += track.preferred,
        }
    }
    if non_percent > 0.0 {
        percent_estimate = percent_estimate.max(non_percent / remaining);
    }
    total.max(percent_estimate)
}

fn distribute(tracks: &[Measure], target: f64, constrained: bool) -> Vec<f64> {
    let minimum: f64 = tracks.iter().map(|track| track.minimum).sum();
    let target = target.max(minimum);
    let mut remaining = target - minimum;
    let mut totals = [0.0; 3];
    for track in tracks {
        totals[track.kind() as usize] += track.desired(target) - track.minimum;
    }
    let interpolation = totals.map(|total| {
        let size = remaining.min(total);
        remaining -= size;
        if total > 0.0 { size / total } else { 0.0 }
    });
    let mut widths: Vec<_> = tracks
        .iter()
        .map(|track| {
            track.minimum
                + (track.desired(target) - track.minimum) * interpolation[track.kind() as usize]
        })
        .collect();
    if remaining > 0.0 {
        distribute_surplus(tracks, &mut widths, remaining, constrained);
    }
    widths
}

fn distribute_surplus(tracks: &[Measure], widths: &mut [f64], surplus: f64, constrained: bool) {
    let Some(kind) = [
        WidthKind::Automatic,
        WidthKind::Specified,
        WidthKind::Percentage,
    ]
    .into_iter()
    .filter(|kind| constrained || *kind != WidthKind::Specified)
    .find(|kind| tracks.iter().any(|track| track.kind() == *kind)) else {
        return;
    };
    let weight = |track: &Measure| track.fraction.unwrap_or(track.preferred);
    let recipients = tracks.iter().filter(|track| track.kind() == kind);
    let count = recipients.clone().count();
    let total = recipients.map(weight).sum();
    for (track, width) in tracks.iter().zip(widths) {
        if track.kind() == kind {
            *width += surplus * share(weight(track), total, count);
        }
    }
}

fn share(weight: f64, total: f64, count: usize) -> f64 {
    if total > 0.0 {
        weight / total
    } else {
        1.0 / count as f64
    }
}

fn resolve(value: LengthPercentageAuto, basis: f64) -> Option<f64> {
    pixels(value).or_else(|| percentage(value).map(|fraction| fraction * basis))
}

fn pixels(value: LengthPercentageAuto) -> Option<f64> {
    match value.expand() {
        ExpandedLengthPercentageAuto::Length(value) => Some(f64::from(value)),
        _ => None,
    }
}

fn percentage(value: LengthPercentageAuto) -> Option<f64> {
    match value.expand() {
        ExpandedLengthPercentageAuto::Percent(value) => Some(f64::from(value)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use LengthPercentageAuto as Length;

    fn cell(column: usize, span: usize, intrinsic: f32) -> CellWidth {
        CellWidth {
            column,
            span,
            min_content: intrinsic,
            max_content: intrinsic,
            insets: 0.0,
            sizing: TableInlineSizing::default(),
        }
    }

    fn sizing(width: Option<Length>, min: Length, max: Length) -> TableInlineSizing {
        TableInlineSizing::new(width, min, max).unwrap()
    }

    fn width(value: Length) -> TableInlineSizing {
        sizing(Some(value), Length::auto(), Length::auto())
    }

    fn close(actual: &[f32], expected: &[f32]) {
        assert_eq!(actual.len(), expected.len());
        for (actual, expected) in actual.iter().zip(expected) {
            assert!((actual - expected).abs() < 0.025, "{actual} != {expected}");
        }
    }

    #[test]
    fn every_row_contributes_and_extra_space_keeps_intrinsic_proportions() {
        let cells = [cell(0, 1, 20.0), cell(1, 1, 40.0), cell(0, 1, 30.0)];
        let sizing = TableInlineSizing::default();
        assert_eq!(
            columns(2, &cells, &[], 140.0, sizing, 0.0).widths,
            [60.0, 80.0]
        );
        assert_eq!(
            columns(2, &cells, &[], 10.0, sizing, 0.0).widths,
            [30.0, 40.0]
        );
    }

    #[test]
    fn span_constraints_and_zero_intrinsics_are_finite_and_preserve_minima() {
        let cells = [cell(0, 1, 20.0), cell(1, 1, 40.0), cell(1, 2, 100.0)];
        let sizing = TableInlineSizing::default();
        assert_eq!(
            columns(3, &cells, &[], 0.0, sizing, 0.0).widths,
            [20.0, 100.0, 0.0]
        );
        assert_eq!(columns(3, &[], &[], 90.0, sizing, 0.0).widths, [30.0; 3]);
        assert!(columns(0, &[], &[], 400.0, sizing, 0.0).widths.is_empty());
    }

    #[test]
    fn columns_budget_intrinsic_minima_before_distributing_preferred_widths() {
        let mut cells = [cell(0, 1, 64.0), cell(1, 1, 80.0), cell(2, 1, 96.0)];
        cells[0].sizing = width(Length::length(180.0));
        let table = TableInlineSizing::default();
        close(
            &columns(3, &cells, &[], 300.0, table, 0.0).widths,
            &[124.0, 80.0, 96.0],
        );
        close(
            &columns(3, &cells, &[], 480.0, table, 0.0).widths,
            &[180.0, 136.359, 163.641],
        );
        cells[1].sizing = sizing(None, Length::length(260.0), Length::length(20.0));
        let layout = columns(3, &cells, &[], 360.0, table, 0.0);
        assert_eq!(layout.column_budget, 420.0);
        close(&layout.widths, &[64.0, 260.0, 96.0]);
    }

    #[test]
    fn constrained_widths_on_spans_and_automatic_grid_percentages_stay_shared() {
        let mut cells = [
            cell(0, 1, 64.0),
            cell(1, 1, 80.0),
            cell(2, 1, 96.0),
            cell(0, 2, 46.0),
        ];
        cells[3].sizing = width(Length::percent(0.68));
        let fill = TableInlineSizing::default();
        close(
            &columns(3, &cells, &[], 360.0, fill, 0.0).widths,
            &[108.797, 136.0, 115.203],
        );
        cells[3].sizing = width(Length::length(280.0));
        close(
            &columns(3, &cells, &[], 360.0, fill, 0.0).widths,
            &[117.313, 146.672, 96.016],
        );
        cells[0].sizing = width(Length::percent(0.4));
        let auto = columns(3, &cells[..3], &[], 360.0, width(Length::auto()), 0.0);
        assert!((auto.column_budget - 293.328).abs() < 0.025);
        close(&auto.widths, &[117.328, 80.0, 96.0]);
        cells[0].sizing = width(Length::percent(0.9));
        cells[1].sizing = width(Length::percent(0.5));
        close(
            &columns(3, &cells[..3], &[], 360.0, fill, 0.0).widths,
            &[184.0, 80.0, 96.0],
        );
    }

    #[test]
    fn declared_track_preferences_fit_the_grid_and_preserve_cell_minima() {
        let rectangle = |column| cell(column, 1, 36.0);
        let cells = [rectangle(0), rectangle(1), rectangle(2)];
        let track = |pixels, collapsed| DeclaredColumn {
            sizing: width(Length::length(pixels)),
            collapsed,
            paint_owners: [None; 2],
        };
        let declaration = [track(120.0, true)];
        let fill = TableInlineSizing::default();
        close(
            &columns(3, &cells, &declaration, 280.0, fill, 0.0).widths,
            &[120.0, 80.0, 80.0],
        );
        let narrow = columns(3, &cells, &declaration, 105.0, fill, 0.0);
        assert_eq!(narrow.column_budget, 108.0);
        assert_eq!(narrow.widths, [36.0; 3]);

        let spanning = cell(0, 2, 60.0);
        let declared = [track(140.0, true), track(50.0, false)];
        close(
            &columns(2, &[spanning], &declared, 280.0, fill, 0.0).widths,
            &[206.3125, 73.6875],
        );
        close(
            &columns(2, &[], &declared, 280.0, fill, 0.0).widths,
            &[206.3125, 73.6875],
        );
    }
}
