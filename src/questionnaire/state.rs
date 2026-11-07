use crate::form::FormData;
use gfx_ui::var::State;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum QuestionnaireStatus {
    #[default]
    Unanswered,
    Answered,
    Skipped,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuestionnaireShortcuts {
    Letters,
    Numbers,
}
impl QuestionnaireShortcuts {
    pub(super) fn at(self, index: usize) -> Option<char> {
        match self {
            Self::Letters if index < 26 => Some(char::from(b'A' + index as u8)),
            Self::Numbers if index < 9 => Some(char::from(b'1' + index as u8)),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QuestionnaireChoiceDefinition {
    pub value: String,
    pub disabled: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QuestionnaireItemDefinition {
    pub name: String,
    pub disabled: bool,
    pub required: bool,
    pub choices: Vec<QuestionnaireChoiceDefinition>,
}

#[derive(Clone, Default)]
pub struct QuestionnaireProps {
    /// Defines step and shortcut order. Without definitions, native tree order is used.
    pub items: Option<Vec<QuestionnaireItemDefinition>>,
    pub default_item: Option<String>,
    /// An application-owned current step. Navigation proposes names through on_item_change.
    pub item: Option<State<Option<String>>>,
    pub shortcuts: Option<QuestionnaireShortcuts>,
    /// Enable the application-supplied input constraints in addition to answer validation.
    pub native_validation: bool,
}

pub type QuestionnaireItemChangeHandler = Rc<dyn Fn(&str) -> anyhow::Result<()>>;
pub type QuestionnaireSubmitHandler = Rc<dyn Fn(&FormData) -> anyhow::Result<()>>;
pub type QuestionnaireResetHandler = Rc<dyn Fn() -> anyhow::Result<bool>>;
pub type QuestionnaireStatusHandler = Rc<dyn Fn(QuestionnaireStatus)>;
pub type QuestionnaireInputValidator = Rc<dyn Fn(&str) -> bool>;
pub type QuestionnaireChoiceHandler =
    Rc<dyn Fn(&mut QuestionnaireChoiceChange) -> anyhow::Result<()>>;

#[derive(Clone, Default)]
pub struct QuestionnaireEvents {
    pub on_item_change: Option<QuestionnaireItemChangeHandler>,
    pub on_submit: Option<QuestionnaireSubmitHandler>,
    /// Return false to cancel the reset.
    pub on_reset: Option<QuestionnaireResetHandler>,
}

pub struct QuestionnaireChoiceChange {
    pub checked: bool,
    pub(super) canceled: bool,
}
impl QuestionnaireChoiceChange {
    pub fn cancel(&mut self) {
        self.canceled = true;
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QuestionnaireSnapshot {
    /// One-based progress. Zero means there is no valid current step.
    pub current: usize,
    pub total: usize,
    pub first: bool,
    pub last: bool,
    pub required: Option<bool>,
    pub status: Option<QuestionnaireStatus>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QuestionnaireItemSnapshot {
    pub active: bool,
    pub disabled: bool,
    pub first: bool,
    pub last: bool,
    pub invalid: bool,
    pub required: bool,
    pub multiple: bool,
    pub status: QuestionnaireStatus,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QuestionnaireAnswerSnapshot {
    pub disabled: bool,
    pub invalid: bool,
    pub selected: bool,
    pub filled: bool,
    pub multiple: bool,
    pub shortcut: Option<char>,
}
