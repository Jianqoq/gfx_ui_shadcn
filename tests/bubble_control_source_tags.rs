//! Compose actual controls inside BubbleReactions and compare the source's button selector.
#[path = "support/frames.rs"]
mod frames;

use gfx_ui_shadcn::{
    bubble::{Bubble, BubbleGroup, BubbleReactions},
    combobox::{Combobox, ComboboxChip, ComboboxChipProps, ComboboxChips, ComboboxState},
    gfx_ui::{
        build::{BuildContext, Widget},
        layout::StyleExt,
        lib::taffy::Display,
        macros::component,
        prelude::*,
        testing::with_build_context,
    },
    select::{Select, SelectState, SelectTrigger, SelectTriggerProps},
    style::Style,
    theme::{FONT_INTER, Mode, Theme},
};
use serde_json::Value;
use sha2::{Digest, Sha256};

#[component(hierarchy:root {select_bubble {select_reactions {select trigger}} chip_bubble {chip_reactions {combo chips {chip}}}})]
struct Scene {
    #[child]
    root: BubbleGroup,
    #[child]
    select_bubble: Bubble,
    #[child]
    select_reactions: BubbleReactions,
    #[child]
    select: Select,
    #[child]
    trigger: SelectTrigger,
    #[child]
    chip_bubble: Bubble,
    #[child]
    chip_reactions: BubbleReactions,
    #[child]
    combo: Combobox,
    #[child]
    chips: ComboboxChips,
    #[child]
    chip: ComboboxChip,
}

fn compare(ctx: &mut BuildContext, theme: &Theme, states: &[Value]) -> Vec<String> {
    ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
    let mut scene = Scene::build(ctx).unwrap();
    scene.root.configure(ctx).unwrap();
    scene.root.width(px(320.)).gap(px(64.));
    theme.provide_text_style(ctx, scene.root.id()).unwrap();
    for bubble in [&mut scene.select_bubble, &mut scene.chip_bubble] {
        bubble.configure(ctx, Default::default()).unwrap();
        bubble.width(px(210.)).height(px(52.));
    }
    for reactions in [&mut scene.select_reactions, &mut scene.chip_reactions] {
        reactions.configure(ctx, theme, Default::default()).unwrap();
    }
    let select = SelectState::default();
    scene
        .select
        .configure(ctx, &select, Default::default())
        .unwrap();
    let select_ctx = scene.select.context();
    let combo = ComboboxState::multiple_values(vec!["Like".to_owned()]);
    scene
        .combo
        .configure(ctx, &combo, Default::default(), None, None)
        .unwrap();
    scene
        .chips
        .configure(ctx, theme, &scene.combo.context())
        .unwrap();
    scene.chip.content.text("Like".to_owned());
    let chips_ctx = scene.chips.context();
    let retained = [
        scene.trigger.id(),
        scene.chip.id(),
        scene.chip.remove_button().id(),
    ];
    let mut failures = Vec::new();

    for expected in states {
        let phase = expected["phase"].as_str().unwrap();
        let custom = phase == "custom";
        let disabled = phase == "disabled";
        let hidden = phase == "css-hidden";
        select.disabled.set(disabled);
        combo.disabled.set(disabled);
        scene
            .trigger
            .configure(
                ctx,
                theme,
                &select_ctx,
                SelectTriggerProps {
                    accessible_name: Some("Choose reaction"),
                    native_button: !custom,
                    ..Default::default()
                },
            )
            .unwrap();
        scene
            .trigger
            .display(if hidden { Display::None } else { Display::Flex });
        scene
            .chips
            .display(if hidden { Display::None } else { Display::Flex });
        scene
            .chip
            .configure(
                ctx,
                theme,
                &chips_ctx,
                ComboboxChipProps {
                    show_remove: !custom,
                },
            )
            .unwrap();
        frames::idle(scene.as_mut(), ctx, (320., 420.)).unwrap();
        assert_eq!(
            retained,
            [
                scene.trigger.id(),
                scene.chip.id(),
                scene.chip.remove_button().id()
            ]
        );

        for (name, id) in [
            ("select", scene.select_reactions.id()),
            ("chip", scene.chip_reactions.id()),
        ] {
            let pads = ctx.tree.layout(id).unwrap().padding;
            let actual = [pads.left, pads.top, pads.right, pads.bottom].map(f64::from);
            let wanted: Vec<_> = expected[name]["padding"]
                .as_array()
                .unwrap()
                .iter()
                .map(|value| value.as_f64().unwrap())
                .collect();
            if actual.as_slice() != wanted {
                failures.push(format!(
                    "{phase} {name}: native {actual:?}, browser {wanted:?}"
                ));
            }
        }
    }
    failures
}

#[test]
fn reactions_use_the_actual_select_and_combobox_button_source_tags() {
    let report: Value = serde_json::from_str(include_str!(
        "fixtures/bubble-control-source-tags-browser.json"
    ))
    .unwrap();
    for (relative, sha256) in report["sources"].as_object().unwrap() {
        let source =
            std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)).unwrap();
        assert_eq!(
            format!("{:x}", Sha256::digest(source)),
            sha256.as_str().unwrap(),
            "{relative}"
        );
    }
    let states = report["states"].as_array().unwrap();
    assert_eq!(states.len(), 5);
    let mut failures = Vec::new();
    for palette in report["themes"].as_array().unwrap() {
        let theme = Theme::new(
            if palette["mode"] == "dark" {
                Mode::Dark
            } else {
                Mode::Light
            },
            if palette["style"] == "vega" {
                Style::Vega
            } else {
                Style::Nova
            },
        );
        failures.extend(with_build_context(|ctx| compare(ctx, &theme, states)));
    }
    assert!(
        failures.is_empty(),
        "{} mismatches\n{}",
        failures.len(),
        failures.join("\n")
    );
}
