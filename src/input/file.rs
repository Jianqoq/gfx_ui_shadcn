//! The file input keeps typed paths separately from its display and accessible text.
mod model;
mod view;

pub use model::{FileChangeHandler, FileInputState};
pub use view::{FileInput, FileInputProps};
