//! Shared automatic widths for the source's unwrapped cell formatting context.
#[derive(Clone, Copy, Debug)]
pub(super) struct CellWidth {
    pub column: usize,
    pub span: usize,
    pub intrinsic: f32,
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
}
