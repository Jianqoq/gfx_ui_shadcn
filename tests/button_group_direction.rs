//! Check live ButtonGroup direction and physical joins against the installed browser source.
#[path = "support/frames.rs"]
mod frames;

#[path = "../examples/support/button_group_direction_fixture.rs"]
mod fixture;

use fixture::Scene;
use gfx_ui_shadcn::{
    button_group::Orientation,
    gfx_ui::{build::Widget, testing::with_build_context},
    layout_direction::LayoutDirection,
    style::Style,
    theme::{FONT_INTER, Mode, Theme},
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::Path;

#[test]
fn rtl_changes_horizontal_layout_without_changing_source_order_or_physical_joining() {
    let oracle: Value =
        serde_json::from_str(include_str!("fixtures/button-group-direction-browser.json")).unwrap();
    for (relative, digest) in oracle["sources"].as_object().unwrap() {
        let source = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)).unwrap();
        assert_eq!(
            format!("{:x}", Sha256::digest(source)),
            digest.as_str().unwrap(),
            "{relative}"
        );
    }
    let mut failures = Vec::new();
    for profile in oracle["profiles"].as_array().unwrap() {
        let style = if profile["style"] == "vega" {
            Style::Vega
        } else {
            Style::Nova
        };
        let mode = if profile["mode"] == "dark" {
            Mode::Dark
        } else {
            Mode::Light
        };
        let orientation = if profile["orientation"] == "vertical" {
            Orientation::Vertical
        } else {
            Orientation::Horizontal
        };
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let theme = Theme::new(mode, style);
            let mut scene = Scene::build(ctx).unwrap();
            let keys = scene.configure(ctx, &theme, orientation).unwrap();
            let handles = scene.handles();
            let mut originals = Vec::new();
            for phase in profile["states"].as_array().unwrap() {
                scene.direction.set(if phase["direction"] == "rtl" {
                    LayoutDirection::Rtl
                } else {
                    LayoutDirection::Ltr
                });
                let snapshot = frames::idle(scene.as_mut(), ctx, (480., 320.)).unwrap();
                let by_id = |id: &str| {
                    snapshot
                        .nodes
                        .iter()
                        .enumerate()
                        .find(|(_, node)| node.automation_id.as_deref() == Some(id))
                        .unwrap()
                };
                for (index, expected_group) in
                    phase["groups"].as_array().unwrap().iter().enumerate()
                {
                    let group = expected_group["name"].as_str().unwrap();
                    let origin = by_id(group).1.bounds;
                    let mut kept = Vec::new();
                    let mut previous = None;
                    for (member, expected) in expected_group["members"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .enumerate()
                    {
                        let name = expected["name"].as_str().unwrap();
                        let (tab, node) = by_id(&format!("{group}-{name}"));
                        assert!(previous.is_none_or(|index| index < tab));
                        previous = Some(tab);
                        let join = handles[index].item(keys[index][member]).unwrap().geometry();
                        kept.push((node.id, join));
                        let b = node.bounds;
                        let actual = [b.x - origin.x, b.y - origin.y, b.width, b.height];
                        let expected_bounds: [f32; 4] =
                            serde_json::from_value(expected["bounds"].clone()).unwrap();
                        if actual
                            .into_iter()
                            .zip(expected_bounds)
                            .any(|(a, b)| (a - b).abs() > 0.04)
                        {
                            failures.push(format!("{style:?}/{mode:?}/{orientation:?}/{} {group}/{name}: {actual:?} expected {expected_bounds:?}", phase["direction"]));
                        }
                        let radii = join.corners(join.end_radius, false);
                        let border = join.borders(1.);
                        let shape = [
                            radii.top_left,
                            radii.top_right,
                            radii.bottom_right,
                            radii.bottom_left,
                        ];
                        let edges = [border.top, border.right, border.bottom, border.left];
                        assert_eq!(
                            shape,
                            serde_json::from_value::<[f32; 4]>(expected["radii"].clone()).unwrap(),
                            "{group}/{name} radii"
                        );
                        assert_eq!(
                            edges,
                            serde_json::from_value::<[f32; 4]>(expected["borders"].clone())
                                .unwrap(),
                            "{group}/{name} borders"
                        );
                    }
                    if originals.len() <= index {
                        originals.push(kept.clone());
                    }
                    assert_eq!(kept, originals[index]);
                }
            }
        });
    }
    assert!(
        failures.is_empty(),
        "{} geometry differences\n{}",
        failures.len(),
        failures
            .iter()
            .take(20)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}
