//! Typed values and cancelable proposals are independent of mounting, labels and popup geometry.
pub use crate::selection::Selection as SelectSelection;
use gfx_ui::{
    interaction::component_event::ActivationSource,
    var::{State, StateCell},
};
use std::rc::Rc;
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Proposal {
    Input,
    Collection,
}
pub type SelectText<T> = Rc<dyn Fn(&T) -> String>;
pub(super) type Equality<T> = Rc<dyn Fn(&T, &T) -> bool>;

struct NullItem<T> {
    value: T,
    label: Option<String>,
}

#[derive(Clone)]
pub struct SelectState<T: Clone + PartialEq + 'static = String> {
    pub value: State<SelectSelection<T>>,
    pub open: StateCell<bool>,
    pub disabled: StateCell<bool>,
    pub read_only: StateCell<bool>,
    pub required: StateCell<bool>,
    pub invalid: StateCell<bool>,
    pub modal: StateCell<bool>,
    pub highlight_item_on_hover: StateCell<bool>,
    pub(super) controlled_value: bool,
    pub(super) controlled_open: bool,
    pub(super) manual_unmount: bool,
    pub(super) equal: Equality<T>,
    pub(super) label: SelectText<T>,
    pub(super) custom_label: bool,
    pub(super) submission: SelectText<T>,
    null_item: Option<Rc<NullItem<T>>>,
}
impl<T: Clone + PartialEq + 'static> SelectState<T> {
    fn make(
        value: State<SelectSelection<T>>,
        controlled_value: bool,
        label: SelectText<T>,
        submission: SelectText<T>,
    ) -> Self {
        Self {
            value,
            controlled_value,
            controlled_open: false,
            manual_unmount: false,
            open: StateCell::new(false),
            disabled: StateCell::new(false),
            read_only: StateCell::new(false),
            required: StateCell::new(false),
            invalid: StateCell::new(false),
            modal: StateCell::new(true),
            highlight_item_on_hover: StateCell::new(true),
            equal: Rc::new(|a, b| a == b),
            submission,
            label,
            custom_label: true,
            null_item: None,
        }
    }
    /// Arbitrary typed values provide independent label and wire-value projections.
    pub fn with_serializers(
        value: SelectSelection<T>,
        label: impl Fn(&T) -> String + 'static,
        submission: impl Fn(&T) -> String + 'static,
    ) -> Self {
        Self::make(
            State::new(value),
            false,
            Rc::new(label),
            Rc::new(submission),
        )
    }
    pub fn controlled_with_serializers(
        value: State<SelectSelection<T>>,
        label: impl Fn(&T) -> String + 'static,
        submission: impl Fn(&T) -> String + 'static,
    ) -> Self {
        Self::make(value, true, Rc::new(label), Rc::new(submission))
    }
    pub fn single_with(value: Option<T>, label: impl Fn(&T) -> String + 'static) -> Self
    where
        T: ToString,
    {
        // Base itemToStringLabel never changes default itemToStringValue.
        Self::with_serializers(SelectSelection::Single(value), label, T::to_string)
    }
    pub fn multiple_with(values: Vec<T>, label: impl Fn(&T) -> String + 'static) -> Self
    where
        T: ToString,
    {
        Self::with_serializers(SelectSelection::Multiple(values), label, T::to_string)
    }
    pub fn controlled_with(
        value: State<SelectSelection<T>>,
        label: impl Fn(&T) -> String + 'static,
    ) -> Self
    where
        T: ToString,
    {
        Self::controlled_with_serializers(value, label, T::to_string)
    }
    /// Share Field availability/validation; typed values, required and read-only remain Select-owned.
    pub fn with_field(mut self, field: &crate::field::FieldContext) -> Self {
        self.disabled = field.disabled.clone();
        self.invalid = field.invalid.clone();
        self
    }
    pub fn with_controlled_open(mut self, open: StateCell<bool>) -> Self {
        self.open = open;
        self.controlled_open = true;
        self
    }
    /// Keep a closing Popup until the application calls [`super::SelectContext::unmount`].
    pub fn with_manual_unmount(mut self) -> Self {
        self.manual_unmount = true;
        self
    }
    /// Compare the registered item first and the selected value second, as in Base UI.
    pub fn with_comparison(mut self, equal: impl Fn(&T, &T) -> bool + 'static) -> Self {
        self.equal = Rc::new(equal);
        self
    }
    /// Declare the typed null option and its optional Root-level label.
    ///
    /// Both an initially empty single selection and activating this item use `Single(None)`.
    /// Multiple selection retains this value in its ordered list. Null equality and submission
    /// bypass the custom callbacks, and the authored label is independent of the mounted row.
    pub fn with_null_item(mut self, value: T, label: Option<&str>) -> Self {
        self.null_item = Some(Rc::new(NullItem {
            value,
            label: label.map(str::to_owned),
        }));
        self
    }
    pub fn with_submission(mut self, serialize: impl Fn(&T) -> String + 'static) -> Self {
        self.submission = Rc::new(serialize);
        self
    }
    pub fn display_value(&self) -> String {
        self.display_selection(&self.value.get_ref(), |value| (self.label)(value))
    }
    pub(super) fn null_value(&self) -> Option<&T> {
        self.null_item.as_ref().map(|item| &item.value)
    }
    pub(super) fn null_label(&self) -> Option<&str> {
        self.null_item
            .as_ref()
            .and_then(|item| item.label.as_deref())
    }
    pub(super) fn is_null(&self, value: &T) -> bool {
        self.null_value() == Some(value)
    }
    pub(super) fn last_selected_value<'a>(
        &'a self,
        selection: &'a SelectSelection<T>,
    ) -> Option<&'a T> {
        match selection {
            SelectSelection::Single(value) => value.as_ref().or(self.null_value()),
            SelectSelection::Multiple(values) => values.last(),
        }
    }
    pub(super) fn serialize_value(&self, value: &T) -> String {
        if self.is_null(value) {
            String::new()
        } else {
            (self.submission)(value)
        }
    }
    pub(super) fn has_selected_value(&self, selection: &SelectSelection<T>) -> bool {
        match selection {
            SelectSelection::Single(value) => value
                .as_ref()
                .is_some_and(|value| !self.serialize_value(value).is_empty()),
            SelectSelection::Multiple(values) => !values.is_empty(),
        }
    }
    pub(super) fn display_selection(
        &self,
        selection: &SelectSelection<T>,
        label: impl Fn(&T) -> String,
    ) -> String {
        if matches!(selection, SelectSelection::Single(None)) {
            return self.null_label().unwrap_or_default().to_owned();
        }
        selection
            .values()
            .iter()
            .map(|value| {
                if self.is_null(value) {
                    self.null_label().unwrap_or_default().to_owned()
                } else {
                    label(value)
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    }
    pub(super) fn available(&self) -> bool {
        !self.disabled.get_val() && !self.read_only.get_val()
    }
    pub(super) fn matches_value(&self, item: &T, selected: &T) -> bool {
        if let Some(null) = self.null_value() {
            let (item_null, selected_null) = (item == null, selected == null);
            if item_null || selected_null {
                return item_null && selected_null;
            }
        }
        (self.equal)(item, selected)
    }
    pub(super) fn selected(&self, item: &T) -> bool {
        let selection = self.value.get_ref();
        match &*selection {
            SelectSelection::Single(value) => value
                .as_ref()
                .or(self.null_value())
                .is_some_and(|selected| self.matches_value(item, selected)),
            SelectSelection::Multiple(values) => values
                .iter()
                .any(|selected| self.matches_value(item, selected)),
        }
    }
    pub(super) fn choosing(&self, value: T) -> SelectSelection<T> {
        match self.value.get_ref().clone() {
            SelectSelection::Single(_) => {
                SelectSelection::Single((!self.is_null(&value)).then_some(value))
            }
            SelectSelection::Multiple(mut values) => {
                let previous_len = values.len();
                values.retain(|selected| !self.matches_value(&value, selected));
                if values.len() == previous_len {
                    values.push(value);
                }
                SelectSelection::Multiple(values)
            }
        }
    }
    /// Every route crosses one transaction. User callbacks may publish even an equal value;
    /// its revision wins over the default commit, including publications from other observers.
    pub(super) fn propose(
        &self,
        next: SelectSelection<T>,
        cause: Proposal,
        valid: impl Fn() -> bool,
        accept: impl FnOnce(&SelectSelection<T>) -> anyhow::Result<bool>,
    ) -> anyhow::Result<bool> {
        let permitted = || cause == Proposal::Collection || self.available();
        if !valid() || !permitted() {
            return Ok(false);
        }
        let revision = self.value.revision();
        if !accept(&next)? || !valid() || !permitted() {
            return Ok(false);
        }
        if !self.controlled_value && self.value.revision() == revision {
            self.value.set_if_changed(next);
        }
        Ok(true)
    }
}
impl<T: Clone + PartialEq + ToString + 'static> SelectState<T> {
    pub fn new(value: Option<T>) -> Self {
        Self {
            custom_label: false,
            ..Self::single_with(value, T::to_string)
        }
    }
    pub fn multiple(values: Vec<T>) -> Self {
        Self {
            custom_label: false,
            ..Self::multiple_with(values, T::to_string)
        }
    }
    pub fn controlled(value: State<SelectSelection<T>>) -> Self {
        Self {
            custom_label: false,
            ..Self::controlled_with(value, T::to_string)
        }
    }
}
impl Default for SelectState<String> {
    fn default() -> Self {
        Self::new(None)
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectChangeReason {
    TriggerPress,
    OutsidePress,
    EscapeKey,
    WindowResize,
    ItemPress,
    FocusOut,
    ListNavigation,
    CancelOpen,
    #[default]
    None,
}
pub struct SelectChangeEvent {
    pub reason: SelectChangeReason,
    pub source: Option<ActivationSource>,
    canceled: bool,
}
impl SelectChangeEvent {
    pub(super) fn new(reason: SelectChangeReason, source: Option<ActivationSource>) -> Self {
        Self {
            reason,
            source,
            canceled: false,
        }
    }
    pub fn cancel(&mut self) {
        self.canceled = true;
    }
    pub fn is_canceled(&self) -> bool {
        self.canceled
    }
}
pub type SelectValueHandler<T> =
    Rc<dyn Fn(&SelectSelection<T>, &mut SelectChangeEvent) -> anyhow::Result<()>>;
pub type SelectOpenHandler = Rc<dyn Fn(bool, &mut SelectChangeEvent) -> anyhow::Result<()>>;
pub struct SelectEvents<T: Clone + PartialEq + 'static = String> {
    pub on_value_change: Option<SelectValueHandler<T>>,
    pub on_open_change: Option<SelectOpenHandler>,
    pub on_open_change_complete: Option<Rc<dyn Fn(bool) -> anyhow::Result<()>>>,
}
impl<T: Clone + PartialEq + 'static> Clone for SelectEvents<T> {
    fn clone(&self) -> Self {
        Self {
            on_value_change: self.on_value_change.clone(),
            on_open_change: self.on_open_change.clone(),
            on_open_change_complete: self.on_open_change_complete.clone(),
        }
    }
}
impl<T: Clone + PartialEq + 'static> Default for SelectEvents<T> {
    fn default() -> Self {
        Self {
            on_value_change: None,
            on_open_change: None,
            on_open_change_complete: None,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    #[test]
    fn custom_display_labels_do_not_replace_default_submitted_values() {
        for state in [
            SelectState::single_with(Some("apple".to_owned()), |_| "Apple display".into()),
            SelectState::multiple_with(vec!["apple".to_owned()], |_| "Apple display".into()),
            SelectState::controlled_with(
                State::new(SelectSelection::Single(Some("apple".to_owned()))),
                |_| "Apple display".into(),
            ),
        ] {
            assert_eq!(
                (state.submission)(&"apple".to_owned()),
                "apple",
                "itemToStringLabel must not become itemToStringValue"
            );
            assert_eq!(state.display_value(), "Apple display");
        }
        let empty = SelectState::single_with(Some(String::new()), |_| "Empty choice".into());
        assert_eq!((empty.submission)(&String::new()), "");
    }
    #[test]
    fn typed_single_and_multiple_values_preserve_order_and_custom_equality() {
        let state = SelectState::multiple(vec!["A".to_owned(), "b".to_owned(), "a".to_owned()])
            .with_comparison(|a, b| a.eq_ignore_ascii_case(b));
        assert!(state.selected(&"a".to_owned()));
        assert_eq!(
            state.choosing("a".to_owned()),
            SelectSelection::Multiple(vec!["b".to_owned()])
        );
        assert_eq!(
            state.choosing("c".to_owned()),
            SelectSelection::Multiple(vec![
                "A".to_owned(),
                "b".to_owned(),
                "a".to_owned(),
                "c".to_owned()
            ])
        );
    }
    #[test]
    fn custom_comparison_receives_the_registered_item_before_the_selected_projection() {
        #[derive(Clone, Debug, PartialEq)]
        struct Value {
            item: bool,
            key: &'static str,
        }
        let item = Value {
            item: true,
            key: "b",
        };
        let projected = Value {
            item: false,
            key: "b",
        };
        let other = Value {
            item: false,
            key: "a",
        };
        let comparison = |item: &Value, selected: &Value| item.item && item.key == selected.key;
        let label = |value: &Value| value.key.to_owned();
        let single = SelectState::with_serializers(
            SelectSelection::Single(Some(projected.clone())),
            label,
            label,
        )
        .with_comparison(comparison);
        assert!(single.selected(&item));
        let multiple = SelectState::with_serializers(
            SelectSelection::Multiple(vec![projected.clone(), other.clone(), projected]),
            label,
            label,
        )
        .with_comparison(comparison);
        assert!(multiple.selected(&item));
        assert_eq!(
            multiple.choosing(item),
            SelectSelection::Multiple(vec![other])
        );
    }
    #[test]
    fn single_null_is_selected_and_preserves_the_empty_value_on_activation() {
        let state = SelectState::with_serializers(
            SelectSelection::Single(None::<Option<&str>>),
            |value| value.expect("null bypasses the label projection").into(),
            |value| value.expect("null bypasses the wire projection").into(),
        )
        .with_null_item(None, Some("No preference"))
        .with_comparison(|item, selected| {
            item.expect("null bypasses the comparator")
                == selected.expect("null bypasses the comparator")
        });

        assert!(state.selected(&None));
        assert!(!state.selected(&Some("alpha")));
        assert_eq!(state.choosing(None), SelectSelection::Single(None));
        assert_eq!(state.display_value(), "No preference");
    }

    #[test]
    fn controlled_cancel_error_disable_and_retirement_do_not_default_commit() {
        let state = SelectState::new(Some(1));
        assert!(
            !state
                .propose(
                    SelectSelection::Single(Some(2)),
                    Proposal::Input,
                    || true,
                    |_| Ok(false)
                )
                .unwrap()
        );
        assert!(
            state
                .propose(
                    SelectSelection::Single(Some(2)),
                    Proposal::Input,
                    || true,
                    |_| anyhow::bail!("veto")
                )
                .is_err()
        );
        assert_eq!(*state.value.get_ref(), SelectSelection::Single(Some(1)));
        let live = Cell::new(true);
        assert!(
            !state
                .propose(
                    SelectSelection::Single(Some(2)),
                    Proposal::Input,
                    || live.get(),
                    |_| {
                        live.set(false);
                        Ok(true)
                    }
                )
                .unwrap()
        );
        state.disabled.set(true);
        assert!(
            !state
                .propose(
                    SelectSelection::Single(Some(2)),
                    Proposal::Input,
                    || true,
                    |_| panic!("disabled callback")
                )
                .unwrap()
        );
        state.disabled.set(false);
        state.read_only.set(true);
        assert!(
            !state
                .propose(
                    SelectSelection::Single(Some(2)),
                    Proposal::Input,
                    || true,
                    |_| panic!("readonly callback")
                )
                .unwrap()
        );
        let value = State::new(SelectSelection::Single(Some(7)));
        let controlled = SelectState::controlled(value.clone());
        assert!(
            controlled
                .propose(
                    SelectSelection::Single(Some(8)),
                    Proposal::Input,
                    || true,
                    |_| Ok(true)
                )
                .unwrap()
        );
        assert_eq!(*value.get_ref(), SelectSelection::Single(Some(7)));
    }
    #[test]
    fn explicit_reentrant_publications_including_equal_values_supersede_the_proposal() {
        let state = SelectState::new(Some(1));
        state
            .propose(
                SelectSelection::Single(Some(2)),
                Proposal::Input,
                || true,
                |_| {
                    state.value.set(SelectSelection::Single(Some(1)));
                    Ok(true)
                },
            )
            .unwrap();
        assert_eq!(*state.value.get_ref(), SelectSelection::Single(Some(1)));
        state
            .propose(
                SelectSelection::Single(Some(2)),
                Proposal::Input,
                || true,
                |_| {
                    state.value.set(SelectSelection::Single(Some(9)));
                    Ok(true)
                },
            )
            .unwrap();
        assert_eq!(*state.value.get_ref(), SelectSelection::Single(Some(9)));
    }
    #[test]
    fn objects_have_independent_display_submission_and_native_typed_equality() {
        #[derive(Clone, PartialEq)]
        struct Object {
            key: u32,
            name: &'static str,
        }
        let state = SelectState::with_serializers(
            SelectSelection::Single(Some(Object {
                key: 3,
                name: "Cash",
            })),
            |v| v.name.to_owned(),
            |v| v.key.to_string(),
        );
        assert_eq!(state.display_value(), "Cash");
        assert_eq!(
            (state.submission)(state.value.get_ref().values().first().unwrap()),
            "3"
        );
    }
}
