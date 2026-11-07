//! Card's direction default must not shadow authored alignment on any real native ancestor.
#[path = "support/context.rs"]
mod font_context;
#[path = "support/frames.rs"]
mod frames;
use font_context::with_fonts as with_build_context;
use gfx_ui_shadcn::{
    card::{
        Card, CardContent, CardDescription, CardFooter, CardHeader, CardProps, CardSectionProps,
        CardTitle,
    },
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        text::{TextAlign, TextStyle},
        var::State,
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    style::Style,
    theme::{Mode, Theme},
};
#[component(hierarchy:parent {card {header {title {heading} description {copy}} content {body} footer {note}}})]
struct Scene {
    #[child]
    parent: LayoutDirectionProvider<Rect>,
    #[child]
    card: Card,
    #[child]
    header: CardHeader,
    #[child]
    title: CardTitle,
    #[child]
    heading: Text,
    #[child]
    description: CardDescription,
    #[child]
    copy: Text,
    #[child]
    content: CardContent,
    #[child]
    body: Text,
    #[child]
    footer: CardFooter,
    #[child]
    note: Text,
}
fn configured(
    ctx: &mut BuildContext,
    style: Style,
    direction: LayoutDirection,
    source: &State<TextStyle>,
) -> Box<Scene> {
    let theme = Theme::new(Mode::Light, style);
    let mut scene = Scene::build(ctx).unwrap();
    scene.parent.configure(ctx, direction).unwrap();
    scene.parent.width(px(360.));
    ctx.provide_text_style(scene.parent.id(), source).unwrap();
    scene
        .card
        .configure(ctx, &theme, CardProps::default())
        .unwrap();
    scene
        .header
        .configure(ctx, &theme, CardSectionProps::default())
        .unwrap();
    scene.title.configure(ctx, &theme).unwrap();
    scene.description.configure(ctx, &theme).unwrap();
    scene.content.configure(ctx, &theme).unwrap();
    scene
        .footer
        .configure(ctx, &theme, CardSectionProps::default())
        .unwrap();
    for text in [
        &mut scene.heading,
        &mut scene.copy,
        &mut scene.body,
        &mut scene.note,
    ] {
        text.text("Inherited alignment".to_owned());
    }
    scene
}
fn assert_align(text: &Text, expected: TextAlign) {
    use gfx_ui_shadcn::gfx_ui::lib::cosmic_text::Align;
    let expected = match expected {
        TextAlign::Center => Align::Center,
        TextAlign::Left => Align::Left,
        TextAlign::Right => Align::Right,
        _ => unreachable!(),
    };
    assert_eq!(text.get_buffer().lines[0].align(), Some(expected));
}
fn assert_all(scene: &Scene, expected: TextAlign) {
    for text in [&scene.heading, &scene.copy, &scene.body, &scene.note] {
        assert_align(text, expected);
    }
}
#[test]
fn card_parts_preserve_parent_text_alignment_independently_of_direction() {
    for style in [Style::Nova, Style::Vega] {
        for direction in [LayoutDirection::Ltr, LayoutDirection::Rtl] {
            for align in [TextAlign::Center, TextAlign::Left, TextAlign::Right] {
                with_build_context(|ctx| {
                    let source = State::new(TextStyle {
                        align: Some(align),
                        ..Default::default()
                    });
                    let mut scene = configured(ctx, style, direction, &source);
                    frames::idle(scene.as_mut(), ctx, (360., 400.)).unwrap();
                    assert_all(&scene, align);
                });
            }
        }
    }
}
#[test]
fn live_parent_alignment_and_default_restore_keep_the_same_card_and_text() {
    for style in [Style::Nova, Style::Vega] {
        with_build_context(|ctx| {
            let source = State::new(TextStyle::default());
            let mut scene = configured(ctx, style, LayoutDirection::Rtl, &source);
            let original = (scene.card.id(), scene.heading.id(), scene.body.id());
            for align in [
                None,
                Some(TextAlign::Center),
                Some(TextAlign::Left),
                Some(TextAlign::Right),
                None,
            ] {
                source.update(|value| value.align = align);
                frames::idle(scene.as_mut(), ctx, (360., 400.)).unwrap();
                assert_all(&scene, align.unwrap_or(TextAlign::Right));
                assert_eq!(
                    (scene.card.id(), scene.heading.id(), scene.body.id()),
                    original
                );
            }
            scene.parent.configure(ctx, LayoutDirection::Ltr).unwrap();
            frames::idle(scene.as_mut(), ctx, (360., 400.)).unwrap();
            assert_all(&scene, TextAlign::Left);
        });
    }
}
#[test]
fn nearest_container_and_explicit_text_overrides_win_after_source_replacement() {
    for style in [Style::Nova, Style::Vega] {
        with_build_context(|ctx| {
            let source = State::new(TextStyle {
                align: Some(TextAlign::Center),
                ..Default::default()
            });
            let mut scene = configured(ctx, style, LayoutDirection::Rtl, &source);
            let header = State::new(TextStyle {
                align: Some(TextAlign::Right),
                ..Default::default()
            });
            ctx.provide_text_style(scene.header.id(), &header).unwrap();
            scene.heading.align(TextAlign::Left);
            frames::idle(scene.as_mut(), ctx, (360., 400.)).unwrap();
            assert_align(&scene.heading, TextAlign::Left);
            assert_align(&scene.copy, TextAlign::Right);
            assert_align(&scene.body, TextAlign::Center);
            assert_align(&scene.note, TextAlign::Center);
            ctx.provide_text_style(scene.header.id(), TextStyle::default())
                .unwrap();
            source.update(|value| value.align = Some(TextAlign::Right));
            frames::idle(scene.as_mut(), ctx, (360., 400.)).unwrap();
            assert_align(&scene.heading, TextAlign::Left);
            assert_align(&scene.copy, TextAlign::Right);
            assert_align(&scene.body, TextAlign::Right);
            scene.heading.inherit_text_style();
            source.update(|value| value.align = Some(TextAlign::Center));
            frames::idle(scene.as_mut(), ctx, (360., 400.)).unwrap();
            assert_all(&scene, TextAlign::Center);
        });
    }
}
#[component(hierarchy:outer {card {content {outer_text inner {nested {nested_content {inner_text}}}}}})]
struct NestedScene {
    #[child]
    outer: LayoutDirectionProvider<Rect>,
    #[child]
    card: Card,
    #[child]
    content: CardContent,
    #[child]
    outer_text: Text,
    #[child]
    inner: LayoutDirectionProvider<Rect>,
    #[child]
    nested: Card,
    #[child]
    nested_content: CardContent,
    #[child]
    inner_text: Text,
}
#[test]
fn nested_direction_reverses_logical_defaults_but_keeps_authored_physical_alignment() {
    for style in [Style::Nova, Style::Vega] {
        with_build_context(|ctx| {
            let theme = Theme::new(Mode::Light, style);
            let mut scene = NestedScene::build(ctx).unwrap();
            scene.outer.configure(ctx, LayoutDirection::Rtl).unwrap();
            scene.inner.configure(ctx, LayoutDirection::Ltr).unwrap();
            scene.outer.width(px(360.));
            let source = State::new(TextStyle::default());
            ctx.provide_text_style(scene.outer.id(), &source).unwrap();
            scene
                .card
                .configure(ctx, &theme, CardProps::default())
                .unwrap();
            scene
                .nested
                .configure(ctx, &theme, CardProps::default())
                .unwrap();
            scene.content.configure(ctx, &theme).unwrap();
            scene.nested_content.configure(ctx, &theme).unwrap();
            scene.outer_text.text("Outer direction".to_owned());
            scene.inner_text.text("Inner direction".to_owned());
            for align in [None, Some(TextAlign::Right), Some(TextAlign::Center), None] {
                source.update(|value| value.align = align);
                frames::idle(scene.as_mut(), ctx, (360., 400.)).unwrap();
                assert_align(&scene.outer_text, align.unwrap_or(TextAlign::Right));
                assert_align(&scene.inner_text, align.unwrap_or(TextAlign::Left));
            }
        });
    }
}
#[component(hierarchy:card {content {body}})]
struct DefaultScene {
    #[child]
    card: Card,
    #[child]
    content: CardContent,
    #[child]
    body: Text,
}
#[test]
fn unscoped_card_start_uses_its_default_ltr_inline_edge_for_any_script() {
    for style in [Style::Nova, Style::Vega] {
        for caption in ["Plain Latin", "مرحبا"] {
            with_build_context(|ctx| {
                let theme = Theme::new(Mode::Light, style);
                let mut scene = DefaultScene::build(ctx).unwrap();
                scene
                    .card
                    .configure(ctx, &theme, CardProps::default())
                    .unwrap();
                scene.card.width(px(360.));
                scene.content.configure(ctx, &theme).unwrap();
                scene.body.text(caption.to_owned());
                frames::idle(scene.as_mut(), ctx, (360., 200.)).unwrap();
                assert_align(&scene.body, TextAlign::Left);
            });
        }
    }
}
