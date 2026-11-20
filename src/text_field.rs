//! Shared state and callback contracts for native Input and Textarea.
use gfx_ui::var::{State, StateCell};
use std::{num::NonZeroU32, rc::Rc};

/// The HTML default preferred column count for a single-line text input.
pub const DEFAULT_INPUT_COLUMNS: NonZeroU32 = NonZeroU32::new(20).unwrap();

#[derive(Clone, Default)]
pub struct TextFieldState {
    pub value: State<String>,
    /// Current native reset target; new(value) seeds it with the initial value.
    pub default_value: State<String>,
    pub required: StateCell<bool>,
    pub disabled: StateCell<bool>,
    pub read_only: StateCell<bool>,
    /// Native password presentation. The source/form value stays real; drawing, selection
    /// extraction and accessibility follow this live policy without replacing the editor.
    pub obscured: StateCell<bool>,
    pub invalid: StateCell<bool>,
}
impl TextFieldState {
    /// An ordinary editable input with password presentation enabled initially.
    pub fn password(value: impl Into<String>) -> Self {
        Self {
            obscured: StateCell::new(true),
            ..Self::new(value)
        }
    }
    pub fn new(value: impl Into<String>) -> Self {
        let value = value.into();
        Self {
            value: State::new(value.clone()),
            default_value: State::new(value),
            ..Default::default()
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextChangeReason {
    Input,
    Paste,
    Cut,
    Undo,
    Redo,
    Ime,
    SetValue,
}
pub struct TextChange<'a> {
    pub value: &'a str,
    pub reason: TextChangeReason,
    cancelled: bool,
}
impl TextChange<'_> {
    pub fn cancel(&mut self) {
        self.cancelled = true;
    }
}
pub type TextChangeHandler = Rc<dyn Fn(&mut TextChange<'_>) -> anyhow::Result<()>>;
pub type TextSubmitHandler = Rc<dyn Fn(&str) -> anyhow::Result<()>>;
/// Snapshot before native editing. Returning true consumes only this key's editor default action;
/// focus, IME, selection ownership and command routing remain in the native editor.
pub struct TextKeyInput<'a> {
    pub key: &'a gfx_ui::input::Key,
    pub modifiers: gfx_ui::input::ModifiersState,
    pub composing: bool,
    pub repeat: bool,
    pub value: &'a str,
    pub selection: gfx_ui::elements::TextSelection,
}
/// The live context lets composite controls settle current data before keyboard policy runs.
pub type TextKeyHandler =
    Rc<dyn Fn(&mut gfx_ui::build::BuildContext, TextKeyInput<'_>) -> anyhow::Result<bool>>;

#[derive(Clone, Default)]
pub struct TextFieldEvents {
    pub on_change: Option<TextChangeHandler>,
    pub on_submit: Option<TextSubmitHandler>,
    pub on_key_down: Option<TextKeyHandler>,
}
impl TextFieldEvents {
    pub fn new(f: impl Fn(&mut TextChange<'_>) -> anyhow::Result<()> + 'static) -> Self {
        Self {
            on_change: Some(Rc::new(f)),
            ..Default::default()
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    SingleLine,
    Multiline,
}
impl Mode {
    pub fn source(self, value: &str) -> String {
        match self {
            Self::SingleLine => value
                .chars()
                .filter(|c| !matches!(c, '\r' | '\n'))
                .collect(),
            Self::Multiline => value.replace("\r\n", "\n").replace('\r', "\n"),
        }
    }
    fn inserted(self, value: &str) -> String {
        let value = value.replace("\r\n", "\n").replace('\r', "\n");
        if self == Self::SingleLine {
            value.replace('\n', " ")
        } else {
            value
        }
    }
}

mod form;
mod history;
mod intrinsic;
mod model;
pub(crate) use model::{EditPolicy, Editor, Insertion};
mod events;
mod geometry;
mod resize;
mod view;
pub(crate) use view::EditorProjection;
pub use view::{TextControl, TextFieldProps};
#[cfg(test)]
mod availability_tests;
#[cfg(test)]
mod password_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod value_tests;
