#[path = "support/context.rs"]
mod fonts;
#[path = "support/frames.rs"]
mod frames;

use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        elements::Text,
        layout::StyleExt,
        macros::component,
        prelude::*,
        text::{TextStyle, TextWrapStyle},
    },
    questionnaire::{
        Questionnaire, QuestionnaireDescription, QuestionnaireEvents, QuestionnaireItem,
        QuestionnaireItemProps, QuestionnaireProps, QuestionnaireTitle,
    },
    style::Style,
    theme::{Mode, Theme},
};

#[component(hierarchy:root {item {title description}})]
struct Scene {
    #[child]
    root: Questionnaire,
    #[child]
    item: QuestionnaireItem,
    #[child]
    title: QuestionnaireTitle,
    #[child]
    description: QuestionnaireDescription,
}

const QUERY: &str = "Choose how this trading strategy will handle incoming orders.";
const PRETTY: [&str; 3] = [
    "Choose how this trading",
    "strategy will handle",
    "incoming orders.",
];
const AUTO: [&str; 3] = [
    "Choose how this trading",
    "strategy will handle incoming",
    "orders.",
];

fn verify(text: &Text, rows: &[&str], size: (f32, f32)) {
    let prepared = text
        .with_prepared_layout(|view| {
            view.runs()
                .map(|run| {
                    let start = run.glyphs.iter().map(|glyph| glyph.start).min().unwrap();
                    let end = run.glyphs.iter().map(|glyph| glyph.end).max().unwrap();
                    run.text[start..end].trim().to_owned()
                })
                .collect::<Vec<_>>()
        })
        .unwrap();
    assert_eq!(prepared, rows);
    assert_eq!(text.get_buffer().lines[0].text(), QUERY);
    assert_eq!(text.get_size(), size);
}

#[test]
fn questionnaire_title_and_description_match_pretty_wrapping_and_allow_overrides() {
    for (style, title_line) in [(Style::Nova, 22.), (Style::Vega, 24.)] {
        fonts::with_fonts(|ctx| {
            let theme = Theme::new(Mode::Light, style);
            let mut scene = Scene::build(ctx).unwrap();
            scene
                .root
                .configure(
                    ctx,
                    &theme,
                    QuestionnaireProps::default(),
                    QuestionnaireEvents::default(),
                )
                .unwrap();
            scene
                .item
                .configure(
                    ctx,
                    &theme,
                    &scene.root.context(),
                    QuestionnaireItemProps {
                        name: "order",
                        ..Default::default()
                    },
                )
                .unwrap();
            let question = scene.item.context().unwrap();
            scene
                .title
                .configure(ctx, &theme, &question, QUERY.to_owned())
                .unwrap();
            scene
                .description
                .configure(ctx, &theme, &question, QUERY.to_owned())
                .unwrap();
            let ids = [scene.title.id(), scene.description.id()];
            scene.title.root.width(px(240.));
            scene.description.root.width(px(200.));
            let viewport = (560., 400.);
            frames::idle(scene.as_mut(), ctx, viewport).unwrap();
            // The two widths and line breaks were measured on the pinned wrappers in Chromium.
            verify(&scene.title.root, &PRETTY, (240., title_line * 3.));
            verify(&scene.description.root, &PRETTY, (200., 60.));

            for id in ids {
                ctx.provide_text_style(
                    id,
                    TextStyle {
                        wrap_style: Some(TextWrapStyle::Auto),
                        ..Default::default()
                    },
                )
                .unwrap();
            }
            frames::idle(scene.as_mut(), ctx, viewport).unwrap();
            verify(&scene.title.root, &AUTO, (240., title_line * 3.));
            verify(&scene.description.root, &AUTO, (200., 60.));

            for id in ids {
                ctx.provide_text_style(id, TextStyle::default()).unwrap();
            }
            scene.title.root.width(px(520.));
            scene.description.root.width(px(520.));
            frames::idle(scene.as_mut(), ctx, viewport).unwrap();
            verify(&scene.title.root, &[QUERY], (520., title_line));
            verify(&scene.description.root, &[QUERY], (520., 20.));

            scene.title.root.width(px(240.));
            scene.description.root.width(px(200.));
            frames::idle(scene.as_mut(), ctx, viewport).unwrap();
            verify(&scene.title.root, &PRETTY, (240., title_line * 3.));
            verify(&scene.description.root, &PRETTY, (200., 60.));
            assert_eq!([scene.title.id(), scene.description.id()], ids);
        });
    }
}
