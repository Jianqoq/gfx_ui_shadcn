#[path = "../examples/support/button_group_input_group_fixture.rs"]
mod fixture;
#[path = "support/frames.rs"]
mod frames;

use gfx_ui_shadcn::{
    button_group::{ButtonGroupState, Orientation},
    gfx_ui::{
        build::Widget, lib::taffy::LengthPercentage, testing::with_build_context, var::StateCell,
    },
    style::Style,
    theme::{FONT_INTER, Mode, Theme},
};
use serde_json::Value;

#[test]
fn input_group_slot_and_descendants_follow_browser_join_geometry() {
    let reference: Value = serde_json::from_str(include_str!(
        "fixtures/button-group-input-group-browser.json"
    ))
    .unwrap();
    let mut errors = Vec::new();
    for profile in reference["profiles"].as_array().unwrap() {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let theme = Theme::new(
                if profile["mode"] == "dark" {
                    Mode::Dark
                } else {
                    Mode::Light
                },
                if profile["style"] == "vega" {
                    Style::Vega
                } else {
                    Style::Nova
                },
            );
            let orientation = if profile["orientation"] == "vertical" {
                Orientation::Vertical
            } else {
                Orientation::Horizontal
            };
            let state = ButtonGroupState {
                orientation: StateCell::new(orientation),
            };
            let mut scene = fixture::Scene::build(ctx).unwrap();
            scene.configure(&theme, &state).unwrap();
            let snap = frames::idle(scene.as_mut(), ctx, (520., 640.)).unwrap();
            let bounds = |id: &str| {
                snap.unique_node_by_automation_id(id)
                    .unwrap_or_else(|| panic!("missing native node {id}, profile {profile}"))
                    .bounds
            };
            let mut compare = |key: &str, actual: [f32; 4], expected: &Value| {
                let expected: [f32; 4] = serde_json::from_value(expected.clone()).unwrap();
                if !actual
                    .into_iter()
                    .zip(expected)
                    .all(|(a, b)| (a - b).abs() <= 0.07)
                {
                    errors.push(format!(
                        "{}/{}/{} {key}: native {actual:?}, source {expected:?}",
                        profile["style"], profile["mode"], profile["orientation"]
                    ));
                }
            };
            let native_groups = [
                &scene.first,
                &scene.middle,
                &scene.last,
                &scene.single,
                &scene.intrinsic,
            ];
            for (native, group) in native_groups
                .into_iter()
                .zip(profile["groups"].as_array().unwrap())
            {
                let [content]: [_; 1] = ctx.tree.children(native.id()).unwrap().try_into().unwrap();
                let slots = ctx.tree.children(content).unwrap();
                let members = group["members"].as_array().unwrap();
                assert_eq!(slots.len(), members.len());
                let row = group["name"].as_str().unwrap();
                let parent = bounds(row);
                for (slot, member) in slots.into_iter().zip(members) {
                    let tag = member["name"].as_str().unwrap();
                    let id = format!("{row}-{tag}");
                    let actual = bounds(&id);
                    // Automatic width requires an HTML-style intrinsic text field measure.
                    // The group still uses the same source-owned outer borders at that width.
                    let definite_width = matches!(row, "first" | "middle" | "last");
                    if definite_width {
                        compare(
                            &id,
                            [
                                actual.x - parent.x,
                                actual.y - parent.y,
                                actual.width,
                                actual.height,
                            ],
                            &member["bounds"],
                        );
                    }
                    if tag == "amount" {
                        let borders = ctx.tree.taffy_style(slot).unwrap().border;
                        for (offset, width) in
                            [borders.top, borders.right, borders.bottom, borders.left]
                                .into_iter()
                                .enumerate()
                        {
                            let source = member["outline"][4 + offset].as_f64().unwrap() as f32;
                            assert_eq!(width, LengthPercentage::length(source), "{id} {offset}");
                        }
                        for part in ["input", "addon"].into_iter().filter(|_| definite_width) {
                            let id = format!("{row}-{part}");
                            let child = bounds(&id);
                            compare(
                                &id,
                                [
                                    child.x - actual.x,
                                    child.y - actual.y,
                                    child.width,
                                    child.height,
                                ],
                                &member[part],
                            );
                        }
                    }
                }
            }
        });
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}
