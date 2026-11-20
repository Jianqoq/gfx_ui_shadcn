#[path = "../examples/support/input_columns_fixture.rs"]
mod fixture;
#[path = "support/context.rs"]
mod font_context;
#[path = "support/frames.rs"]
mod frames;

use gfx_ui_shadcn::{
    gfx_ui::{build::Widget, semantics::AutomationValue},
    input::DEFAULT_INPUT_COLUMNS,
    style::Style,
    theme::{Mode, Theme},
};
use serde_json::Value;
use std::num::NonZeroU32;

#[test]
fn input_columns_follow_browser_defaults_and_explicit_sizes_without_replacing_the_editor() {
    let source: Value =
        serde_json::from_str(include_str!("fixtures/input-columns-browser.json")).unwrap();
    for profile in source["profiles"].as_array().unwrap() {
        font_context::with_fonts(|ctx| {
            let viewport = (profile["width"].as_f64().unwrap() as f32, 340.);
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
            let mut scene = fixture::Scene::build(ctx).unwrap();
            let values = fixture::values();
            scene.configure(ctx, &theme, &values).unwrap();
            let columns = scene.columns();
            assert!(
                columns
                    .iter()
                    .all(|count| count.get_val() == DEFAULT_INPUT_COLUMNS)
            );
            let initial = frames::idle(scene.as_mut(), ctx, viewport).unwrap();
            let node_ids =
                fixture::EDITORS.map(|id| initial.unique_node_by_automation_id(id).unwrap().id);
            let mut compare = |expected: &Value| {
                let actual = frames::idle(scene.as_mut(), ctx, viewport).unwrap();
                for ((tag, id), width) in fixture::EDITORS
                    .into_iter()
                    .zip(node_ids)
                    .zip(expected.as_array().unwrap())
                {
                    let editor = actual.unique_node_by_automation_id(tag).unwrap();
                    assert_eq!(editor.id, id, "{tag} was replaced");
                    assert_eq!(
                        editor.bounds.width,
                        width.as_f64().unwrap() as f32,
                        "{tag}, {profile}"
                    );
                }
            };
            compare(&profile["defaultWidths"]);
            for change in profile["changes"].as_array().unwrap() {
                let count = NonZeroU32::new(change["columns"].as_u64().unwrap() as u32).unwrap();
                columns
                    .iter()
                    .for_each(|columns| columns.set_if_changed(count));
                compare(&change["widths"]);
                values[1].value.set(fixture::LONG_VALUE.to_owned());
                compare(&change["widths"]);
            }
            columns
                .iter()
                .for_each(|columns| columns.set_if_changed(DEFAULT_INPUT_COLUMNS));
            compare(&profile["defaultWidths"]);
            columns[0].set(NonZeroU32::MIN);
            let mut expected = profile["defaultWidths"].clone();
            expected[0] = profile["changes"][0]["widths"][0].clone();
            compare(&expected);
            let final_state = frames::idle(scene.as_mut(), ctx, viewport).unwrap();
            let editor = final_state.unique_node_by_automation_id("grouped").unwrap();
            assert_eq!(
                editor.value,
                Some(AutomationValue::Text(fixture::LONG_VALUE.to_owned()))
            );
        });
    }
}
