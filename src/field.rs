//! Native, independently composable parts from the pinned Base Field source.
mod children;
mod container;
mod error;
mod item;
mod label;
pub(crate) mod labelable;
mod root;
mod separator;
#[cfg(test)]
mod source_tests;
mod text;
mod typography;
use crate::{checkable::CheckableState, text_field::TextFieldState};
pub use container::{Field, FieldContent, FieldGroup, FieldSet};
pub use error::{FieldError, FieldErrorState};
use gfx_ui::{Color, var::StateCell};
pub use item::FieldItem;
pub(crate) use item::ItemDisabled;
pub use label::{FieldLabel, FieldLabelMode, FieldLabelProps, LabelPlacement};
pub use root::FieldRoot;
pub use separator::FieldSeparator;
pub use text::{DescriptionPosition, FieldDescription, FieldLegend, FieldTitle, LegendVariant};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Orientation {
    #[default]
    Vertical,
    Horizontal,
    Responsive,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GroupKind {
    #[default]
    Default,
    Checkbox,
    Radio,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ControlKind {
    #[default]
    Other,
    Text,
    Checkbox,
    Radio,
}
#[derive(Clone, Default)]
pub struct FieldState {
    /// Styling metadata; only controls explicitly bound to FieldContext share this flag.
    pub disabled: StateCell<bool>,
    pub invalid: StateCell<bool>,
}
/// The first legend is outside the disabled content scope, matching native fieldset semantics.
#[derive(Clone, Default)]
pub struct FieldSetContext {
    pub disabled: StateCell<bool>,
}
/// Measured by FieldGroup. Custom containers may supply the same native container context.
#[derive(Clone, Default)]
pub struct FieldGroupContext {
    pub inline_size: StateCell<f32>,
}
#[derive(Clone, Default)]
pub struct FieldContext {
    pub disabled: StateCell<bool>,
    pub invalid: StateCell<bool>,
    pub horizontal: StateCell<bool>,
    /// Whether a direct FieldContent participates in the field's cross-axis layout.
    pub has_content: StateCell<bool>,
    pub foreground: StateCell<Color>,
}
impl FieldContext {
    /// Explicitly author a text control from this field, including its disabled/invalid flags.
    pub fn text_state(&self, value: impl Into<String>) -> TextFieldState {
        TextFieldState {
            disabled: self.disabled.clone(),
            invalid: self.invalid.clone(),
            ..TextFieldState::new(value)
        }
    }
    /// Explicitly author a checkable control from this field; unrelated children stay independent.
    pub fn checkable_state(&self, checked: bool) -> CheckableState {
        CheckableState {
            disabled: self.disabled.clone(),
            invalid: self.invalid.clone(),
            ..CheckableState::new(checked)
        }
    }
}
#[derive(Clone, Copy, Default)]
pub struct FieldProps<'a> {
    pub orientation: Orientation,
    /// Opt into content alignment for a custom body. Direct FieldContent is discovered automatically.
    pub has_content: bool,
    pub group: Option<&'a FieldGroupContext>,
    pub fieldset: Option<&'a FieldSetContext>,
    /// Apply the official direct Field child padding of a wrapping FieldLabel.
    pub inside_label: bool,
}

/// Text and optional retained custom content for independently composed Field text parts.
#[derive(Clone, Copy, Default)]
pub struct FieldTextProps<'a> {
    pub text: &'a str,
    pub custom: bool,
}
impl<'a> From<&'a str> for FieldTextProps<'a> {
    fn from(text: &'a str) -> Self {
        Self {
            text,
            custom: false,
        }
    }
}
