//! The native Marker composition and source evidence are independent acceptance gates.
#[path = "../examples/support/marker_fixture.rs"]
mod fixture;
#[path = "support/context.rs"]
mod font_context;
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    gfx_ui::build::Widget,
    marker::MarkerVariant,
    style::Style,
    theme::{Mode, Theme},
};
use serde_json::Value;
use sha2::{Digest, Sha256};
#[test]
fn marker_reference_keeps_all_styles_variants_edge_compositions_and_hash_verified_inputs() {
    let source: Value = serde_json::from_str(include_str!("fixtures/marker-browser.json")).unwrap();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for (file, hash) in source["sources"].as_object().unwrap() {
        assert_eq!(
            format!(
                "{:x}",
                Sha256::digest(std::fs::read(root.join(file)).unwrap())
            ),
            hash.as_str().unwrap(),
            "{file}"
        );
    }
    let reports = source["reports"].as_array().unwrap();
    assert_eq!(reports.len(), 4);
    let mut identities = std::collections::HashSet::new();
    for report in reports {
        assert!(identities.insert((
            report["style"].as_str().unwrap(),
            report["mode"].as_str().unwrap()
        )));
        assert_eq!(
            report["phases"]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| (
                    p["variant"].as_str().unwrap(),
                    p["direction"].as_str().unwrap()
                ))
                .collect::<Vec<_>>(),
            [
                ("separator", "ltr"),
                ("border", "rtl"),
                ("default", "rtl"),
                ("separator", "rtl"),
                ("separator", "ltr"),
            ]
        );
        for phase in report["phases"].as_array().unwrap() {
            assert_eq!(phase["snapshot"]["boxes"].as_array().unwrap().len(), 78);
        }
        assert_eq!(report["exposedImages"], 0);
        assert_eq!(report["activation"]["presses"], 2);
        assert_eq!(report["activation"]["linkPresses"], 1);
        assert_eq!(report["activation"]["inlinePresses"], 1);
        let anchors = report["anchors"].as_object().unwrap();
        assert_eq!(anchors.len(), 3);
        for id in ["anchor-root", "anchor-placeholder"] {
            assert_eq!(anchors[id]["hovered"]["underline"], "underline");
            assert_eq!(anchors[id]["hovered"]["offset"], "3px");
            assert_ne!(
                anchors[id]["resting"]["color"],
                anchors[id]["hovered"]["color"]
            );
        }
        assert_eq!(anchors["semantic-link"]["hovered"]["underline"], "none");
        assert_eq!(
            anchors["semantic-link"]["resting"]["color"],
            anchors["semantic-link"]["hovered"]["color"]
        );
        assert_eq!(
            report["tabLinks"],
            serde_json::json!(["Open summary", "Info", "release notes"])
        );
        assert_eq!(report["underlined"], serde_json::json!([true, false]));
        assert_eq!(report["nestedOverride"]["separator"]["width"], 300);
        assert_eq!(report["nestedOverride"]["overridden"]["width"], 120);
        assert_eq!(report["nestedOverride"]["overridden"]["shrink"], "1");
        assert_eq!(report["nestedOverride"]["portaled"]["width"], 120);
        assert_eq!(report["nestedOverride"]["portaled"]["shrink"], "1");
    }
}
#[test]
fn all_marker_parts_keep_native_geometry_identity_and_caller_host_metrics_across_live_variants() {
    for style in [Style::Nova, Style::Vega] {
        font_context::with_fonts(|ctx| {
            let mut scene = fixture::Case::build(ctx).unwrap();
            scene
                .configure(ctx, &Theme::new(Mode::Light, style))
                .unwrap();
            let identity = scene.id();
            for variant in [
                MarkerVariant::Separator,
                MarkerVariant::Border,
                MarkerVariant::Default,
                MarkerVariant::Separator,
            ] {
                scene.fixture.apply(variant);
                let snapshot = frames::idle(scene.as_mut(), ctx, (900., 1140.)).unwrap();
                assert_eq!(scene.id(), identity);
                let standalone = snapshot.unique_node_by_automation_id("standalone").unwrap();
                // Standalone MarkerContent has no text-sm recipe: it inherits the host's 14/20
                // declaration. The scene must not silently compare native 16/24 against CSS 14/20.
                assert_eq!(standalone.bounds.width, 112.);
                assert_eq!(standalone.bounds.height, 80.);
                let state = scene.fixture.read(ctx).unwrap();
                assert_eq!(state["boxes"].as_array().unwrap().len(), 78);
                assert_eq!(state["state"]["variant"], variant.as_str());
                let button = snapshot.unique_node_by_automation_id("button").unwrap();
                assert!(button.focusable && button.invokable);
                assert!(
                    snapshot
                        .nodes
                        .iter()
                        .all(|node| node.name.as_deref() != Some("Decorative marker icon"))
                );
            }
        });
    }
}
