//! Native parts of the pinned Base Table. The formatting model owns shared columns, not each row.
mod background;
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
    Table, TableBody, TableCaption, TableCell, TableColumn, TableColumnGroup, TableFooter,
    TableHead, TableHeader, TableRow,
};
pub use sizing::{TableBlockSizing, TableInlineSizing};

/// Presentation of the horizontal scrollbar on the table's overflow viewport.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableScrollbarMode {
    /// Reserve a gutter for the draggable scrollbar when content overflows.
    Classic,
    /// Leave the gutter out while keeping wheel, keyboard and focus scrolling.
    Hidden,
}

impl Default for TableScrollbarMode {
    fn default() -> Self {
        if cfg!(target_os = "windows") {
            Self::Classic
        } else {
            Self::Hidden
        }
    }
}

/// Column visibility after track sizing, corresponding to `visibility` on a col or colgroup.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TableColumnVisibility {
    #[default]
    Inherit,
    Visible,
    Collapse,
}

impl TableColumnVisibility {
    fn is_collapsed(self, inherited: bool) -> bool {
        match self {
            Self::Inherit => inherited,
            Self::Visible => false,
            Self::Collapse => true,
        }
    }
}

/// Scope of a TableHead, corresponding to the HTML scope attribute.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TableHeadScope {
    /// Infer the header's role from authored cells in the same row.
    #[default]
    Auto,
    Row,
    Column,
    RowGroup,
    ColumnGroup,
}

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
