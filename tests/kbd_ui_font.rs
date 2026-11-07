//! The Windows source font-mono stack selects Consolas for raw KbdGroup text.
#![cfg(target_os = "windows")]
#[path = "support/context.rs"]
mod font_context;
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        elements::{Rect, Text},
        lib::cosmic_text::{Family, fontdb::Query},
        macros::component,
        text::TextStyle,
    },
    kbd::{Kbd, KbdGroup, KbdProps},
    theme::Theme,
};
#[component(hierarchy:root {group {plain key}})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    group: KbdGroup,
    #[child]
    plain: Text,
    #[child]
    key: Kbd,
}
#[test]
fn raw_group_text_uses_the_source_ui_mono_stack_and_nested_kbd_keeps_inter() {
    font_context::with_fonts(|ctx| {
        let theme = Theme::default();
        let mut scene = Scene::build(ctx).unwrap();
        theme.provide_text_style(ctx, scene.id()).unwrap();
        ctx.provide_text_style(
            scene.id(),
            TextStyle {
                font_size: Some(14.),
                line_height: Some(20.0.into()),
                ..Default::default()
            },
        )
        .unwrap();
        scene.plain.text("+".to_owned());
        scene
            .key
            .configure(
                &theme,
                KbdProps {
                    label: "K",
                    ..Default::default()
                },
            )
            .unwrap();
        frames::idle(scene.as_mut(), ctx, (160., 60.)).unwrap();
        assert_eq!(
            scene.plain.get_buffer().lines[0]
                .attrs_list()
                .defaults()
                .family,
            Family::Name("Consolas"),
            "font-mono's named fallback stack was reduced to a different generic face"
        );
        assert_eq!(scene.plain.get_font_size(), 14.);
        assert_eq!(scene.plain.get_line_height(), 20.);
        assert_eq!(
            scene.key.label.get_buffer().lines[0]
                .attrs_list()
                .defaults()
                .family,
            Family::Name("Inter")
        );
        let expected = ctx
            .font_system
            .db()
            .query(&Query {
                families: &[Family::Name("Consolas")],
                ..Default::default()
            })
            .expect("Windows source oracle's Consolas face must be installed");
        let buffer = scene.plain.get_buffer();
        let glyphs: Vec<_> = buffer
            .layout_runs()
            .flat_map(|run| run.glyphs.iter())
            .collect();
        assert!(!glyphs.is_empty());
        assert!(
            glyphs.iter().all(|glyph| glyph.font_id == expected),
            "the declared font and actual shaped face differ"
        );
    });
}
