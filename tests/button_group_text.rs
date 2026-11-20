//! The component's typography and SVG defaults are owned by its actual surface.
#[path = "support/frames.rs"]
mod frames;

#[path = "../examples/support/button_group_text_fixture.rs"]
mod fixture;

use gfx_ui_shadcn::{
    button_group::{ButtonGroupText, ButtonGroupTextProps},
    gfx_ui::{
        Brush, Color,
        build::Widget,
        elements::{Rect, Svg, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        testing::with_build_context,
        text::{Family, TextStyle, TextStyleScope, TextWeight},
        var::State,
    },
    theme::{FONT_INTER, Theme},
};

const ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"><rect width="24" height="24" fill="currentColor"/></svg>"#;

#[component(hierarchy:root {part})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    part: ButtonGroupText,
}

#[test]
fn group_text_styles_late_children_and_preserves_authored_inheritance() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut scene = Scene::build(ctx).unwrap();
        scene
            .root
            .flex_direction(flex_column())
            .align_items(align_start());
        let theme = Theme::default();
        let red = Color::rgba(174, 25, 57, 1.);
        let blue = Color::rgba(23, 75, 171, 1.);
        let ancestor = State::new(TextStyle {
            family: Some(Family::Monospace),
            font_size: Some(24.),
            line_height: Some(32.0.into()),
            weight: Some(TextWeight::BOLD),
            color: Some(Brush::Solid(red)),
            ..Default::default()
        });
        ctx.provide_text_style(scene.root.id(), &ancestor).unwrap();
        scene
            .part
            .configure(
                &theme,
                ButtonGroupTextProps {
                    text: "Prefix",
                    custom: true,
                    ..Default::default()
                },
            )
            .unwrap();
        frames::idle(scene.as_mut(), ctx, (320., 120.)).unwrap();

        let content = scene.part.content.handle();
        content
            .push_with::<Text, _>(|text, _| {
                text.text("Late child".to_owned())
                    .automation_id("late-text");
                Ok(())
            })
            .unwrap();
        content
            .push_with::<Svg, _>(|svg, _| {
                svg.data(ICON)?;
                svg.automation_id("default-icon");
                Ok(())
            })
            .unwrap();
        content
            .push_with::<Svg, _>(|svg, _| {
                svg.data(ICON)?;
                svg.width(px(20.))
                    .height(px(18.))
                    .automation_id("authored-icon");
                Ok(())
            })
            .unwrap();

        let inherited = scene.part.text.id();
        let reading = ctx
            .text_style_reader(inherited, TextStyleScope::SelfAndAncestors)
            .unwrap();
        let before = frames::idle(scene.as_mut(), ctx, (320., 120.)).unwrap();
        reading.prepare(ctx).unwrap();
        let lookup = |id| before.unique_node_by_automation_id(id).unwrap();
        assert_eq!(
            lookup("late-text").bounds.height,
            20.,
            "late child line height"
        );
        assert_eq!(scene.part.text.get_font_size(), 14.);
        assert_eq!(scene.part.text.get_line_height(), 20.);
        assert_eq!(reading.source().get_ref().weight, Some(TextWeight::MEDIUM));
        assert_eq!(reading.source().get_ref().family, Some(Family::Monospace));
        assert_eq!(reading.source().get_ref().color, Some(Brush::Solid(red)));
        assert_eq!(lookup("default-icon").bounds.width, 16.);
        assert_eq!(lookup("default-icon").bounds.height, 16.);
        assert_eq!(lookup("authored-icon").bounds.width, 20.);
        assert_eq!(lookup("authored-icon").bounds.height, 18.);

        let mut replacement = ancestor.get_ref().clone();
        replacement.color = Some(Brush::Solid(blue));
        ancestor.set(replacement);
        let after = frames::idle(scene.as_mut(), ctx, (320., 120.)).unwrap();
        reading.prepare(ctx).unwrap();
        assert_eq!(reading.source().get_ref().color, Some(Brush::Solid(blue)));
        for name in ["late-text", "default-icon", "authored-icon"] {
            let old = lookup(name);
            let new = after.unique_node_by_automation_id(name).unwrap();
            assert_eq!(new.id, old.id);
            assert_eq!(new.bounds, old.bounds);
        }
    });
}

// The native wrapper owns typography fields while the actual button owns semantics and authored overrides.
#[test]
fn authored_render_retains_native_action_and_same_root_style_precedence() {
    use fixture::AuthoredAction;
    use gfx_ui_shadcn::{
        button_group::{ButtonGroupTextRender, ButtonGroupTextRenderProps},
        data::SourceElement,
        gfx_ui::{semantics::SemanticRole, var::StateCell},
    };
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut part = ButtonGroupTextRender::<AuthoredAction>::build(ctx).unwrap();
        let theme = Theme::default();
        let presses = StateCell::new(0);
        part.root.configure(ctx, &presses);
        let root = part.id();
        let caption = part.root.caption.id();
        let native = Color::rgb(174, 25, 57);
        let custom = Color::rgb(71, 105, 31);
        ctx.provide_default_text_style(
            root,
            TextStyle {
                family: Some(Family::Monospace),
                color: Some(Brush::Solid(native)),
                ..Default::default()
            },
        )
        .unwrap();
        let authored = State::new(TextStyle::default());
        ctx.provide_text_style(root, &authored).unwrap();
        let render = ButtonGroupTextRenderProps {
            element: Some(SourceElement::Button),
            ..Default::default()
        };
        part.configure_render(ctx, &theme, render).unwrap();
        let reading = ctx
            .text_style_reader(caption, TextStyleScope::SelfAndAncestors)
            .unwrap();
        let before = frames::idle(part.as_mut(), ctx, (320., 120.)).unwrap();
        let action = before.unique_node_by_automation_id("rendered").unwrap();
        assert_eq!(action.role, SemanticRole::Button);
        assert!(action.focusable && action.invokable && !action.disabled);
        reading.prepare(ctx).unwrap();
        assert_eq!(reading.source().get_ref().color, Some(Brush::Solid(native)));
        assert_eq!(reading.source().get_ref().family, Some(Family::Monospace));
        assert_eq!(part.root.caption.get_font_size(), 14.);
        assert_eq!(part.root.caption.get_line_height(), 20.);

        authored.set(TextStyle {
            font_size: Some(17.),
            line_height: Some(24.0.into()),
            weight: Some(TextWeight(600)),
            color: Some(Brush::Solid(custom)),
            ..Default::default()
        });
        part.configure_render(ctx, &theme, render).unwrap();
        let after = frames::idle(part.as_mut(), ctx, (320., 120.)).unwrap();
        let restored = after.unique_node_by_automation_id("rendered").unwrap();
        assert_eq!((root, caption), (part.id(), part.root.caption.id()));
        assert_eq!(action.id, restored.id);
        assert!(restored.focusable && restored.invokable);
        assert_eq!(part.root.caption.get_font_size(), 17.);
        assert_eq!(part.root.caption.get_line_height(), 24.);
        reading.prepare(ctx).unwrap();
        assert_eq!(reading.source().get_ref().color, Some(Brush::Solid(custom)));
        assert_eq!(reading.source().get_ref().weight, Some(TextWeight(600)));
    });
}
