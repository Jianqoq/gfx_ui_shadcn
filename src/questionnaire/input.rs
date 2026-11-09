use super::{
    QuestionnaireAnswerSnapshot, QuestionnaireInputValidator, QuestionnaireItemContext,
    answer::{Answer, Value},
};
use crate::{
    bindings::Bindings,
    input::{Input, InputEvents, InputProps, InputState},
    owner::Owner,
    text_field::{Mode, TextChangeHandler},
    theme::Theme,
};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    layout::StyleExt,
    lib::taffy::LengthPercentageAuto,
    macros::component,
    semantics::SemanticTargets,
    var::{State, StateCell},
};
use std::rc::Rc;

#[derive(Clone, Default)]
pub struct QuestionnaireInputProps<'a> {
    pub accessible_name: &'a str,
    pub placeholder: &'a str,
    pub default_value: &'a str,
    /// A controlled value is changed only by its owner in response to on_change.
    pub value: Option<&'a State<String>>,
    pub disabled: Option<&'a StateCell<bool>>,
    pub on_change: Option<TextChangeHandler>,
    /// Used when native_validation is enabled and this input contributes to the answer.
    pub validate: Option<QuestionnaireInputValidator>,
}

#[component(hierarchy:root,initialize:initialize)]
pub struct QuestionnaireInput {
    #[child]
    pub root: Input,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    answer: Option<Rc<Answer>>,
    #[default(None)]
    owner: Option<Owner>,
}
impl QuestionnaireInput {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.owner = Some(Owner::new(ctx, self.root.as_ref(), "QuestionnaireInput")?);
        self.bindings.attach(ctx, self.id())
    }
    pub fn snapshot(&self) -> Option<QuestionnaireAnswerSnapshot> {
        self.answer.as_ref().map(|answer| answer.view.get_val())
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
        let default_value = Mode::SingleLine.source(props.default_value);
        let controlled = props.value.is_some();
        let value = if let Some(value) = props.value {
            value.clone()
        } else if let Some(answer) = &self.answer
            && answer.item.ptr_eq(&Rc::downgrade(&item))
            && let Value::Input {
                value,
                controlled: false,
                ..
            } = &answer.value
        {
            value.clone()
        } else {
            State::new(default_value.clone())
        };
        let answer = Answer::new(
            &item,
            self.id(),
            props.disabled.cloned().unwrap_or_default(),
            Value::Input {
                value: value.clone(),
                controlled,
                default_value: default_value.clone(),
                validate: props.validate,
            },
        );
        item.register(ctx, &answer)?;
        if let Some(previous) = self.answer.replace(answer.clone()) {
            previous.retire();
        }
        self.bindings.clear();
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
        self.root.configure(
            ctx,
            theme,
            &InputState {
                value,
                default_value: State::new(default_value),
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
                    let Some(model) = weak.upgrade() else {
                        return Ok(false);
                    };
                    model.key(ctx, id, event.key, event.modifiers, event.repeat)
                })),
                ..Default::default()
            },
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
        self.root
            .root
            .root
            .min_height(&height)
            .semantic_described_by(SemanticTargets::computed(move || {
                descriptions.get_ref().clone()
            }));
        let focus = self.root.interaction_handle();
        self.bindings
            .watch(&answer.tab_stop, move |stop| focus.set_tab_stop(stop));
        Ok(())
    }
}
