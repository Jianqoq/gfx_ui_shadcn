use gfx_ui_shadcn::{
    gfx_ui::animation::VisualTransition,
    gfx_ui::{
        build::Widget,
        elements::{Rect, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        testing::{semantic_snapshot, with_build_context},
        text::{TextStyle, TextWeight},
        var::State,
    },
    input_group::{
        InputGroupButton, InputGroupButtonEvents, InputGroupButtonProps, InputGroupButtonSize,
        InputGroupText,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::sync::OnceLock;
const PLUS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 5v14M5 12h14"/></svg>"#;
fn reference() -> &'static Value {
    static DATA: OnceLock<Value> = OnceLock::new();
    DATA.get_or_init(|| {
        let j: Value =
            serde_json::from_str(include_str!("fixtures/input-group-browser.json")).unwrap();
        for (file, bytes) in [
            (
                "upstream/base/input-group.tsx",
                include_bytes!("../upstream/base/input-group.tsx").as_slice(),
            ),
            (
                "upstream/base/button.tsx",
                include_bytes!("../upstream/base/button.tsx").as_slice(),
            ),
            (
                "upstream/styles/nova.css",
                include_bytes!("../upstream/styles/nova.css").as_slice(),
            ),
            (
                "upstream/styles/vega.css",
                include_bytes!("../upstream/styles/vega.css").as_slice(),
            ),
            (
                "tests/fixtures/input-group-cases.json",
                include_bytes!("fixtures/input-group-cases.json").as_slice(),
            ),
            (
                "reference/input-groups.tsx",
                include_bytes!("../reference/input-groups.tsx").as_slice(),
            ),
            (
                "reference/capture-input-groups.mjs",
                include_bytes!("../reference/capture-input-groups.mjs").as_slice(),
            ),
            (
                "reference/generate.mjs",
                include_bytes!("../reference/generate.mjs").as_slice(),
            ),
        ] {
            assert_eq!(
                j["sources"][file].as_str().unwrap(),
                format!("{:x}", Sha256::digest(bytes)),
                "{file}"
            );
        }
        j
    })
}
fn near(a: f32, b: f64) {
    assert!((a as f64 - b).abs() < 0.04, "{a} != {b}");
}
#[component(hierarchy:root {button})]
struct ButtonScene {
    #[child]
    root: Rect,
    #[child]
    button: InputGroupButton,
}
#[test]
fn all_group_button_sizes_match_official_source_intrinsic_dimensions() {
    for (style, wire) in [(Style::Nova, "nova"), (Style::Vega, "vega")] {
        for (size, name) in [
            (InputGroupButtonSize::Xs, "xs"),
            (InputGroupButtonSize::Sm, "sm"),
            (InputGroupButtonSize::IconXs, "icon-xs"),
            (InputGroupButtonSize::IconSm, "icon-sm"),
        ] {
            with_build_context(|ctx| {
                ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
                let theme = Theme::new(Mode::Light, style);
                theme.motion.set(VisualTransition::Instant);
                let mut scene = ButtonScene::build(ctx).unwrap();
                scene
                    .root
                    .width(px(760.))
                    .height(px(540.))
                    .align_items(align_start())
                    .flex_direction(flex_column());
                let icon = matches!(
                    size,
                    InputGroupButtonSize::IconXs | InputGroupButtonSize::IconSm
                );
                scene
                    .button
                    .configure(
                        ctx,
                        &theme,
                        InputGroupButtonProps {
                            label: if icon { "" } else { "Send" },
                            size,
                            leading_icon: icon.then_some(PLUS),
                            accessible_name: Some("Send"),
                            ..Default::default()
                        },
                        InputGroupButtonEvents::default(),
                    )
                    .unwrap();
                scene.button.automation_id("action");
                let snapshot = semantic_snapshot(scene.as_mut(), ctx, (760., 540.)).unwrap();
                let action = snapshot.unique_node_by_automation_id("action").unwrap();
                let report = reference()["reports"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|r| {
                        r["style"] == wire
                            && r["mode"] == "light"
                            && r["spec"]["name"] == format!("button-{name}")
                    })
                    .unwrap();
                let expected = report["phases"][0]["state"]["parts"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|p| p["id"] == "action")
                    .unwrap();
                near(
                    action.bounds.width,
                    expected["box"]["width"].as_f64().unwrap(),
                );
                near(
                    action.bounds.height,
                    expected["box"]["height"].as_f64().unwrap(),
                );
                near(scene.button.root.label.get_font_size(), 14.);
            });
        }
    }
}
#[test]
fn reconfiguration_retires_old_size_and_failed_assets_preserve_the_current_button() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        let mut scene = ButtonScene::build(ctx).unwrap();
        scene
            .root
            .width(px(760.))
            .height(px(540.))
            .align_items(align_start());
        scene
            .button
            .configure(
                ctx,
                &theme,
                InputGroupButtonProps {
                    label: "Original",
                    size: InputGroupButtonSize::Sm,
                    ..Default::default()
                },
                InputGroupButtonEvents::default(),
            )
            .unwrap();
        scene.button.automation_id("action");
        let first = semantic_snapshot(scene.as_mut(), ctx, (760., 540.)).unwrap();
        let id = first.unique_node_by_automation_id("action").unwrap().id;
        assert!(
            scene
                .button
                .configure(
                    ctx,
                    &theme,
                    InputGroupButtonProps {
                        label: "Broken",
                        leading_icon: Some("invalid svg"),
                        ..Default::default()
                    },
                    InputGroupButtonEvents::default()
                )
                .is_err()
        );
        theme.style.set(Style::Vega);
        let current = semantic_snapshot(scene.as_mut(), ctx, (760., 540.)).unwrap();
        let action = current.unique_node_by_automation_id("action").unwrap();
        assert_eq!(action.id, id);
        assert_eq!(action.name.as_deref(), Some("Original"));
        near(action.bounds.height, 36.);
        scene
            .button
            .configure(
                ctx,
                &theme,
                InputGroupButtonProps {
                    label: "Small",
                    ..Default::default()
                },
                InputGroupButtonEvents::default(),
            )
            .unwrap();
        theme.style.set(Style::Nova);
        let last = semantic_snapshot(scene.as_mut(), ctx, (760., 540.)).unwrap();
        let action = last.unique_node_by_automation_id("action").unwrap();
        assert_eq!(action.id, id);
        near(action.bounds.height, 24.);
    });
}
#[component(hierarchy:root {part {copy} expected})]
struct TextScene {
    #[child]
    root: Rect,
    #[child]
    part: InputGroupText,
    #[child]
    copy: Text,
    #[child]
    expected: Text,
}
#[test]
fn group_text_retains_authored_children_and_inherits_weight_while_setting_its_own_size() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        let mut scene = TextScene::build(ctx).unwrap();
        scene
            .root
            .width(px(760.))
            .height(px(540.))
            .align_items(align_start())
            .flex_direction(flex_column());
        let inherited = State::new(TextStyle {
            family: Some(FONT_FAMILY),
            font_size: Some(32.),
            line_height: Some(44.),
            weight: Some(TextWeight::BOLD),
            ..Default::default()
        });
        ctx.provide_text_style(scene.root.id(), &inherited).unwrap();
        scene.part.configure(ctx, &theme).unwrap();
        scene.copy.text("USD".to_owned());
        scene
            .expected
            .text("USD".to_owned())
            .family(FONT_FAMILY)
            .font_size(14.)
            .line_height(20.)
            .weight(TextWeight::BOLD);
        let child = scene.copy.id();
        semantic_snapshot(scene.as_mut(), ctx, (760., 540.)).unwrap();
        near(scene.copy.get_font_size(), 14.);
        near(scene.copy.get_size().0, scene.expected.get_size().0 as f64);
        near(scene.copy.get_size().1, 20.);
        inherited.set(TextStyle {
            family: Some(FONT_FAMILY),
            weight: Some(TextWeight::NORMAL),
            ..Default::default()
        });
        scene.expected.weight(TextWeight::NORMAL);
        semantic_snapshot(scene.as_mut(), ctx, (760., 540.)).unwrap();
        assert_eq!(scene.copy.id(), child);
        near(scene.copy.get_font_size(), 14.);
        near(scene.copy.get_size().0, scene.expected.get_size().0 as f64);
    });
}
#[test]
fn a_foreign_window_cannot_reconfigure_the_group_parts() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut button = InputGroupButton::build(ctx).unwrap();
        let mut text = InputGroupText::build(ctx).unwrap();
        with_build_context(|foreign| {
            assert!(
                button
                    .configure(
                        foreign,
                        &theme,
                        InputGroupButtonProps {
                            label: "Foreign",
                            ..Default::default()
                        },
                        InputGroupButtonEvents::default()
                    )
                    .is_err()
            );
            assert!(text.configure(foreign, &theme).is_err());
        });
    });
}
