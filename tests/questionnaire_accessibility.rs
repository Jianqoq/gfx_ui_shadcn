//! The source exposes a readable step label separately from visible Progress children.
#[path = "support/context.rs"]
mod fonts;
#[path = "support/frames.rs"]
mod frames;

use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        semantics::{AutomationValue, SemanticNumericRange, SemanticRole},
        var::State,
    },
    questionnaire::{
        Questionnaire, QuestionnaireEvents, QuestionnaireItem, QuestionnaireItemProps,
        QuestionnaireProgress, QuestionnaireProps,
    },
    theme::Theme,
};

#[test]
fn questionnaire_progress_exposes_the_live_step_and_clears_an_empty_range() {
    fonts::with_fonts(|ctx| {
        let current = State::new(Some("first".to_owned()));
        let theme = Theme::default();
        let mut root = Questionnaire::build(ctx).unwrap();
        root.configure(
            ctx,
            &theme,
            QuestionnaireProps {
                item: Some(current.clone()),
                ..Default::default()
            },
            QuestionnaireEvents::default(),
        )
        .unwrap();
        let questionnaire = root.context();
        root.handle()
            .push_with::<QuestionnaireProgress, _>(move |part, ctx| {
                part.configure_with_formatter(ctx, &theme, &questionnaire, |reading| {
                    format!("Step {}", reading.current)
                })?;
                Ok(())
            })
            .unwrap();

        let progress = |root: &mut Questionnaire, ctx: &mut _| {
            frames::idle(root, ctx, (520., 320.))
                .unwrap()
                .nodes
                .into_iter()
                .find(|node| node.role == SemanticRole::ProgressBar)
                .unwrap()
        };
        let empty = progress(&mut root, ctx);
        assert_eq!(empty.name.as_deref(), Some("Questionnaire progress"));
        assert!(!empty.focusable);
        assert_eq!(
            (empty.value, empty.numeric_range, empty.value_text),
            (None, None, None)
        );

        let items = ["first", "second"].map(|name| {
            let questionnaire = root.context();
            root.handle()
                .push_with::<QuestionnaireItem, _>(move |item, ctx| {
                    item.configure(
                        ctx,
                        &Theme::default(),
                        &questionnaire,
                        QuestionnaireItemProps {
                            name,
                            ..Default::default()
                        },
                    )
                })
                .unwrap()
                .0
        });
        for (index, name, label) in [
            (1.0, "first", "Question 1 of 2"),
            (2.0, "second", "Question 2 of 2"),
        ] {
            current.set(Some(name.to_owned()));
            let node = progress(&mut root, ctx);
            assert_eq!(node.id, empty.id);
            assert_eq!(node.value, Some(AutomationValue::Number(index)));
            assert_eq!(node.numeric_range, SemanticNumericRange::new(1.0, 2.0).ok());
            assert_eq!(node.value_text.as_deref(), Some(label));
        }

        for item in items {
            root.handle().remove(item).unwrap();
        }
        let cleared = progress(&mut root, ctx);
        assert_eq!(cleared.id, empty.id);
        assert_eq!(
            (cleared.value, cleared.numeric_range, cleared.value_text),
            (None, None, None)
        );
    });
}
