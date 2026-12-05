use gfx_ui_shadcn::{
    gfx_ui::{
        Brush, Color,
        build::Widget,
        elements::{Rect, Svg, Text},
        layout::StyleExt,
        macros::component,
        motion::MotionPolicy,
        prelude::*,
        testing::{semantic_snapshot, with_build_context},
        text::{TextStyle, TextStyleScope, TextWeight},
        var::State,
    },
    theme::{FONT_INTER, Theme},
    toggle::{Toggle, ToggleEvents, ToggleProps, ToggleSize, ToggleState},
};

const ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M5 12h14M12 5v14"/></svg>"#;

#[component(hierarchy:root {icon label})]
struct Authored {
    #[child]
    root: Rect,
    #[child]
    icon: Svg,
    #[child]
    label: Text,
}

#[test]
fn an_authored_toggle_child_receives_the_recipe_icon_size_and_typography() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let mut toggle = Toggle::build(ctx).unwrap();
        toggle
            .configure(
                ctx,
                &theme,
                &ToggleState::default(),
                ToggleProps {
                    size: ToggleSize::Sm,
                    custom: true,
                    ..Default::default()
                },
                ToggleEvents::default(),
            )
            .unwrap();
        toggle
            .content
            .handle()
            .push_with::<Authored, _>(|child, _| {
                child
                    .root
                    .flex_direction(flex_row())
                    .align_items(align_center())
                    .gap(px(4.0));
                child.icon.data(ICON)?;
                child.icon.automation_id("plain-icon");
                child
                    .label
                    .text("Inherited".to_owned())
                    .automation_id("plain-label");
                Ok(())
            })
            .unwrap();
        let tree = semantic_snapshot(toggle.as_mut(), ctx, (400., 180.)).unwrap();
        let icon = tree
            .unique_node_by_automation_id("plain-icon")
            .unwrap()
            .bounds;
        let text = tree
            .unique_node_by_automation_id("plain-label")
            .unwrap()
            .bounds;
        assert_eq!((icon.width, icon.height), (14.0, 14.0));
        assert_eq!(text.height, 20.0);
    });
}

#[component(hierarchy:root {toggle})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    toggle: Toggle,
}

#[test]
fn authored_toggle_defaults_follow_ancestor_replacement_and_keep_local_fields() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut scene = Scene::build(ctx).unwrap();
        let initial = Color::rgb(36, 113, 106);
        let updated = Color::rgb(40, 70, 175);
        let explicit = Color::rgb(161, 38, 118);
        let style = State::new(TextStyle {
            color: Some(Brush::Solid(initial)),
            ..Default::default()
        });
        ctx.provide_text_style(scene.id(), &style).unwrap();
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        scene
            .toggle
            .configure(
                ctx,
                &theme,
                &ToggleState::default(),
                ToggleProps {
                    label: "Switch",
                    ..Default::default()
                },
                ToggleEvents::default(),
            )
            .unwrap();
        ctx.provide_text_style(
            scene.toggle.content.id(),
            TextStyle {
                color: Some(Brush::Solid(explicit)),
                weight: Some(TextWeight::BOLD),
                ..Default::default()
            },
        )
        .unwrap();
        let label = ctx
            .text_style_reader(scene.toggle.label.id(), TextStyleScope::Ancestors)
            .unwrap();
        let content = ctx
            .text_style_reader(scene.toggle.content.id(), TextStyleScope::SelfAndAncestors)
            .unwrap();
        for color in [initial, updated] {
            style.update(|style| style.color = Some(Brush::Solid(color)));
            semantic_snapshot(scene.as_mut(), ctx, (400.0, 180.0)).unwrap();
            label.prepare(ctx).unwrap();
            content.prepare(ctx).unwrap();
            assert_eq!(scene.toggle.foreground().get_val(), color);
            assert_eq!(label.source().get_ref().color, Some(Brush::Solid(color)));
            assert_eq!(label.source().get_ref().weight, Some(TextWeight::MEDIUM));
            assert_eq!(
                content.source().get_ref().color,
                Some(Brush::Solid(explicit))
            );
            assert_eq!(content.source().get_ref().weight, Some(TextWeight::BOLD));
            assert_eq!(content.source().get_ref().font_size, Some(14.0));
        }
    });
}
