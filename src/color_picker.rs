//! Native RGBA editor extension for Appearance; not an additional official shadcn registry item.
mod area;
mod color;
mod model;
mod paint;
mod view;
pub use view::{ColorPicker, ColorPickerProps};

pub use area::ColorArea;
use gfx_ui::{Color, var::StateCell};
pub use model::{ColorPickerContext, ColorPickerSubscription};
use std::rc::Rc;

/// The host's committed color and session state. Preview never writes `value`.
#[derive(Clone)]
pub struct ColorPickerState {
    pub value: StateCell<Color>,
    /// Inline editors default to active. A popup editor can share PopoverState::open.
    pub active: StateCell<bool>,
    pub disabled: StateCell<bool>,
}
impl Default for ColorPickerState {
    fn default() -> Self {
        Self::new(Color::BLACK)
    }
}
impl ColorPickerState {
    pub fn new(value: Color) -> Self {
        Self {
            value: StateCell::new(value),
            active: StateCell::new(true),
            disabled: StateCell::new(false),
        }
    }
}
pub struct ColorPickerCommit {
    pub value: Color,
    canceled: bool,
}
impl ColorPickerCommit {
    pub fn cancel(&mut self) {
        self.canceled = true;
    }
    pub fn is_canceled(&self) -> bool {
        self.canceled
    }
}
pub type ColorPreviewHandler = Rc<dyn Fn(Color)>;
pub type ColorCommitHandler = Rc<dyn Fn(&mut ColorPickerCommit) -> anyhow::Result<()>>;
#[derive(Clone, Default)]
pub struct ColorPickerEvents {
    /// A drawing notification, including restoration on cancel/close/removal; never persist here.
    pub on_preview: Option<ColorPreviewHandler>,
    /// Explicit Apply proposal. Cancellation/errors prevent the editor's committed publication.
    pub on_commit: Option<ColorCommitHandler>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct ColorPickerSnapshot {
    pub value: Color,
    pub preview: Color,
    pub hex: String,
    pub hue: f64,
    pub saturation: f64,
    pub brightness: f64,
    pub alpha: u8,
    pub valid: bool,
    pub dirty: bool,
    pub active: bool,
    pub disabled: bool,
}
#[cfg(test)]
mod tests;
