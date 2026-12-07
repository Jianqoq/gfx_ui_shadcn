//! Shared sizing for the source's automatic table formatting context.
mod columns;
mod rows;

pub(super) use columns::{CellWidth, DeclaredColumn, columns};
pub(super) use rows::{BlockLength, CellHeight, GridHeight, SectionHeight, block_layout};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn block_axis_spans_distribute_intrinsic_height_across_the_covered_rows() {
        let cells = [
            CellHeight {
                row: 0,
                span: 1,
                intrinsic: 33.0,
                ..Default::default()
            },
            CellHeight {
                row: 1,
                span: 1,
                intrinsic: 60.5,
                ..Default::default()
            },
            CellHeight {
                row: 0,
                span: 2,
                intrinsic: 136.5,
                ..Default::default()
            },
            CellHeight {
                row: 2,
                span: 1,
                intrinsic: 37.0,
                ..Default::default()
            },
            CellHeight {
                row: 2,
                span: 2,
                intrinsic: 106.5,
                ..Default::default()
            },
        ];
        let heights = block_layout(&[BlockLength::Auto; 4], &cells, &[], None).rows;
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
                ..Default::default()
            },
            CellHeight {
                row: 0,
                span: 1,
                intrinsic: 36.5,
                ..Default::default()
            },
            CellHeight {
                row: 1,
                span: 2,
                intrinsic: 96.5,
                ..Default::default()
            },
            CellHeight {
                row: 3,
                span: 2,
                intrinsic: 52.0,
                ..Default::default()
            },
        ];
        assert_eq!(
            block_layout(&[BlockLength::Auto; 5], &cells, &[], None).rows,
            vec![36.5, 8.0, 96.5, 0.0, 52.0]
        );
    }
}
