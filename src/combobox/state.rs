//! Typed values, editable query and cancelable proposals are separate from native part mounting.
pub use crate::selection::Selection as ComboboxSelection;
use gfx_ui::{
    interaction::component_event::ActivationSource,
    var::{State, StateCell},
};
use std::rc::Rc;
pub type ComboboxText<T> = Rc<dyn Fn(&T) -> String>;
pub type ComboboxEquality<T> = Rc<dyn Fn(&T, &T) -> bool>;
pub type ComboboxFilterFn<T> = Rc<dyn Fn(&T, &str) -> bool>;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AutoHighlight {
    #[default]
    Never,
    OnInput,
    Always,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ComboboxChangeReason {
    InputChange,
    InputClear,
    InputPress,
    ItemPress,
    ClearPress,
    ChipRemove,
    TriggerPress,
    EscapeKey,
    OutsidePress,
    FocusOut,
    Keyboard,
    Pointer,
    #[default]
    None,
}
pub struct ComboboxChange<'a, V> {
    pub value: &'a V,
    pub reason: ComboboxChangeReason,
    pub source: Option<ActivationSource>,
    cancelled: bool,
}
impl<V> ComboboxChange<'_, V> {
    pub fn cancel(&mut self) {
        self.cancelled = true;
    }
    pub fn is_cancelled(&self) -> bool {
        self.cancelled
    }
}
pub type ComboboxChangeHandler<V> = Rc<dyn Fn(&mut ComboboxChange<'_, V>) -> anyhow::Result<()>>;
#[derive(Clone, Copy, Debug)]
pub struct ComboboxHighlightDetails {
    pub index: Option<usize>,
    pub reason: ComboboxChangeReason,
    pub source: Option<ActivationSource>,
}
pub type ComboboxHighlightHandler<T> =
    Rc<dyn Fn(Option<&T>, ComboboxHighlightDetails) -> anyhow::Result<()>>;
#[derive(Clone)]
pub struct ComboboxEvents<T> {
    pub on_value_change: Option<ComboboxChangeHandler<ComboboxSelection<T>>>,
    pub on_input_value_change: Option<ComboboxChangeHandler<String>>,
    pub on_open_change: Option<ComboboxChangeHandler<bool>>,
    /// Called when the popup entrance or automatic exit completes.
    ///
    /// A caller-managed exit completes on an explicit context unmount.
    pub on_open_change_complete: Option<Rc<dyn Fn(bool) -> anyhow::Result<()>>>,
    pub on_item_highlighted: Option<ComboboxHighlightHandler<T>>,
}
impl<T> Default for ComboboxEvents<T> {
    fn default() -> Self {
        Self {
            on_value_change: None,
            on_input_value_change: None,
            on_open_change: None,
            on_open_change_complete: None,
            on_item_highlighted: None,
        }
    }
}
#[derive(Clone)]
pub struct ComboboxState<T: Clone + PartialEq + 'static = String> {
    pub value: State<ComboboxSelection<T>>,
    pub input_value: State<String>,
    pub open: StateCell<bool>,
    pub disabled: StateCell<bool>,
    pub read_only: StateCell<bool>,
    pub required: StateCell<bool>,
    pub invalid: StateCell<bool>,
    pub open_on_input_click: StateCell<bool>,
    /// Request submission of the associated form after an option is activated.
    pub submit_on_item_click: StateCell<bool>,
    pub auto_highlight: StateCell<AutoHighlight>,
    pub loop_focus: StateCell<bool>,
    /// Enable the Base combobox's grid roles and two-axis virtual navigation.
    pub grid: StateCell<bool>,
    pub highlight_item_on_hover: StateCell<bool>,
    pub keep_highlight: StateCell<bool>,
    pub modal: StateCell<bool>,
    pub inline: StateCell<bool>,
    pub limit: StateCell<Option<usize>>,
    pub(super) controlled_value: bool,
    pub(super) controlled_query: bool,
    pub(super) controlled_open: bool,
    pub(super) manual_unmount: bool,
    pub(super) equal: ComboboxEquality<T>,
    pub(super) label: ComboboxText<T>,
    pub(super) wire: ComboboxText<T>,
    pub(super) filter: Option<ComboboxFilterFn<T>>,
}
impl<T: Clone + PartialEq + 'static> ComboboxState<T> {
    pub fn with_serializers(
        value: ComboboxSelection<T>,
        label: impl Fn(&T) -> String + 'static,
        wire: impl Fn(&T) -> String + 'static,
    ) -> Self {
        let input = match &value {
            ComboboxSelection::Single(Some(v)) => label(v),
            _ => String::new(),
        };
        Self {
            value: State::new(value),
            input_value: State::new(input),
            open: StateCell::new(false),
            disabled: StateCell::new(false),
            read_only: StateCell::new(false),
            required: StateCell::new(false),
            invalid: StateCell::new(false),
            open_on_input_click: StateCell::new(true),
            submit_on_item_click: StateCell::new(false),
            auto_highlight: StateCell::new(AutoHighlight::Never),
            loop_focus: StateCell::new(true),
            grid: StateCell::new(false),
            highlight_item_on_hover: StateCell::new(true),
            keep_highlight: StateCell::new(false),
            modal: StateCell::new(false),
            inline: StateCell::new(false),
            limit: StateCell::new(None),
            controlled_value: false,
            controlled_query: false,
            controlled_open: false,
            manual_unmount: false,
            equal: Rc::new(|a, b| a == b),
            label: Rc::new(label),
            wire: Rc::new(wire),
            filter: None,
        }
    }
    pub fn with_controlled_value(mut self, value: State<ComboboxSelection<T>>) -> Self {
        self.value = value;
        self.controlled_value = true;
        self
    }
    pub fn with_controlled_input(mut self, input: State<String>) -> Self {
        self.input_value = input;
        self.controlled_query = true;
        self
    }
    pub fn with_controlled_open(mut self, open: StateCell<bool>) -> Self {
        self.open = open;
        self.controlled_open = true;
        self
    }
    /// Leave the closed popup mounted until its context is explicitly unmounted.
    ///
    /// This is the native equivalent of supplying Base UI's Root actions ref.
    pub fn with_manual_unmount(mut self) -> Self {
        self.manual_unmount = true;
        self
    }

    pub fn with_comparison(mut self, f: impl Fn(&T, &T) -> bool + 'static) -> Self {
        self.equal = Rc::new(f);
        self
    }
    pub fn with_filter(mut self, f: impl Fn(&T, &str) -> bool + 'static) -> Self {
        self.filter = Some(Rc::new(f));
        self
    }
    pub fn with_field(mut self, field: &crate::field::FieldContext) -> Self {
        self.disabled = field.disabled.clone();
        self.invalid = field.invalid.clone();
        self
    }
    pub fn multiple(&self) -> bool {
        self.value.get_ref().multiple()
    }
    pub fn selected(&self, value: &T) -> bool {
        {
            let snapshot = self.value.get_ref().clone();
            snapshot.values().iter().any(|v| (self.equal)(v, value))
        }
    }
    pub fn display_value(&self) -> String {
        {
            let snapshot = self.value.get_ref().clone();
            snapshot
                .values()
                .iter()
                .map(|v| (self.label)(v))
                .collect::<Vec<_>>()
                .join(", ")
        }
    }
    pub(super) fn available(&self) -> bool {
        !self.disabled.get_val() && !self.read_only.get_val()
    }
    pub(super) fn next_selection(&self, item: T) -> ComboboxSelection<T> {
        let snapshot = self.value.get_ref().clone();
        match snapshot {
            ComboboxSelection::Single(_) => ComboboxSelection::Single(Some(item)),
            ComboboxSelection::Multiple(mut values) => {
                if values.iter().any(|v| (self.equal)(v, &item)) {
                    values.retain(|v| !(self.equal)(v, &item));
                } else {
                    values.push(item);
                }
                ComboboxSelection::Multiple(values)
            }
        }
    }
}
impl<T: Clone + PartialEq + ToString + 'static> ComboboxState<T> {
    pub fn new(value: Option<T>) -> Self {
        Self::with_serializers(ComboboxSelection::Single(value), T::to_string, T::to_string)
    }
    pub fn multiple_values(values: Vec<T>) -> Self {
        Self::with_serializers(
            ComboboxSelection::Multiple(values),
            T::to_string,
            T::to_string,
        )
    }
}
pub(super) fn propose<V>(
    value: &V,
    reason: ComboboxChangeReason,
    source: Option<ActivationSource>,
    handler: Option<&ComboboxChangeHandler<V>>,
) -> anyhow::Result<bool> {
    let mut event = ComboboxChange {
        value,
        reason,
        source,
        cancelled: false,
    };
    if let Some(handler) = handler {
        handler(&mut event)?;
    }
    Ok(!event.cancelled)
}
