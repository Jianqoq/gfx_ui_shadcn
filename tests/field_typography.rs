//! Field typography belongs to the composing root and reaches authored native content.
use gfx_ui_shadcn::{
    field::{
        DescriptionPosition, Field, FieldContent, FieldDescription, FieldError, FieldErrorState,
        FieldLegend, FieldProps, FieldSeparator, FieldState, FieldTextProps, FieldTitle,
        LegendVariant,
    },
    gfx_ui::{
        Brush, Color,
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        testing::{settled_semantic_snapshot, with_build_context},
        text::{TextColorScope, TextLineHeight, TextStyle, TextWeight},
        var::State,
    },
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};

#[component(hierarchy:root {
    legend {legend_custom}
    field {
        content {content_custom title {title_custom} description {description_custom}}
        error {error_custom}
        separator {separator_custom}
    }
})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    field: Field,
    #[child]
    content: FieldContent,
    #[child]
    content_custom: Text,
    #[child]
    legend: FieldLegend,
    #[child]
    legend_custom: Text,
    #[child]
    title: FieldTitle,
    #[child]
    title_custom: Text,
    #[child]
    description: FieldDescription,
    #[child]
    description_custom: Text,
    #[child]
    error: FieldError,
    #[child]
    error_custom: Text,
    #[child]
    separator: FieldSeparator,
    #[child]
    separator_custom: Text,
}

fn configure(ctx: &mut BuildContext, scene: &mut Scene, theme: &Theme, validation: &FieldState) {
    let props = FieldTextProps {
        text: "Built-in",
        custom: true,
    };
    scene
        .field
        .configure(theme, validation, FieldProps::default());
    scene.content.configure(theme);
    scene.legend.configure(theme, props, LegendVariant::Legend);
    scene.title.configure(theme, props, scene.field.context());
    scene
        .description
        .configure(theme, props, DescriptionPosition::Normal);
    scene
        .error
        .configure(
            ctx,
            theme,
            &FieldErrorState::new(vec![Some("Built-in".into())]),
        )
        .unwrap();
    scene.separator.configure(theme, "Built-in", true);
    for child in [
        &mut scene.content_custom,
        &mut scene.legend_custom,
        &mut scene.title_custom,
        &mut scene.description_custom,
        &mut scene.error_custom,
        &mut scene.separator_custom,
    ] {
        child.text("Caller".to_owned());
    }
}

fn theme_and_scene(ctx: &mut BuildContext) -> (Theme, Box<Scene>) {
    ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
    ctx.default_font = FONT_FAMILY;
    let theme = Theme::default();
    let mut scene = Scene::build(ctx).unwrap();
    scene
        .root
        .width(px(440.))
        .height(px(420.))
        .flex_direction(flex_column());
    (theme, scene)
}

fn frame(ctx: &mut BuildContext, scene: &mut Scene) {
    settled_semantic_snapshot(scene, ctx, (440., 420.)).unwrap();
}

#[test]
fn arbitrary_field_children_and_builtin_text_share_their_part_typography() {
    with_build_context(|ctx| {
        let (theme, mut scene) = theme_and_scene(ctx);
        let ancestor = State::new(TextStyle {
            font_size: Some(20.0),
            line_height: Some(32.0.into()),
            weight: Some(TextWeight::BOLD),
            ..Default::default()
        });
        ctx.provide_text_style(scene.id(), &ancestor).unwrap();
        configure(ctx, &mut scene, &theme, &FieldState::default());
        frame(ctx, &mut scene);

        assert_eq!(scene.content_custom.get_font_size(), 20.0);
        assert_eq!(scene.content_custom.get_line_height(), 27.5);
        assert_eq!(scene.content_custom.get_font_weight(), TextWeight::BOLD);
        for (builtin, custom, size, leading, weight) in [
            (
                &*scene.legend.text,
                &*scene.legend_custom,
                16.0,
                24.0,
                TextWeight::MEDIUM,
            ),
            (
                &*scene.title.text,
                &*scene.title_custom,
                14.0,
                20.0,
                TextWeight::MEDIUM,
            ),
            (
                &*scene.description.text,
                &*scene.description_custom,
                14.0,
                21.0,
                TextWeight::NORMAL,
            ),
            (
                &*scene.error.text,
                &*scene.error_custom,
                14.0,
                20.0,
                TextWeight::NORMAL,
            ),
            (
                &*scene.separator.text,
                &*scene.separator_custom,
                14.0,
                20.0,
                TextWeight::BOLD,
            ),
        ] {
            for text in [builtin, custom] {
                assert_eq!(text.get_font_size(), size);
                assert!((text.get_line_height() - leading).abs() < 0.01);
                assert_eq!(text.get_font_weight(), weight);
            }
        }

        let legend_id = scene.legend_custom.id();
        scene.legend.configure(
            &theme,
            FieldTextProps {
                text: "New",
                custom: true,
            },
            LegendVariant::Label,
        );
        scene.title_custom.font_size(21.0).weight(TextWeight::BOLD);
        scene.description_custom.font_size(24.0);
        frame(ctx, &mut scene);
        assert_eq!(scene.legend_custom.id(), legend_id);
        assert_eq!(scene.legend_custom.get_font_size(), 14.0);
        assert!((scene.legend_custom.get_line_height() - 20.0).abs() < 0.01);
        assert_eq!(scene.title_custom.get_font_size(), 21.0);
        assert!((scene.title_custom.get_line_height() - 30.0).abs() < 0.01);
        assert_eq!(scene.title_custom.get_font_weight(), TextWeight::BOLD);
        assert_eq!(scene.description_custom.get_line_height(), 36.0);
    });
}

#[test]
fn field_part_ink_uses_the_actual_ancestor_and_respects_live_owner_overrides() {
    with_build_context(|ctx| {
        let (theme, mut scene) = theme_and_scene(ctx);
        let validation = FieldState::default();
        let blue = Brush::Solid(Color::rgb(36, 91, 195));
        let green = Brush::Solid(Color::rgb(23, 132, 82));
        ctx.provide_text_style(
            scene.id(),
            TextStyle {
                color: Some(blue.clone()),
                ..Default::default()
            },
        )
        .unwrap();
        configure(ctx, &mut scene, &theme, &validation);

        let parts = [
            scene.content_custom.id(),
            scene.legend_custom.id(),
            scene.title_custom.id(),
            scene.description_custom.id(),
            scene.error_custom.id(),
            scene.separator.content.id(),
        ];
        let readings = parts.map(|id| {
            ctx.text_color_reader(id, TextColorScope::SelfAndAncestors)
                .unwrap()
        });
        let compare = |ctx: &mut BuildContext, expected: [&Brush; 6]| {
            for (reading, color) in readings.iter().zip(expected) {
                reading.prepare(ctx).unwrap();
                assert_eq!(reading.source().get_ref().as_ref(), Some(color));
            }
        };
        frame(ctx, &mut scene);
        let muted = Brush::Solid(theme.tokens.get_val().muted_foreground);
        let destructive = Brush::Solid(theme.tokens.get_val().destructive);
        compare(ctx, [&blue, &blue, &blue, &muted, &destructive, &muted]);

        validation.invalid.set(true);
        validation.disabled.set(true);
        frame(ctx, &mut scene);
        compare(
            ctx,
            [
                &destructive,
                &blue,
                &destructive,
                &muted,
                &destructive,
                &muted,
            ],
        );

        let authored = State::new(TextStyle {
            color: Some(green.clone()),
            font_size: Some(22.0),
            line_height: Some(TextLineHeight::Pixels(27.0)),
            ..Default::default()
        });
        ctx.provide_text_style(scene.error.id(), &authored).unwrap();
        theme.set_mode(Mode::Dark);
        frame(ctx, &mut scene);
        let muted = Brush::Solid(theme.tokens.get_val().muted_foreground);
        let destructive = Brush::Solid(theme.tokens.get_val().destructive);
        compare(
            ctx,
            [&destructive, &blue, &destructive, &muted, &green, &muted],
        );
        for text in [&*scene.error.text, &*scene.error_custom] {
            assert_eq!(text.get_font_size(), 22.0);
            assert_eq!(text.get_line_height(), 27.0);
        }
        validation.invalid.set(false);
        authored.set(TextStyle::default());
        frame(ctx, &mut scene);
        compare(ctx, [&blue, &blue, &blue, &muted, &destructive, &muted]);
    });
}

#[test]
fn custom_only_field_title_has_no_gap_from_omitted_scalar_content() {
    with_build_context(|ctx| {
        let (theme, mut scene) = theme_and_scene(ctx);
        configure(ctx, &mut scene, &theme, &FieldState::default());
        scene.title.configure(
            &theme,
            FieldTextProps {
                text: "",
                custom: true,
            },
            scene.field.context(),
        );
        frame(ctx, &mut scene);
        assert_eq!(
            scene.title_custom.get_base().world_bounds().x0,
            scene.title.root.get_base().world_bounds().x0,
        );

        let handle = scene.title.content.handle();
        let (mounted, _) = handle
            .push_with::<Text, _>(|text, _| {
                text.text("Runtime".to_owned());
                Ok(())
            })
            .unwrap();
        frame(ctx, &mut scene);
        let slot = scene.title.content.get_base().world_bounds();
        assert!(slot.width() > 0.0);
        assert_eq!(
            scene.title_custom.get_base().world_bounds().x0,
            slot.x1 + 8.0
        );

        handle.remove(mounted).unwrap();
        frame(ctx, &mut scene);
        assert_eq!(
            scene.title_custom.get_base().world_bounds().x0,
            scene.title.root.get_base().world_bounds().x0,
        );
    });
}
