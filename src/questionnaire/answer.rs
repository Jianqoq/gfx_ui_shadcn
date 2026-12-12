use super::{
    QuestionnaireAnswerSnapshot, QuestionnaireChoiceChange, QuestionnaireChoiceHandler,
    QuestionnaireInputValidator, QuestionnaireStatus, item::Item,
};
use crate::{bindings::Bindings, text_field::Mode};
use gfx_ui::{
    ids::ElementId,
    var::{State, StateCell},
};
use std::{
    cell::Cell,
    rc::{Rc, Weak},
};

// Questionnaire uses JS String.trim() for answer presence. Rust's Unicode whitespace
// includes NEL and omits the byte order mark. Neither rule should alter the submitted text.
pub(super) fn has_input(value: &str) -> bool {
    value
        .chars()
        .any(|c| c == '\u{85}' || (c != '\u{feff}' && !c.is_whitespace()))
}

pub(super) enum Value {
    Choice {
        value: String,
        checked: Option<StateCell<bool>>,
        default_checked: bool,
        on_change: Option<QuestionnaireChoiceHandler>,
    },
    Input {
        value: State<String>,
        mode: Mode,
        controlled: bool,
        filled: Cell<bool>,
        default_value: String,
        validate: Option<QuestionnaireInputValidator>,
        report: StateCell<Option<&'static str>>,
    },
}
impl Value {
    pub fn controlled(&self) -> Option<bool> {
        match self {
            Self::Choice { checked, .. } => checked.as_ref().map(StateCell::get_val),
            Self::Input {
                filled, controlled, ..
            } => controlled.then(|| filled.get()),
        }
    }
    pub fn controlled_update(&self, previous: Option<&Value>) -> Option<bool> {
        let selected = self.controlled()?;
        // The official input effect depends on the controlled string itself. A replacement
        // draft can become the active answer even when both drafts are nonempty.
        let unchanged = match (self, previous) {
            (
                Self::Input { value, .. },
                Some(Self::Input {
                    value: old,
                    controlled: true,
                    ..
                }),
            ) => *value.get_ref() == *old.get_ref(),
            _ => previous.and_then(Self::controlled) == Some(selected),
        };
        (!unchanged).then_some(selected)
    }
    pub fn default_selected(&self) -> bool {
        match self {
            Self::Choice {
                default_checked, ..
            } => *default_checked,
            Self::Input { default_value, .. } => has_input(default_value),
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
            // Owned edits are already sanitized by Input. External assignments still
            // need the editor's assignment rules (notably URL and email whitespace).
            Self::Input {
                value,
                mode,
                controlled: true,
                ..
            } => mode.source(&value.get_ref()),
            Self::Input { value, .. } => value.get_ref().clone(),
        }
    }
    pub fn input_filled(&self) -> bool {
        matches!(self, Self::Input { value, .. } if has_input(&value.get_ref()))
    }
    pub fn input_marked_filled(&self) -> bool {
        matches!(self, Self::Input { filled, .. } if filled.get())
    }
    pub fn dismiss_report(&self) {
        if let Self::Input { report, .. } = self {
            report.set_if_changed(None);
        }
    }
    pub fn report_validity(&self) -> bool {
        let Self::Input {
            mode,
            validate,
            report,
            ..
        } = self
        else {
            return true;
        };
        if *mode == Mode::SingleLine && validate.is_none() {
            return true;
        }
        let entry = self.entry();
        // reportValidity() explains the first failed constraint without marking the
        // whole question unanswered. Never expose the actual draft in that report.
        let reason = mode.type_mismatch(&entry).or_else(|| {
            validate
                .as_ref()
                .is_some_and(|check| !check(&entry))
                .then_some("Enter a valid value")
        });
        report.set_if_changed(reason);
        reason.is_none()
    }
    pub fn reset(&self, attached: bool) {
        self.dismiss_report();
        if let Self::Input {
            value,
            controlled: false,
            filled,
            default_value,
            ..
        } = self
        {
            // Only named inputs belong to the form at reset time. The source resets
            // data-filled for every input, even when a detached draft stays visible.
            if attached {
                value.set(default_value.clone());
            }
            filled.set(has_input(default_value));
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
            Value::Input { value, .. } => {
                let watch = value.watch(move || {
                    if let Some(answer) = weak.upgrade()
                        && let Some(item) = answer.live_item()
                        && let Value::Input {
                            value,
                            filled,
                            controlled,
                            ..
                        } = &answer.value
                    {
                        answer.value.dismiss_report();
                        let present = has_input(&value.get_ref());
                        filled.set(present);
                        item.select(answer.id, present, !*controlled || present);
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
