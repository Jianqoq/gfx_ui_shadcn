//! Logical field values and validation use one registration per field, independently of FormData.
use gfx_ui::build::BuildContext;
use std::{any::Any, collections::BTreeMap, rc::Rc};

/// Timing of validation driven by a native Base field.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ValidationMode {
    #[default]
    OnSubmit,
    OnBlur,
    OnChange,
}

/// Named logical values. Checkbox groups expose one ordered Vec<String> through this view.
#[derive(Clone, Default)]
pub struct FormFieldValues(BTreeMap<String, Rc<dyn Any>>);

impl FormFieldValues {
    pub fn get<T: 'static>(&self, name: &str) -> Option<&T> {
        self.0.get(name)?.downcast_ref()
    }

    pub(super) fn insert(&mut self, name: String, value: Rc<dyn Any>) {
        self.0.insert(name, value);
    }
}

type Read = Rc<dyn Fn() -> Option<(String, Rc<dyn Any>)>>;
type Commit = Rc<dyn Fn(&BuildContext, &FormFieldValues) -> anyhow::Result<()>>;

#[derive(Clone)]
pub(super) struct Registration {
    pub(super) value: Read,
    pub(super) commit: Commit,
}

impl Registration {
    pub fn new(
        value: impl Fn() -> Option<(String, Rc<dyn Any>)> + 'static,
        commit: impl Fn(&BuildContext, &FormFieldValues) -> anyhow::Result<()> + 'static,
    ) -> Self {
        Self {
            value: Rc::new(value),
            commit: Rc::new(commit),
        }
    }
}
