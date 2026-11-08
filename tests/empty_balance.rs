#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    empty::{Empty, EmptyContent, EmptyDescription},
    gfx_ui::{
        build::Widget, elements::Text, layout::StyleExt, macros::component, prelude::*,
        testing::with_build_context,
    },
    style::Style,
    theme::{FONT_INTER, Mode, Theme},
};

#[component(hierarchy:root {description {message}})]
struct Scene {
    #[child]
    root: Empty,
    #[child]
    description: EmptyDescription,
    #[child]
    message: Text,
}

#[component(hierarchy:root {message})]
struct ContentScene {
    #[child]
    root: EmptyContent,
    #[child]
    message: Text,
}
#[test]
fn standalone_content_keeps_its_balanced_recipe_when_theme_is_applied_afterward() {
    for style in [Style::Nova, Style::Vega] {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let theme = Theme::new(Mode::Light, style);
            let mut scene = ContentScene::build(ctx).unwrap();
            scene.root.configure(ctx, &theme).unwrap();
            theme.provide_text_style(ctx, scene.root.id()).unwrap();
            scene.root.width(px(260.0)).height(px(100.0));
            scene
                .message
                .text("Your files will appear here when you upload a document.".to_owned())
                .width(px(260.0));
            frames::idle(scene.as_mut(), ctx, (400.0, 220.0)).unwrap();
            let lines: Vec<_> = scene
                .message
                .with_prepared_layout(|view| {
                    view.runs()
                        .map(|r| {
                            let first = r.glyphs.iter().map(|g| g.start).min().unwrap_or(0);
                            let last = r.glyphs.iter().map(|g| g.end).max().unwrap_or(0);
                            r.text[first..last].trim().to_owned()
                        })
                        .collect()
                })
                .unwrap();
            assert_eq!(
                lines,
                ["Your files will appear here", "when you upload a document."]
            );
            assert_eq!(scene.message.get_size(), (260.0, 40.0));
        });
    }
}

#[test]
fn empty_inherits_balanced_soft_wraps_without_changing_the_source_or_host_width() {
    for style in [Style::Nova, Style::Vega] {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let theme = Theme::new(Mode::Light, style);
            let mut scene = Scene::build(ctx).unwrap();
            scene.root.configure(ctx, &theme).unwrap();
            theme.provide_text_style(ctx, scene.root.id()).unwrap();
            scene.root.width(px(400.)).height(px(220.));
            scene.description.configure(ctx, &theme).unwrap();
            scene.description.width(px(260.));
            let source = "No tasks to show right now. Add a task to get started.";
            scene.message.text(source.to_owned()).width(px(260.));
            frames::idle(scene.as_mut(), ctx, (400., 220.)).unwrap();
            // Visual rows come from the prepared native projection. The retained buffer
            // remains unchanged logical source; native line breaking never injects newlines.
            let lines: Vec<_> = scene
                .message
                .with_prepared_layout(|layout| {
                    layout
                        .runs()
                        .map(|run| {
                            let start = run.glyphs.iter().map(|g| g.start).min().unwrap_or(0);
                            let end = run.glyphs.iter().map(|g| g.end).max().unwrap_or(0);
                            run.text[start..end].trim().to_owned()
                        })
                        .collect()
                })
                .unwrap();
            let buffer = scene.message.get_buffer();
            // Chromium156, actual Inter14/400, 260px host, unmodified text-wrap:balance.
            assert_eq!(
                lines,
                ["No tasks to show right now.", "Add a task to get started."]
            );
            assert_eq!(buffer.lines[0].text(), source);
            assert_eq!(ctx.tree.size(scene.message.id()).unwrap().0, 260.);
        });
    }
}
