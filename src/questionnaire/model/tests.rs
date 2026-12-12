use super::*;
use crate::questionnaire::answer::Value;
use crate::{questionnaire::*, test_frames::idle, theme::Theme};
use gfx_ui::{
    build::Widget,
    elements::DynChildId,
    input::{Key, ModifiersState},
    testing::with_build_context,
    var::State,
};

fn build_root(
    ctx: &mut BuildContext,
    props: QuestionnaireProps,
    events: QuestionnaireEvents,
) -> Box<Questionnaire> {
    ctx.font_system
        .db_mut()
        .load_font_data(crate::theme::FONT_INTER.to_vec());
    let mut root = Questionnaire::build(ctx).unwrap();
    root.configure(ctx, &Theme::default(), props, events)
        .unwrap();
    root
}
fn item(
    root: &Questionnaire,
    props: QuestionnaireItemProps<'static>,
    setup: impl FnOnce(
        &mut QuestionnaireItem,
        &mut BuildContext,
        &QuestionnaireItemContext,
    ) -> gfx_ui::errors::Result<()>
    + 'static,
) -> DynChildId {
    let context = root.context();
    root.handle()
        .push_with::<QuestionnaireItem, _>(move |item, ctx| {
            item.configure(ctx, &Theme::default(), &context, props)?;
            setup(item, ctx, &item.context()?)
        })
        .unwrap()
        .0
}
fn choice(
    item: &QuestionnaireItem,
    ctx: &QuestionnaireItemContext,
    props: QuestionnaireChoiceProps<'static>,
) -> DynChildId {
    let ctx = ctx.clone();
    item.root
        .handle()
        .push_with::<QuestionnaireChoice, _>(move |choice, build| {
            choice.configure(build, &Theme::default(), &ctx, props.clone())?;
            choice.automation_id(props.label);
            Ok(())
        })
        .unwrap()
        .0
}
fn input(
    item: &QuestionnaireItem,
    ctx: &QuestionnaireItemContext,
    props: QuestionnaireInputProps<'static>,
) {
    let ctx = ctx.clone();
    item.root
        .handle()
        .push_with::<QuestionnaireInput, _>(move |input, build| {
            input.configure(build, &Theme::default(), &ctx, props)?;
            input.automation_id("custom");
            Ok(())
        })
        .unwrap();
}
fn choices(item: &QuestionnaireItem, ctx: &QuestionnaireItemContext) {
    for (value, default_checked) in [("a", true), ("b", false)] {
        choice(
            item,
            ctx,
            QuestionnaireChoiceProps {
                value,
                label: value,
                default_checked,
                ..Default::default()
            },
        );
    }
}
fn settle(root: &mut Questionnaire, ctx: &mut BuildContext) {
    idle(root, ctx, (680.0, 440.0)).unwrap();
}
fn named(name: &'static str, required: bool) -> QuestionnaireItemProps<'static> {
    QuestionnaireItemProps {
        name,
        required: StateCell::new(required),
        ..Default::default()
    }
}

#[test]
fn next_validates_and_explicit_skip_drops_only_the_selected_entries() {
    with_build_context(|ctx| {
        let submitted = Rc::new(RefCell::new(FormData::default()));
        let output = submitted.clone();
        let mut root = build_root(
            ctx,
            QuestionnaireProps::default(),
            QuestionnaireEvents {
                on_submit: Some(Rc::new(move |data| {
                    output.replace(data.clone());
                    Ok(())
                })),
                ..Default::default()
            },
        );
        item(&root, named("one", true), |item, _, state| {
            choice(
                item,
                state,
                QuestionnaireChoiceProps {
                    value: "market",
                    label: "Market",
                    ..Default::default()
                },
            );
            Ok(())
        });
        item(&root, named("two", false), |item, _, state| {
            input(
                item,
                state,
                QuestionnaireInputProps {
                    accessible_name: "Other",
                    default_value: "draft",
                    ..Default::default()
                },
            );
            Ok(())
        });
        settle(&mut root, ctx);
        let model = root.context().model().unwrap();
        let first = model.ordered().remove(0);
        let second = model.ordered().remove(1);
        assert_eq!(model.snapshot.get_val().current, 1);
        assert!(!model.act(ctx, Action::Next).unwrap());
        assert!(first.view.get_val().invalid);
        assert!(matches!(
            model.intent.borrow().as_ref().unwrap().target,
            FocusTarget::Answer(_)
        ));
        first.answers()[0].activate().unwrap();
        assert!(!first.view.get_val().invalid);
        assert!(model.act(ctx, Action::Next).unwrap());
        assert_eq!(model.form_data().get("two"), Some("draft"));
        assert!(model.act(ctx, Action::Skip).unwrap());
        assert_eq!(second.status(), QuestionnaireStatus::Skipped);
        assert_eq!(second.answers()[0].value.entry(), "draft");
        assert_eq!(submitted.borrow().get("one"), Some("market"));
        assert_eq!(submitted.borrow().get("two"), None);
        assert!(model.reset(ctx).unwrap());
        assert_eq!(model.current_name().as_deref(), Some("one"));
        assert_eq!(first.status(), QuestionnaireStatus::Unanswered);
        assert_eq!(second.status(), QuestionnaireStatus::Answered);
        assert_eq!(model.form_data().get("two"), Some("draft"));
    });
}

#[test]
fn controlled_step_proposals_and_choices_keep_owner_authority() {
    with_build_context(|ctx| {
        let current = State::new(Some("one".to_owned()));
        let proposals = Rc::new(RefCell::new(Vec::new()));
        let proposed = proposals.clone();
        let mut root = build_root(
            ctx,
            QuestionnaireProps {
                item: Some(current.clone()),
                ..Default::default()
            },
            QuestionnaireEvents {
                on_item_change: Some(Rc::new(move |name| {
                    proposed.borrow_mut().push(name.to_owned());
                    Ok(())
                })),
                ..Default::default()
            },
        );
        let checked = StateCell::new(false);
        let external = checked.clone();
        item(&root, named("one", true), move |item, _, state| {
            let state = state.clone();
            item.root
                .handle()
                .push_with::<QuestionnaireChoice, _>(move |choice, build| {
                    choice.configure(
                        build,
                        &Theme::default(),
                        &state,
                        QuestionnaireChoiceProps {
                            value: "controlled",
                            label: "Controlled",
                            checked: Some(&external),
                            ..Default::default()
                        },
                    )
                })
                .unwrap();
            Ok(())
        });
        item(&root, named("two", true), |item, _, ctx| {
            choices(item, ctx);
            Ok(())
        });
        settle(&mut root, ctx);
        let model = root.context().model().unwrap();
        let answer = model.ordered()[0].answers().remove(0);
        answer.activate().unwrap();
        assert_eq!(
            model.snapshot.get_val().status,
            Some(QuestionnaireStatus::Unanswered)
        );
        checked.set(true);
        assert_eq!(
            model.snapshot.get_val().status,
            Some(QuestionnaireStatus::Answered)
        );
        assert!(model.act(ctx, Action::Next).unwrap());
        assert_eq!(model.current_name().as_deref(), Some("one"));
        assert_eq!(proposals.borrow().as_slice(), ["two"]);
        current.set(Some("two".into()));
        assert_eq!(model.current_name().as_deref(), Some("two"));
        current.set(Some("missing".into()));
        model.prepare(ctx).unwrap();
        model.prepare(ctx).unwrap();
        assert_eq!(model.snapshot.get_val().current, 0);
        assert_eq!(proposals.borrow().as_slice(), ["two", "one"]);
    });
}

#[test]
fn actual_order_drives_runtime_shortcuts_and_removal_repairs_progress() {
    with_build_context(|ctx| {
        let mut root = build_root(
            ctx,
            QuestionnaireProps {
                shortcuts: Some(QuestionnaireShortcuts::Letters),
                ..Default::default()
            },
            QuestionnaireEvents::default(),
        );
        let a = item(&root, named("one", true), |item, _, ctx| {
            choices(item, ctx);
            Ok(())
        });
        let b = item(&root, named("two", true), |item, _, ctx| {
            choices(item, ctx);
            Ok(())
        });
        settle(&mut root, ctx);
        let model = root.context().model().unwrap();
        let first = model.ordered().remove(0);
        let b_choice = first.answers().remove(1);
        assert_eq!(b_choice.view.get_val().shortcut, Some('B'));
        assert!(
            model
                .key(
                    ctx,
                    first.id,
                    &Key::Character("b".into()),
                    ModifiersState::empty(),
                    true
                )
                .unwrap()
        );
        assert_eq!(model.form_data().get("one"), Some("a"));
        assert!(
            model
                .key(
                    ctx,
                    first.id,
                    &Key::Character("b".into()),
                    ModifiersState::empty(),
                    false
                )
                .unwrap()
        );
        assert_eq!(model.form_data().get("one"), Some("b"));
        root.handle().move_child(b, 0).unwrap();
        settle(&mut root, ctx);
        assert_eq!(model.snapshot.get_val().current, 2);
        assert_eq!(
            model
                .form_data()
                .entries
                .iter()
                .map(|entry| entry.0.as_str())
                .collect::<Vec<_>>(),
            ["two", "one"]
        );
        root.handle().remove(a).unwrap();
        settle(&mut root, ctx);
        assert_eq!(model.snapshot.get_val().total, 1);
        assert_eq!(model.current_name().as_deref(), Some("two"));
        assert_eq!(model.form_data().get("one"), None);
        assert!(b_choice.live_item().is_none());
    });
}

#[test]
fn reset_keeps_detached_drafts_but_resets_their_fill_state_and_attached_values() {
    with_build_context(|ctx| {
        let mut root = build_root(
            ctx,
            QuestionnaireProps::default(),
            QuestionnaireEvents::default(),
        );
        item(&root, named("contact", true), |item, _, state| {
            choice(
                item,
                state,
                QuestionnaireChoiceProps {
                    value: "fixed",
                    label: "Saved contact",
                    ..Default::default()
                },
            );
            input(
                item,
                state,
                QuestionnaireInputProps {
                    accessible_name: "Other contact",
                    ..Default::default()
                },
            );
            Ok(())
        });
        settle(&mut root, ctx);
        let model = root.context().model().unwrap();
        let answers = model.ordered()[0].answers();
        let Value::Input { value, .. } = &answers[1].value else {
            panic!("input answer")
        };
        value.set("draft".into());
        answers[0].activate().unwrap();
        assert!(answers[1].view.get_val().filled);
        model.reset(ctx).unwrap();
        assert_eq!(answers[1].value.entry(), "draft");
        assert!(!answers[1].view.get_val().filled);
        assert!(model.form_data().entries.is_empty());
        value.set("edited".into());
        assert!(answers[1].view.get_val().filled);
        assert_eq!(model.form_data().get("contact"), Some("edited"));
        model.reset(ctx).unwrap();
        assert_eq!(answers[1].value.entry(), "");
        assert!(model.form_data().entries.is_empty());
    });
}

#[test]
fn single_answer_draft_survives_deselection_and_constraints_focus_only_selected_input() {
    with_build_context(|ctx| {
        let mut root = build_root(
            ctx,
            QuestionnaireProps {
                native_validation: true,
                ..Default::default()
            },
            QuestionnaireEvents::default(),
        );
        item(&root, named("one", true), |item, _, state| {
            choice(
                item,
                state,
                QuestionnaireChoiceProps {
                    value: "named",
                    label: "Named",
                    ..Default::default()
                },
            );
            input(
                item,
                state,
                QuestionnaireInputProps {
                    accessible_name: "Other",
                    default_value: "draft",
                    validate: Some(Rc::new(|s| s.starts_with("approved"))),
                    ..Default::default()
                },
            );
            Ok(())
        });
        settle(&mut root, ctx);
        let context = root.context();
        let model = context.model().unwrap();
        let item = model.ordered().remove(0);
        let answers = item.answers();
        assert!(!context.submit(ctx).unwrap());
        assert!(
            matches!(model.intent.borrow().as_ref().unwrap().target, FocusTarget::Answer(id) if id == answers[1].id)
        );
        let Value::Input { value, report, .. } = &answers[1].value else {
            panic!("input answer")
        };
        assert_eq!(report.get_val(), Some("Enter a valid value"));
        assert!(!item.view.get_val().invalid);
        answers[0].activate().unwrap();
        assert!(report.get_val().is_none());
        assert!(context.submit(ctx).unwrap());
        assert_eq!(context.form_data(ctx).unwrap().get("one"), Some("named"));
        assert_eq!(answers[1].value.entry(), "draft");
        value.set("approved draft".into());
        assert_eq!(
            context.form_data(ctx).unwrap().get("one"),
            Some("approved draft")
        );
        assert_eq!(value.get_ref().as_str(), "approved draft");
        assert!(context.submit(ctx).unwrap());
    });
}
