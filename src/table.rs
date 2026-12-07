//! Native parts of the pinned Base Table. The formatting model owns shared columns, not each row.
mod borders;
mod context;
mod direction;
mod layout;
mod parts;
mod scroll;
mod selectors;
mod sizing;
mod skin;
use gfx_ui::var::StateCell;
pub use parts::{
    Table, TableBody, TableCaption, TableCell, TableFooter, TableHead, TableHeader, TableRow,
};
pub use sizing::{TableBlockSizing, TableInlineSizing};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CellAlign {
    /// Use the native recipe's default for this part. Headers are left aligned and cells start aligned.
    #[default]
    Default,
    Start,
    Left,
    Center,
    Right,
    End,
}
#[derive(Clone, Copy)]
pub struct TableCellProps {
    pub col_span: usize,
    pub align: CellAlign,
}
impl Default for TableCellProps {
    fn default() -> Self {
        Self {
            col_span: 1,
            align: CellAlign::Default,
        }
    }
}
#[derive(Clone, Default)]
pub struct TableRowState {
    pub selected: StateCell<bool>,
}
