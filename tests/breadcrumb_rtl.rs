//! Cross-renderer directional layout, reactivity and semantic order for pinned Breadcrumb.
#[path = "../examples/support/breadcrumb_rtl_fixture.rs"]
mod scene;

use gfx_ui_shadcn::{
    direction::Direction,
    gfx_ui::{
        build::{BuildContext, Widget},
        ids::ElementId,
        testing::{settled_semantic_snapshot, with_build_context},
        text::{TextAlignDirection, TextStyleScope},
    },
    layout_direction::LayoutDirection,
    style::Style,
    theme::{Mode, Theme},
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::Path;

#[test]
fn breadcrumb_tracks_the_browser_layout_direction_after_mount_and_with_nested_ltr() {
    let expected: Value =
        serde_json::from_str(include_str!("fixtures/breadcrumb-rtl-browser.json")).unwrap();
    for (relative, digest) in expected["sources"].as_object().unwrap() {
        let source = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)).unwrap();
        assert_eq!(
            format!("{:x}", Sha256::digest(source)),
            digest.as_str().unwrap()
        );
    }
    let mut failures = Vec::new();
    for profile in expected["profiles"].as_array().unwrap() {
        with_build_context(|ctx| compare(ctx, profile, &mut failures));
    }
    assert!(
        failures.is_empty(),
        "{} mismatches\n{}",
        failures.len(),
        failures
            .iter()
            .take(25)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

fn compare(ctx: &mut BuildContext, profile: &Value, failures: &mut Vec<String>) {
    let mut scene = scene::Scene::build(ctx).unwrap();
    let name = format!(
        "{}/{}/{}",
        profile["style"], profile["mode"], profile["viewport"]
    );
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
    let viewport = profile["viewport"].as_f64().unwrap() as f32;
    let width = profile["trailWidth"].as_f64().unwrap() as f32;
    scene.configure(ctx, &theme, width).unwrap();
    let retained = [scene.inherited.probes(), scene.nested.root.probes()];
    let readers = [scene.inherited.list.id(), scene.nested.root.list.id()].map(|owner| {
        ctx.text_style_reader(owner, TextStyleScope::SelfAndAncestors)
            .unwrap()
    });
    for phase in profile["phases"].as_array().unwrap() {
        let state = phase["phase"].as_str().unwrap();
        scene.css.set(if matches!(state, "css-rtl" | "both-rtl") {
            LayoutDirection::Rtl
        } else {
            LayoutDirection::Ltr
        });
        scene
            .context
            .set(if matches!(state, "context-rtl" | "both-rtl") {
                Direction::Rtl
            } else {
                Direction::Ltr
            });
        let snapshot = settled_semantic_snapshot(scene.as_mut(), ctx, (viewport, 160.0)).unwrap();
        for ((origin, nodes), reference) in [
            (scene.inherited.id(), scene.inherited.probes()),
            (scene.nested.id(), scene.nested.root.probes()),
        ]
        .into_iter()
        .zip(phase["trails"].as_array().unwrap())
        {
            let trail_name = reference["name"].as_str().unwrap();
            for (probe, id) in nodes {
                let raw: [f32; 4] =
                    serde_json::from_value(reference["boxes"][probe].clone()).unwrap();
                let actual = relative_box(ctx, origin, id);
                if raw
                    .into_iter()
                    .zip(actual)
                    .any(|(left, right)| (left - right).abs() > 0.02)
                {
                    failures.push(format!(
                        "{name} {state} {trail_name}/{probe}: got {actual:?}, expected {raw:?}"
                    ));
                }
            }
            let child_index = |role| {
                let id = format!("{trail_name} {role}");
                snapshot
                    .nodes
                    .iter()
                    .position(|node| node.automation_id.as_deref() == Some(id.as_str()))
                    .unwrap()
            };
            assert!(child_index("first") < child_index("second"));
            assert!(child_index("second") < child_index("current"));
        }
        for (reading, trail) in readers.iter().zip(phase["trails"].as_array().unwrap()) {
            reading.prepare(ctx).unwrap();
            let expected = if trail["direction"] == "rtl" {
                TextAlignDirection::Rtl
            } else {
                TextAlignDirection::Ltr
            };
            assert_eq!(reading.source().get_ref().align_direction, Some(expected));
        }
        assert_eq!(
            retained,
            [scene.inherited.probes(), scene.nested.root.probes()]
        );
    }
}

fn relative_box(ctx: &BuildContext, origin: ElementId, id: ElementId) -> [f32; 4] {
    let mut x = 0.0;
    let mut y = 0.0;
    for node in ctx
        .tree
        .node(id)
        .unwrap()
        .ancestors()
        .take_while(|node| node.id() != origin)
    {
        x += node.layout().location.x;
        y += node.layout().location.y;
    }
    let size = ctx.tree.layout(id).unwrap().size;
    [x, y, size.width, size.height]
}
