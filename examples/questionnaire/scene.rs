use super::Case;
use gfx_ui_shadcn::{
    gfx_ui::{
        Command,
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        var::{State, StateCell},
    },
    input::InputType,
    questionnaire::*,
    theme::Theme,
};
use std::rc::Rc;

#[component(hierarchy:root {title description choices {market limit stop} other error})]
struct Execution {
    #[child]
    root: QuestionnaireItem,
    #[child]
    title: QuestionnaireTitle,
    #[child]
    description: QuestionnaireDescription,
    #[child]
    choices: QuestionnaireChoices,
    #[child]
    market: QuestionnaireChoice,
    #[child]
    limit: QuestionnaireChoice,
    #[child]
    stop: QuestionnaireChoice,
    #[child]
    other: QuestionnaireInput,
    #[child]
    error: QuestionnaireError,
}
#[component(hierarchy:root {title choices {fixed risk} error})]
struct Sizing {
    #[child]
    root: QuestionnaireItem,
    #[child]
    title: QuestionnaireTitle,
    #[child]
    choices: QuestionnaireChoices,
    #[child]
    fixed: QuestionnaireChoice,
    #[child]
    risk: QuestionnaireChoice,
    #[child]
    error: QuestionnaireError,
}
#[component(hierarchy:root {title note error})]
struct Notes {
    #[child]
    root: QuestionnaireItem,
    #[child]
    title: QuestionnaireTitle,
    #[child]
    note: QuestionnaireInput,
    #[child]
    error: QuestionnaireError,
}
#[component(hierarchy:root {previous skip next submit})]
struct Actions {
    #[child]
    root: QuestionnaireActions,
    #[child]
    previous: QuestionnairePrevious,
    #[child]
    skip: QuestionnaireSkip,
    #[child]
    next: QuestionnaireNext,
    #[child]
    submit: QuestionnaireSubmit,
}
fn choice(
    widget: &mut QuestionnaireChoice,
    ctx: &mut BuildContext,
    theme: &Theme,
    item: &QuestionnaireItemContext,
    value: &str,
    label: &str,
    disabled: bool,
) -> anyhow::Result<()> {
    widget.configure(
        ctx,
        theme,
        item,
        QuestionnaireChoiceProps {
            label,
            value,
            disabled: Some(&StateCell::new(disabled)),
            ..Default::default()
        },
    )?;
    widget.automation_id(value);
    Ok(())
}

#[component(hierarchy:root {questionnaire submitted})]
pub struct Scene {
    #[child]
    root: Rect,
    #[child]
    questionnaire: Questionnaire,
    #[child]
    submitted: Text,
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let theme = Case::current().theme();
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .flex_direction(flex_column())
            .align_items(align_start())
            .color(theme.tokens.get_val().background);
        self.questionnaire.max_width(px(560.0));
        let submitted = State::new("[]".to_owned());
        self.submitted
            .semantic_value(&submitted)
            .automation_id("submitted")
            .height(px(0.0));
        let form_data = State::new("[]".to_owned());
        self.root.semantic_value(&form_data).automation_id("page");
        let definitions = [
            (
                "execution",
                true,
                vec![("market", false), ("limit", false), ("stop", true)],
            ),
            ("sizing", false, vec![("fixed", false), ("risk", false)]),
            ("notes", true, vec![]),
        ]
        .into_iter()
        .map(|(name, required, choices)| QuestionnaireItemDefinition {
            name: name.into(),
            required,
            disabled: false,
            choices: choices
                .into_iter()
                .map(|(value, disabled)| QuestionnaireChoiceDefinition {
                    value: value.into(),
                    disabled,
                })
                .collect(),
        })
        .collect();
        self.questionnaire.configure(
            ctx,
            &theme,
            QuestionnaireProps {
                items: Some(definitions),
                shortcuts: Some(QuestionnaireShortcuts::Letters),
                native_validation: true,
                ..Default::default()
            },
            QuestionnaireEvents {
                on_submit: Some(Rc::new(move |form| {
                    submitted.set(serde_json::to_string(&form.entries)?);
                    Ok(())
                })),
                ..Default::default()
            },
        )?;
        let model = self.questionnaire.context();
        let reset = model.clone();
        let read = model.clone();
        ctx.register_command(
            self.root.id(),
            &Command::new("questionnaire.reset", "Reset questionnaire", move |e| {
                reset.reset(&e.build_context()?)?;
                Ok(())
            }),
        )?;
        ctx.register_command(
            self.root.id(),
            &Command::new("questionnaire.read", "Read answers", move |e| {
                form_data.set(serde_json::to_string(
                    &read.form_data(&e.build_context()?)?.entries,
                )?);
                Ok(())
            }),
        )?;
        let children = self.questionnaire.handle();
        let skin = theme.clone();
        let root = model.clone();
        children.push_with::<QuestionnaireProgress, _>(move |part, ctx| {
            part.configure(ctx, &skin, &root)?;
            part.automation_id("progress");
            Ok(())
        })?;
        let skin = theme.clone();
        let root = model.clone();
        children.push_with::<Execution, _>(move |step, ctx| {
            step.root.configure(
                ctx,
                &skin,
                &root,
                QuestionnaireItemProps {
                    name: "execution",
                    required: StateCell::new(true),
                    ..Default::default()
                },
            )?;
            step.root.automation_id("execution");
            let item = step.root.context()?;
            step.title
                .configure(ctx, &skin, &item, "Order execution".to_owned())?;
            step.title.automation_id("execution-title");
            step.description.configure(
                ctx,
                &skin,
                &item,
                "Choose how the order is filled.".to_owned(),
            )?;
            step.description.automation_id("execution-description");
            step.choices.configure(ctx, &skin)?;
            step.choices.automation_id("execution-choices");
            choice(
                &mut step.market,
                ctx,
                &skin,
                &item,
                "market",
                "Market",
                false,
            )?;
            choice(&mut step.limit, ctx, &skin, &item, "limit", "Limit", false)?;
            choice(&mut step.stop, ctx, &skin, &item, "stop", "Stop", true)?;
            let row = step.market.context();
            let theme = skin.clone();
            step.market
                .details
                .handle()
                .push_with::<QuestionnaireChoiceDescription, _>(move |description, ctx| {
                    description.configure(
                        ctx,
                        &theme,
                        &row,
                        "Execute at the next available price.".to_owned(),
                    )
                })
                .map_err(anyhow::Error::new)?;
            step.other.configure(
                ctx,
                &skin,
                &item,
                QuestionnaireInputProps {
                    accessible_name: "Broker email",
                    placeholder: "Broker email",
                    kind: InputType::Email { multiple: false },
                    ..Default::default()
                },
            )?;
            step.other.automation_id("other");
            step.error.configure(ctx, &skin, &item, None)?;
            step.error.automation_id("execution-error");
            Ok(())
        })?;
        let skin = theme.clone();
        let root = model.clone();
        children.push_with::<Sizing, _>(move |step, ctx| {
            step.root.configure(
                ctx,
                &skin,
                &root,
                QuestionnaireItemProps {
                    name: "sizing",
                    multiple: StateCell::new(true),
                    ..Default::default()
                },
            )?;
            step.root.automation_id("sizing");
            let item = step.root.context()?;
            step.title
                .configure(ctx, &skin, &item, "Position sizing".to_owned())?;
            step.title.automation_id("sizing-title");
            step.choices.configure(ctx, &skin)?;
            step.choices.automation_id("sizing-choices");
            choice(
                &mut step.fixed,
                ctx,
                &skin,
                &item,
                "fixed",
                "Fixed quantity",
                false,
            )?;
            choice(
                &mut step.risk,
                ctx,
                &skin,
                &item,
                "risk",
                "Risk budget",
                false,
            )?;
            step.error.configure(ctx, &skin, &item, None)?;
            step.error.automation_id("sizing-error");
            Ok(())
        })?;
        let skin = theme.clone();
        let root = model.clone();
        children.push_with::<Notes, _>(move |step, ctx| {
            step.root.configure(
                ctx,
                &skin,
                &root,
                QuestionnaireItemProps {
                    name: "notes",
                    required: StateCell::new(true),
                    ..Default::default()
                },
            )?;
            step.root.automation_id("notes");
            let item = step.root.context()?;
            step.title
                .configure(ctx, &skin, &item, "Trading notes".to_owned())?;
            step.title.automation_id("notes-title");
            step.note.configure(
                ctx,
                &skin,
                &item,
                QuestionnaireInputProps {
                    accessible_name: "Your rationale",
                    placeholder: "Your rationale",
                    ..Default::default()
                },
            )?;
            step.note.automation_id("note");
            step.error.configure(ctx, &skin, &item, None)?;
            step.error.automation_id("notes-error");
            Ok(())
        })?;
        children.push_with::<Actions, _>(move |actions, ctx| {
            actions.root.configure(ctx, &theme, &model)?;
            actions.root.automation_id("actions");
            actions
                .previous
                .configure(ctx, &theme, &model, Default::default())?;
            actions.previous.automation_id("previous");
            actions
                .skip
                .configure(ctx, &theme, &model, Default::default())?;
            actions.skip.automation_id("skip");
            actions
                .next
                .configure(ctx, &theme, &model, Default::default())?;
            actions.next.automation_id("next");
            actions
                .submit
                .configure(ctx, &theme, &model, Default::default())?;
            actions.submit.automation_id("submit");
            Ok(())
        })?;
        Ok(())
    }
}
