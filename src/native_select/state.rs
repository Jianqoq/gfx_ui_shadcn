//! Public property state is separate from the select's actual identity-based selectedness.
use crate::field::FieldContext;
use gfx_ui::var::{State, StateCell};
use std::rc::Rc;
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NativeSelectValue {
    Single(Option<String>),
    Multiple(Vec<String>),
}
impl Default for NativeSelectValue {
    fn default() -> Self {
        Self::Single(None)
    }
}
impl NativeSelectValue {
    pub fn multiple(&self) -> bool {
        matches!(self, Self::Multiple(_))
    }
    pub fn values(&self) -> &[String] {
        match self {
            Self::Single(value) => value.as_slice(),
            Self::Multiple(values) => values,
        }
    }
}
#[derive(Clone)]
pub struct NativeSelectState {
    pub value: State<NativeSelectValue>,
    pub multiple: StateCell<bool>,
    pub disabled: StateCell<bool>,
    pub required: StateCell<bool>,
    pub invalid: StateCell<bool>,
    pub(super) controlled: bool,
    pub(super) initial: Option<NativeSelectValue>,
}
impl Default for NativeSelectState {
    fn default() -> Self {
        Self::make(State::new(NativeSelectValue::default()), false, None)
    }
}
impl NativeSelectState {
    fn make(
        value: State<NativeSelectValue>,
        controlled: bool,
        initial: Option<NativeSelectValue>,
    ) -> Self {
        let multiple = value.get_ref().multiple();
        Self {
            value,
            multiple: StateCell::new(multiple),
            disabled: StateCell::new(false),
            required: StateCell::new(false),
            invalid: StateCell::new(false),
            controlled,
            initial,
        }
    }
    pub fn single(value: impl Into<String>) -> Self {
        let value = NativeSelectValue::Single(Some(value.into()));
        Self::make(State::new(value.clone()), false, Some(value))
    }
    pub fn multiple(values: Vec<String>) -> Self {
        let value = NativeSelectValue::Multiple(values);
        Self::make(State::new(value.clone()), false, Some(value))
    }
    pub fn controlled(value: State<NativeSelectValue>) -> Self {
        let initial = value.get_ref().clone();
        Self::make(value, true, Some(initial))
    }
    pub fn with_field(mut self, field: &FieldContext) -> Self {
        self.disabled = field.disabled.clone();
        self.invalid = field.invalid.clone();
        self
    }
}
/// HTML input/change are notifications after selection, rather than cancelable Base UI proposals.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NativeSelectEvent {
    pub value: String,
    pub selected_index: Option<usize>,
    pub selected_values: Vec<String>,
}
pub type NativeSelectHandler = Rc<dyn Fn(&NativeSelectEvent) -> anyhow::Result<()>>;
#[derive(Clone, Default)]
pub struct NativeSelectEvents {
    pub on_input: Option<NativeSelectHandler>,
    pub on_change: Option<NativeSelectHandler>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeSelectFormSnapshot {
    pub entries: Vec<(String, String)>,
    pub will_validate: bool,
    pub value_missing: bool,
    pub valid: bool,
}
