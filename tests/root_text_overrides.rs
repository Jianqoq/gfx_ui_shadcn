//! Sparse authored root fields must preserve unrelated native component/default declarations.
#[path = "support/context.rs"]
mod font_context;
#[path = "support/frames.rs"]
mod frames;
use font_context::with_fonts as with_build_context;
use gfx_ui_shadcn::{
    card::{Card, CardHeader, CardProps, CardSectionProps, CardSize, CardTitle},
    gfx_ui::{
        Brush, Color,
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        layout::StyleExt,
        lib::cosmic_text::{Family as BufferFamily, FamilyOwned},
        macros::component,
        prelude::*,
        text::{Family, TextColorScope, TextStyle, TextWeight},
        var::{State, StateCell},
    },
    label::{Label, LabelProps},
    style::Style,
    theme::{Mode, Theme},
};
#[component(hierarchy:root {card {header {title {heading}}} label plain})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    card: Card,
    #[child]
    header: CardHeader,
    #[child]
    title: CardTitle,
    #[child]
    heading: Text,
    #[child]
    label: Label,
    #[child]
    plain: Text,
}
fn configure(scene: &mut Scene, ctx: &mut BuildContext, theme: &Theme) {
    scene.root.width(px(400.)).flex_direction(flex_column());
    theme.provide_text_style(ctx, scene.id()).unwrap();
    scene
        .card
        .configure(ctx, theme, CardProps::default())
        .unwrap();
    scene
        .header
        .configure(ctx, theme, CardSectionProps::default())
        .unwrap();
    scene.title.configure(ctx, theme).unwrap();
    scene.heading.text("Project preferences".to_owned());
    scene
        .label
        .configure(
            ctx,
            theme,
            LabelProps {
                text: "Project name",
                ..Default::default()
            },
        )
        .unwrap();
    scene.plain.text("Application body".to_owned());
}
fn weight(text: &Text) -> u16 {
    text.get_buffer().lines[0].attrs_list().defaults().weight.0
}
fn family(text: &Text) -> FamilyOwned {
    FamilyOwned::new(text.get_buffer().lines[0].attrs_list().defaults().family)
}
fn frame(scene: &mut Scene, ctx: &mut BuildContext) {
    frames::idle(scene, ctx, (400., 300.)).unwrap();
}
#[test]
fn authored_title_size_keeps_the_sources_unitless_leading() {
    for style in [Style::Nova, Style::Vega] {
        with_build_context(|ctx| {
            let theme = Theme::new(Mode::Light, style);
            let mut scene = Scene::build(ctx).unwrap();
            configure(&mut scene, ctx, &theme);
            let size = State::new(TextStyle {
                font_size: Some(18.),
                ..Default::default()
            });
            ctx.provide_text_style(scene.title.id(), &size).unwrap();
            for font in [18., 24.] {
                size.update(|style| style.font_size = Some(font));
                frame(&mut scene, ctx);
                let ratio = if style == Style::Nova { 1.375 } else { 1.5 };
                assert_eq!(scene.heading.get_font_size(), font);
                assert_eq!(
                    scene.heading.get_line_height(),
                    font * ratio,
                    "the default leading was frozen to the recipe's original font size"
                );
            }
        });
    }
}
#[test]
fn authored_label_size_and_live_child_size_keep_leading_none_relative() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        configure(&mut scene, ctx, &Theme::default());
        ctx.provide_text_style(
            scene.label.id(),
            TextStyle {
                font_size: Some(18.),
                ..Default::default()
            },
        )
        .unwrap();
        frame(&mut scene, ctx);
        assert_eq!(scene.label.text.get_line_height(), 18.);
        let child = gfx_ui_shadcn::gfx_ui::var::StateCell::new(24.);
        scene.label.text.font_size(&child);
        let id = scene.label.text.id();
        for font in [24., 28.] {
            child.set(font);
            frame(&mut scene, ctx);
            assert_eq!(
                scene.label.text.get_line_height(),
                font,
                "inherited unitless leading must use the descendant's effective font size"
            );
        }
        scene.label.text.line_height(26.);
        child.set(32.);
        frame(&mut scene, ctx);
        assert_eq!(scene.label.text.get_line_height(), 26.);
        scene.label.text.inherit_text_style();
        frame(&mut scene, ctx);
        assert_eq!(scene.label.text.id(), id);
        assert_eq!(scene.label.text.get_font_size(), 18.);
        assert_eq!(scene.label.text.get_line_height(), 18.);
    });
}
#[test]
fn root_family_override_preserves_card_title_recipe_size_line_height_and_weight() {
    for style in [Style::Nova, Style::Vega] {
        with_build_context(|ctx| {
            let theme = Theme::new(Mode::Light, style);
            let mut scene = Scene::build(ctx).unwrap();
            configure(&mut scene, ctx, &theme);
            let source = State::new(TextStyle {
                family: Some(Family::Serif),
                ..Default::default()
            });
            ctx.provide_text_style(scene.title.id(), &source).unwrap();
            frame(&mut scene, ctx);
            assert_eq!(
                scene.heading.get_font_size(),
                16.,
                "family-only customization erased CardTitle's own font size"
            );
            assert_eq!(
                scene.heading.get_line_height(),
                if style == Style::Nova { 22. } else { 24. }
            );
            assert_eq!(weight(&scene.heading), 500);
            assert_eq!(family(&scene.heading).as_family(), BufferFamily::Serif);
        });
    }
}
#[test]
fn root_family_override_and_clear_preserve_label_typography() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        configure(&mut scene, ctx, &Theme::default());
        frame(&mut scene, ctx);
        let original = family(&scene.label.text);
        let source = State::new(TextStyle::default());
        ctx.provide_text_style(scene.label.id(), &source).unwrap();
        for chosen in [Some(Family::Serif), None] {
            source.update(|style| style.family = chosen);
            frame(&mut scene, ctx);
            assert_eq!(
                scene.label.text.get_font_size(),
                14.,
                "family-only customization erased Label's own font size"
            );
            assert_eq!(scene.label.text.get_line_height(), 14.);
            assert_eq!(weight(&scene.label.text), 500);
            assert_eq!(
                family(&scene.label.text).as_family(),
                if chosen.is_some() {
                    BufferFamily::Serif
                } else {
                    original.as_family()
                }
            );
        }
    });
}
#[test]
fn reconfiguration_and_live_recipe_size_preserve_the_original_author_source() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut scene = Scene::build(ctx).unwrap();
        let authored = State::new(TextStyle {
            family: Some(Family::Serif),
            weight: Some(TextWeight::BOLD),
            ..Default::default()
        });
        // Register before configuring: component defaults must not steal this source.
        ctx.provide_text_style(scene.title.id(), &authored).unwrap();
        configure(&mut scene, ctx, &theme);
        let id = scene.heading.id();
        let size = StateCell::new(CardSize::Default);
        scene
            .card
            .configure(
                ctx,
                &theme,
                CardProps {
                    size_source: Some(&size),
                    ..Default::default()
                },
            )
            .unwrap();
        theme.style.set(Style::Vega);
        for (chosen, expected, chosen_weight) in [
            (Family::Serif, BufferFamily::Serif, TextWeight::BOLD),
            (
                Family::Monospace,
                BufferFamily::Monospace,
                TextWeight::NORMAL,
            ),
        ] {
            authored.update(|style| {
                style.family = Some(chosen);
                style.weight = Some(chosen_weight);
            });
            for small in [true, false] {
                size.set(if small {
                    CardSize::Sm
                } else {
                    CardSize::Default
                });
                scene.title.configure(ctx, &theme).unwrap();
                frame(&mut scene, ctx);
                let font = if small { 14. } else { 16. };
                assert_eq!(scene.heading.id(), id);
                assert_eq!(scene.heading.get_font_size(), font);
                assert_eq!(scene.heading.get_line_height(), font * 1.5);
                assert_eq!(weight(&scene.heading), chosen_weight.0);
                assert_eq!(family(&scene.heading).as_family(), expected);
            }
        }
        authored.set(TextStyle::default());
        frame(&mut scene, ctx);
        assert_eq!(scene.heading.id(), id);
        assert_eq!(weight(&scene.heading), 500);
        assert_eq!(
            family(&scene.heading).as_family(),
            BufferFamily::Name("Inter")
        );
        assert_eq!(scene.heading.get_font_size(), 16.);
        assert_eq!(scene.heading.get_line_height(), 24.);
    });
}
#[test]
fn theme_defaults_and_palette_rebinding_preserve_same_owner_author_fields() {
    for author_first in [true, false] {
        with_build_context(|ctx| {
            let theme = Theme::default();
            let mut scene = Scene::build(ctx).unwrap();
            let ink = Color::rgb(20, 60, 180);
            let source = State::new(TextStyle {
                family: Some(Family::Serif),
                color: Some(Brush::Solid(ink)),
                ..Default::default()
            });
            if author_first {
                ctx.provide_text_style(scene.id(), &source).unwrap();
            }
            configure(&mut scene, ctx, &theme);
            if !author_first {
                ctx.provide_text_style(scene.id(), &source).unwrap();
            }
            let reading = ctx
                .text_color_reader(scene.id(), TextColorScope::SelfAndAncestors)
                .unwrap();
            for mode in [Mode::Light, Mode::Dark] {
                theme.set_mode(mode);
                theme.provide_text_style(ctx, scene.id()).unwrap();
                frame(&mut scene, ctx);
                reading.prepare(ctx).unwrap();
                assert_eq!(family(&scene.plain).as_family(), BufferFamily::Serif);
                assert_eq!(*reading.source().get_ref(), Some(Brush::Solid(ink)));
            }
            source.set(TextStyle::default());
            frame(&mut scene, ctx);
            reading.prepare(ctx).unwrap();
            assert_eq!(
                family(&scene.plain).as_family(),
                BufferFamily::Name("Inter")
            );
            assert_eq!(
                *reading.source().get_ref(),
                Some(Brush::Solid(theme.tokens.get_val().foreground))
            );
        });
    }
}
