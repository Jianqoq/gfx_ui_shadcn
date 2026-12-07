//! Shared sizing for the source's automatic table formatting context.
#[derive(Clone, Copy, Debug)]
pub(super) struct CellWidth {
    pub column: usize,
    pub span: usize,
    pub intrinsic: f32,
}

#[derive(Clone, Copy)]
pub(super) struct CellHeight {
    pub row: usize,
    pub span: usize,
    pub intrinsic: f32,
}

pub(super) fn rows(count: usize, cells: &[CellHeight]) -> Vec<f32> {
    let mut result = vec![0.0_f64; count];
    for cell in cells.iter().filter(|c| c.span == 1) {
        result[cell.row] = result[cell.row].max(f64::from(cell.intrinsic));
    }
    let mut spans: Vec<_> = cells.iter().filter(|c| c.span > 1).collect();
    let mut origins = vec![false; count];
    for cell in &spans {
        origins[cell.row] = true;
    }
    // Distribute an enclosed span before its enclosure, and the largest of
    // identical spans first. The end row orders partially overlapping ranges.
    spans.sort_by(|a, b| {
        (a.row + a.span, std::cmp::Reverse(a.row))
            .cmp(&(b.row + b.span, std::cmp::Reverse(b.row)))
            .then_with(|| b.intrinsic.total_cmp(&a.intrinsic))
    });
    for cell in spans {
        let range = cell.row..cell.row + cell.span;
        let heights = &mut result[range.clone()];
        let total = heights.iter().sum::<f64>();
        let target = f64::from(cell.intrinsic);
        let extra = target - total;
        if extra <= 0.0 {
            continue;
        }
        let inner_origins = &origins[range.start + 1..range.end];
        let recipients = inner_origins.iter().filter(|&&origin| origin).count();
        if recipients > 0 {
            let share = extra / recipients as f64;
            for (height, &origin) in heights[1..].iter_mut().zip(inner_origins) {
                if origin {
                    *height += share;
                }
            }
        } else if total > 0.0 {
            grow(heights, target);
        } else {
            heights[cell.span - 1] = target;
        }
    }
    result.into_iter().map(|value| value as f32).collect()
}
/// Each row contributes to the same column constraints. Spans constrain their full range;
/// a table narrower than its intrinsic minimum overflows instead of crushing cell contents.
pub(super) fn columns(count: usize, cells: &[CellWidth], available: f32) -> Vec<f32> {
    let mut result = vec![0.0_f64; count];
    for cell in cells.iter().filter(|c| c.span == 1) {
        result[cell.column] = result[cell.column].max(f64::from(cell.intrinsic));
    }
    let mut spans: Vec<_> = cells.iter().filter(|c| c.span > 1).collect();
    spans.sort_by_key(|c| c.span);
    for cell in spans {
        let end = (cell.column + cell.span).min(count);
        grow(&mut result[cell.column..end], f64::from(cell.intrinsic));
    }
    grow(&mut result, f64::from(available));
    result.into_iter().map(|v| v as f32).collect()
}
fn grow(columns: &mut [f64], target: f64) {
    if columns.is_empty() {
        return;
    }
    let sum: f64 = columns.iter().sum();
    if target <= sum {
        return;
    }
    let extra = target - sum;
    let count = columns.len() as f64;
    for width in columns {
        *width += extra
            * if sum == 0.0 {
                1.0 / count
            } else {
                *width / sum
            };
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_row_contributes_and_extra_space_keeps_intrinsic_proportions() {
        let cells = [
            CellWidth {
                column: 0,
                span: 1,
                intrinsic: 20.0,
            },
            CellWidth {
                column: 1,
                span: 1,
                intrinsic: 40.0,
            },
            CellWidth {
                column: 0,
                span: 1,
                intrinsic: 30.0,
            },
        ];
        assert_eq!(columns(2, &cells, 140.0), vec![60.0, 80.0]);
        assert_eq!(columns(2, &cells, 10.0), vec![30.0, 40.0]);
    }
    #[test]
    fn span_constraints_and_zero_intrinsics_are_finite_and_preserve_minima() {
        let cells = [
            CellWidth {
                column: 0,
                span: 1,
                intrinsic: 20.0,
            },
            CellWidth {
                column: 1,
                span: 1,
                intrinsic: 40.0,
            },
            CellWidth {
                column: 1,
                span: 2,
                intrinsic: 100.0,
            },
        ];
        assert_eq!(columns(3, &cells, 0.0), vec![20.0, 100.0, 0.0]);
        assert_eq!(columns(3, &[], 90.0), vec![30.0; 3]);
        assert!(columns(0, &[], 400.0).is_empty());
    }

    #[test]
    fn block_axis_spans_distribute_intrinsic_height_across_the_covered_rows() {
        let cells = [
            CellHeight {
                row: 0,
                span: 1,
                intrinsic: 33.0,
            },
            CellHeight {
                row: 1,
                span: 1,
                intrinsic: 60.5,
            },
            CellHeight {
                row: 0,
                span: 2,
                intrinsic: 136.5,
            },
            CellHeight {
                row: 2,
                span: 1,
                intrinsic: 37.0,
            },
            CellHeight {
                row: 2,
                span: 2,
                intrinsic: 106.5,
            },
        ];
        let heights = rows(4, &cells);
        assert!((heights[0] - 48.171875).abs() < 0.02);
        assert!((heights[1] - 88.328125).abs() < 0.02);
        assert_eq!(&heights[2..], &[106.5, 0.0]);
    }

    #[test]
    fn enclosed_spans_claim_their_last_empty_row_then_absorb_enclosing_surplus_at_the_origin() {
        let cells = [
            CellHeight {
                row: 0,
                span: 3,
                intrinsic: 141.0,
            },
            CellHeight {
                row: 0,
                span: 1,
                intrinsic: 36.5,
            },
            CellHeight {
                row: 1,
                span: 2,
                intrinsic: 96.5,
            },
            CellHeight {
                row: 3,
                span: 2,
                intrinsic: 52.0,
            },
        ];
        assert_eq!(rows(5, &cells), vec![36.5, 8.0, 96.5, 0.0, 52.0]);
    }
}
