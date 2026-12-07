//! Native parts of the pinned Base Table. The formatting model owns shared columns, not each row.
mod borders;
mod context;
mod layout;
mod parts;
mod scroll;
mod selectors;
mod skin;
use gfx_ui::var::StateCell;
pub use parts::{
    Table, TableBody, TableCaption, TableCell, TableFooter, TableHead, TableHeader, TableRow,
};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CellAlign {
    #[default]
    Left,
    Center,
    Right,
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
            align: CellAlign::Left,
        }
    }
}
#[derive(Clone, Default)]
pub struct TableRowState {
    pub selected: StateCell<bool>,
}
