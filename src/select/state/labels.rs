//! Root-owned option labels stay independent of mounted rows and the selection comparator.
use super::{SelectSelection, SelectState, State};

/// One entry in the declared Select labels, in lookup order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectItemLabel<T> {
    pub value: T,
    /// An absent label falls back to the value. An empty label is rendered as empty text.
    pub label: Option<String>,
}

impl<T> SelectItemLabel<T> {
    pub fn new(value: T, label: impl Into<String>) -> Self {
        Self {
            value,
            label: Some(label.into()),
        }
    }
}

impl<T: Clone + PartialEq + 'static> SelectState<T> {
    /// Supply labels for the Value before any option rows are mounted.
    /// Publishing new entries updates the label without changing the selection or open state.
    pub fn with_items(mut self, items: State<Vec<SelectItemLabel<T>>>) -> Self {
        self.items = Some(items);
        self
    }

    pub fn display_value(&self) -> String {
        let selection = self.value.get_ref().clone();
        self.display_selection(&selection)
    }

    pub(in crate::select) fn display_selection(&self, selection: &SelectSelection<T>) -> String {
        if matches!(selection, SelectSelection::Single(None)) {
            return self.null_label().unwrap_or_default();
        }
        selection
            .values()
            .iter()
            .map(|value| {
                if self.is_null(value) {
                    self.null_label().unwrap_or_default()
                } else if !self.custom_label
                    && let Some(label) = self.declared_label(value)
                {
                    label
                } else {
                    (self.label)(value)
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn declared_label(&self, value: &T) -> Option<String> {
        self.items
            .as_ref()?
            .get_ref()
            .iter()
            .find(|item| &item.value == value)?
            .label
            .clone()
    }

    fn null_label(&self) -> Option<String> {
        let item = self.null_item.as_ref()?;
        self.declared_label(&item.value)
            .or_else(|| item.label.clone())
    }

    pub(in crate::select) fn has_null_label(&self) -> bool {
        self.null_item.as_ref().is_some_and(|null| {
            null.label.is_some()
                || self.items.as_ref().is_some_and(|items| {
                    items
                        .get_ref()
                        .iter()
                        .any(|item| item.value == null.value && item.label.is_some())
                })
        })
    }
}
