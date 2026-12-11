//! Group labels and separators retain real native structure and caller-owned children.
mod group;
pub use group::{
    SelectGroup, SelectGroupContext, SelectGroupPartProps, SelectGroupWithRoot, SelectLabel,
    SelectLabelWithRoot,
};
mod separator;
pub use separator::{SelectSeparator, SelectSeparatorRootProps, SelectSeparatorWithRoot};
