use super::{
    QuestionnaireAnswerSnapshot, QuestionnaireChoiceChange, QuestionnaireChoiceHandler,
    QuestionnaireInputValidator, QuestionnaireStatus, item::Item,
};
use crate::bindings::Bindings;
use gfx_ui::{
    ids::ElementId,
    var::{State, StateCell},
};
use std::{
    cell::Cell,
    rc::{Rc, Weak},
};

#[derive(Clone)]
pub(super) enum Value {
    Choice {
        value: String,
        checked: Option<StateCell<bool>>,
        default_checked: bool,
        on_change: Option<QuestionnaireChoiceHandler>,
    },
    Input {
        value: State<String>,
        controlled: bool,
        default_value: String,
        validate: Option<QuestionnaireInputValidator>,
    },
}
impl Value {
    pub fn controlled(&self) -> Option<bool> {
        match self {
            Self::Choice { checked, .. } => checked.as_ref().map(StateCell::get_val),
            Self::Input {
                value, controlled, ..
            } => controlled.then(|| !value.get_ref().trim().is_empty()),
        }
    }
    pub fn default_selected(&self) -> bool {
        match self {
            Self::Choice {
                default_checked, ..
            } => *default_checked,
            Self::Input { default_value, .. } => !default_value.trim().is_empty(),
        }
    }
    pub fn is_input(&self) -> bool {
        matches!(self, Self::Input { .. })
    }
    pub fn choice_value(&self) -> Option<&str> {
        match self {
            Self::Choice { value, .. } => Some(value),
            Self::Input { .. } => None,
        }
    }
    pub fn entry(&self) -> String {
        match self {
            Self::Choice { value, .. } => value.clone(),
            Self::Input { value, .. } => {
                crate::text_field::Mode::SingleLine.source(&value.get_ref())
            }
        }
    }
    pub fn input_filled(&self) -> bool {
        matches!(self, Self::Input { value, .. } if !value.get_ref().trim().is_empty())
    }
    pub fn valid(&self) -> bool {
        match self {
            Self::Input {
                value,
                validate: Some(validate),
                ..
            } => validate(&value.get_ref()),
            _ => true,
        }
    }
    pub fn reset(&self) {
        if let Self::Input {
            value,
            controlled: false,
            default_value,
            ..
        } = self
        {
            value.set_if_changed(default_value.clone());
        }
    }
}

pub(super) struct Answer {
    pub id: ElementId,
    pub item: Weak<Item>,
    pub value: Value,
    pub disabled: StateCell<bool>,
    pub view: StateCell<QuestionnaireAnswerSnapshot>,
    pub tab_stop: StateCell<bool>,
    pub required: StateCell<bool>,
    alive: Cell<bool>,
    bindings: Bindings,
}
impl Answer {
    pub fn new(
        item: &Rc<Item>,
        id: ElementId,
        disabled: StateCell<bool>,
        value: Value,
    ) -> Rc<Self> {
        Rc::new(Self {
            id,
            item: Rc::downgrade(item),
            value,
            disabled,
            view: StateCell::new(QuestionnaireAnswerSnapshot::default()),
            tab_stop: StateCell::new(false),
            required: StateCell::new(false),
            alive: Cell::new(true),
            bindings: Bindings::default(),
        })
    }
    pub fn live_item(&self) -> Option<Rc<Item>> {
        self.alive
            .get()
            .then(|| self.item.upgrade())
            .flatten()
            .filter(|item| item.owns(self))
    }
    pub fn listen(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        self.bindings.watch(&self.disabled, move |_| {
            if let Some(item) = weak.upgrade().and_then(|answer| answer.live_item()) {
                item.changed();
            }
        });
        let weak = Rc::downgrade(self);
        match &self.value {
            Value::Choice {
                checked: Some(source),
                ..
            } => {
                let watch = source.watch(move |checked| {
                    if let Some(answer) = weak.upgrade()
                        && let Some(item) = answer.live_item()
                    {
                        item.select(answer.id, checked, checked);
                    }
                });
                self.bindings.on_retire(move || drop(watch));
            }
            Value::Input {
                value, controlled, ..
            } => {
                let value = value.clone();
                let current = value.clone();
                let controlled = *controlled;
                let watch = value.watch(move || {
                    if let Some(answer) = weak.upgrade()
                        && let Some(item) = answer.live_item()
                    {
                        let filled = !current.get_ref().trim().is_empty();
                        item.select(answer.id, filled, !controlled || filled);
                    }
                });
                self.bindings.on_retire(move || drop(watch));
            }
            _ => {}
        }
    }
    pub fn retire(&self) {
        if self.alive.replace(false) {
            self.bindings.clear();
            if let Some(item) = self.item.upgrade() {
                item.remove_answer(self);
            }
        }
    }
    pub fn activate(&self) -> anyhow::Result<()> {
        let Some(item) = self.live_item() else {
            return Ok(());
        };
        let Value::Choice {
            checked, on_change, ..
        } = &self.value
        else {
            return Ok(());
        };
        let item_view = item.view.get_val();
        let answer_view = self.view.get_val();
        if !item_view.active
            || answer_view.disabled
            || (!item_view.multiple && answer_view.selected)
        {
            return Ok(());
        }
        let before = checked.as_ref().map(StateCell::get_val);
        let next = !answer_view.selected;
        let mut change = QuestionnaireChoiceChange {
            checked: next,
            canceled: false,
        };
        if let Some(handler) = on_change {
            handler(&mut change)?;
        }
        if !change.canceled
            && self.live_item().is_some()
            && (before.is_none()
                || (item.status() == QuestionnaireStatus::Skipped && before == Some(next)))
        {
            item.select(self.id, next, true);
        }
        Ok(())
    }
}

pub(super) struct AnswerLease(pub Rc<Answer>);
impl Drop for AnswerLease {
    fn drop(&mut self) {
        self.0.retire();
    }
}
