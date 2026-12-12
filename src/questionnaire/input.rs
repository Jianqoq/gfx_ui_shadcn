mod report;

use super::{
    QuestionnaireAnswerSnapshot, QuestionnaireInputValidator, QuestionnaireItemContext,
    answer::{Answer, Value, has_input},
};
use crate::{
    bindings::Bindings,
    input::{Input, InputEvents, InputProps, InputState, InputType},
    owner::Owner,
    text_field::{Mode, TextChangeHandler},
    theme::Theme,
};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    elements::{Rect, Text},
    input::{Key, NamedKey},
    layout::StyleExt,
    lib::taffy::LengthPercentageAuto,
    macros::component,
    semantics::SemanticTargets,
    var::{State, StateCell},
};
use std::rc::{Rc, Weak};

#[derive(Clone, Default)]
pub struct QuestionnaireInputProps<'a> {
    pub accessible_name: &'a str,
    pub placeholder: &'a str,
    pub default_value: &'a str,
    /// Matches the typed single-line Input, including native email and URL constraints.
    pub kind: InputType,
    /// Password presentation protects selection and automation while keeping the form value.
    pub obscured: StateCell<bool>,
    /// A controlled value is changed only by its owner in response to on_change.
    pub value: Option<&'a State<String>>,
    pub disabled: Option<&'a StateCell<bool>>,
    pub on_change: Option<TextChangeHandler>,
    /// Used when native_validation is enabled and this input contributes to the answer.
    pub validate: Option<QuestionnaireInputValidator>,
}

#[component(hierarchy:root {report {bubble {sign {mark} reason}}},initialize:initialize,prepare:prepare)]
pub struct QuestionnaireInput {
    #[child]
    pub root: Input,
    #[child]
    #[portal]
    report: Rect,
    #[child]
    bubble: Rect,
    #[child]
    sign: Rect,
    #[child]
    mark: Text,
    #[child]
    reason: Text,
    #[default(StateCell::new(false))]
    above: StateCell<bool>,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(Weak::new())]
    answer: Weak<Answer>,
    #[default(None)]
    owner: Option<Owner>,
}
impl QuestionnaireInput {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.initialize_report();
        self.owner = Some(Owner::new(ctx, self.root.as_ref(), "QuestionnaireInput")?);
        self.bindings.attach(ctx, self.id())
    }
    pub fn snapshot(&self) -> Option<QuestionnaireAnswerSnapshot> {
        self.answer.upgrade().map(|answer| answer.view.get_val())
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        question: &QuestionnaireItemContext,
        props: QuestionnaireInputProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        if props.accessible_name.trim().is_empty() {
            return Err(anyhow::anyhow!("QuestionnaireInput requires an accessible name").into());
        }
        let item = question.item()?;
        item.owner.validate(ctx)?;
        self.owner.as_ref().unwrap().validate(ctx)?;
        let model = item
            .model
            .upgrade()
            .ok_or_else(|| anyhow::anyhow!("Questionnaire has retired"))?;
        let mode = Mode::for_input(props.kind);
        let default_value = mode.source(props.default_value);
        let controlled = props.value.is_some();
        let (value, filled) = if let Some(value) = props.value {
            (value.clone(), has_input(&value.get_ref()))
        } else if let Some(answer) = self.answer.upgrade()
            && answer.item.ptr_eq(&Rc::downgrade(&item))
            && let Value::Input {
                value,
                mode: previous_mode,
                controlled: false,
                filled,
                ..
            } = &answer.value
        {
            let draft = if mode == *previous_mode {
                value.clone()
            } else {
                State::new(mode.source(&value.get_ref()))
            };
            (draft, filled.get())
        } else {
            (State::new(default_value.clone()), has_input(&default_value))
        };
        let report = StateCell::new(None);
        let answer = Answer::new(
            &item,
            self.id(),
            props.disabled.cloned().unwrap_or_default(),
            Value::Input {
                value: value.clone(),
                mode,
                controlled,
                filled: filled.into(),
                default_value: default_value.clone(),
                validate: props.validate,
                report: report.clone(),
            },
        );
        item.register(ctx, &answer, &self.bindings)?;
        self.answer = Rc::downgrade(&answer);
        let view = answer.view.clone();
        let invalid = self
            .bindings
            .cell([view.dependency()], move || view.get_val().invalid);
        let view = answer.view.clone();
        let disabled = self
            .bindings
            .cell([view.dependency()], move || view.get_val().disabled);
        let weak = Rc::downgrade(&model);
        let id = self.id();
        let change = props.on_change;
        let dismiss = report.clone();
        self.root.configure_typed(
            ctx,
            theme,
            &InputState {
                value,
                default_value: State::new(default_value),
                obscured: props.obscured,
                disabled: disabled.as_state().clone(),
                invalid: invalid.as_state().clone(),
                ..Default::default()
            },
            InputProps {
                accessible_name: props.accessible_name,
                placeholder: props.placeholder,
            },
            InputEvents {
                on_change: Some(Rc::new(move |event| {
                    if let Some(handler) = &change {
                        handler(event)?;
                    }
                    if controlled {
                        event.cancel();
                    }
                    Ok(())
                })),
                on_key_down: Some(Rc::new(move |ctx, event| {
                    if event.composing {
                        return Ok(false);
                    }
                    if *event.key == Key::Named(NamedKey::Escape) && dismiss.get_val().is_some() {
                        dismiss.set(None);
                        return Ok(true);
                    }
                    let Some(model) = weak.upgrade() else {
                        return Ok(false);
                    };
                    model.key(ctx, id, event.key, event.modifiers, event.repeat)
                })),
                ..Default::default()
            },
            props.kind,
        )?;
        // The pinned Input part authors selection:bg-primary and
        // selection:text-primary-foreground; generic Input keeps its own defaults.
        let selection = self.root.root.text.selection_handle();
        self.bindings.watch(&theme.tokens, move |tokens| {
            selection.color_state().set(Brush::Solid(tokens.primary));
            selection
                .foreground_state()
                .set(Some(Brush::Solid(tokens.primary_foreground)));
        });
        let narrow = model.narrow.clone();
        let height = self.bindings.cell([narrow.dependency()], move || {
            LengthPercentageAuto::length(if narrow.get_val() { 44.0 } else { 0.0 })
        });
        let descriptions = item.descriptions.clone();
        let shown = self.bind_report(theme, report)?;
        let report_id = self.bubble.id();
        self.root
            .root
            .root
            .min_height(&height)
            .semantic_described_by(SemanticTargets::computed(move || {
                let mut targets = descriptions.get_ref().clone();
                if shown.get_val() {
                    targets.push(report_id);
                }
                targets
            }));
        let focus = self.root.interaction_handle();
        self.bindings
            .watch(&answer.tab_stop, move |stop| focus.set_tab_stop(stop));
        Ok(())
    }
}
