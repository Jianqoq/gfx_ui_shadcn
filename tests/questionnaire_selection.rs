//! The pinned QuestionnaireInput explicitly authors primary selection colors.
use gfx_ui_shadcn::{
    gfx_ui::{Brush, Color, build::Widget, testing::with_build_context},
    input::{Input, InputEvents, InputProps, InputState},
    questionnaire::{
        Questionnaire, QuestionnaireEvents, QuestionnaireInput, QuestionnaireInputProps,
        QuestionnaireItem, QuestionnaireItemProps, QuestionnaireProps,
    },
    theme::Theme,
};

#[test]
fn questionnaire_selection_colors_follow_the_current_theme_without_styling_generic_inputs() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut root = Questionnaire::build(ctx).unwrap();
        root.configure(
            ctx,
            &theme,
            QuestionnaireProps::default(),
            QuestionnaireEvents::default(),
        )
        .unwrap();
        let mut item = QuestionnaireItem::build(ctx).unwrap();
        item.configure(
            ctx,
            &theme,
            &root.context(),
            QuestionnaireItemProps {
                name: "answer",
                ..Default::default()
            },
        )
        .unwrap();
        let mut input = QuestionnaireInput::build(ctx).unwrap();
        let configure = |input: &mut Box<QuestionnaireInput>, ctx: &mut _, theme: &Theme| {
            input
                .configure(
                    ctx,
                    theme,
                    &item.context().unwrap(),
                    QuestionnaireInputProps {
                        accessible_name: "Answer",
                        ..Default::default()
                    },
                )
                .unwrap();
        };
        configure(&mut input, ctx, &theme);
        let selection = input.root.root.text.selection_handle();
        assert_eq!(
            *selection.color_state().get_ref(),
            Brush::Solid(theme.tokens.get_val().primary)
        );
        assert_eq!(
            *selection.foreground_state().get_ref(),
            Some(Brush::Solid(theme.tokens.get_val().primary_foreground))
        );
        let mut next = theme.tokens.get_val();
        next.primary = Color::rgb(37, 99, 235);
        next.primary_foreground = Color::rgb(255, 240, 200);
        theme.tokens.set(next);
        assert_eq!(
            *selection.color_state().get_ref(),
            Brush::Solid(next.primary)
        );
        assert_eq!(
            *selection.foreground_state().get_ref(),
            Some(Brush::Solid(next.primary_foreground))
        );

        let replacement = Theme::default();
        configure(&mut input, ctx, &replacement);
        theme.tokens.set(gfx_ui_shadcn::theme::Tokens::neutral(
            gfx_ui_shadcn::theme::Mode::Dark,
        ));
        assert_eq!(
            *selection.color_state().get_ref(),
            Brush::Solid(replacement.tokens.get_val().primary)
        );
        assert_eq!(
            *selection.foreground_state().get_ref(),
            Some(Brush::Solid(
                replacement.tokens.get_val().primary_foreground
            ))
        );
        let mut generic = Input::build(ctx).unwrap();
        generic
            .configure(
                ctx,
                &replacement,
                &InputState::default(),
                InputProps {
                    accessible_name: "Ordinary input",
                    ..Default::default()
                },
                InputEvents::default(),
            )
            .unwrap();
        assert!(
            generic
                .root
                .text
                .selection_handle()
                .foreground_state()
                .get_ref()
                .is_none()
        );
    });
}
