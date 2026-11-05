#[path = "../examples/support/label_pointer_fixture.rs"]
mod fixture;
#[path = "support/context.rs"]
mod font_context;
use gfx_ui_shadcn::{
    gfx_ui::{
        build::{BuildContext, Widget},
        testing::settled_semantic_snapshot,
    },
    style::Style,
    theme::{Mode, Theme},
};
use serde_json::Value;
fn settle(scene: &mut fixture::Case, ctx: &mut BuildContext) {
    for _ in 0..64 {
        let generation = ctx.tree.structure_generation();
        let redraw = scene.get_base().get_redraw_signal();
        redraw.set(false);
        settled_semantic_snapshot(scene, ctx, (700., 600.)).unwrap();
        if generation == ctx.tree.structure_generation() && !redraw.get() {
            return;
        }
    }
    panic!("Label pointer scene did not settle");
}
#[test]
fn label_pointer_only_groups_preserve_native_keyboard_and_portal_availability() {
    let source: Value =
        serde_json::from_str(include_str!("fixtures/label-pointer-browser.json")).unwrap();
    for report in source["reports"].as_array().unwrap() {
        font_context::with_fonts(|ctx| {
            let theme = Theme::new(
                if report["mode"] == "dark" {
                    Mode::Dark
                } else {
                    Mode::Light
                },
                if report["style"] == "vega" {
                    Style::Vega
                } else {
                    Style::Nova
                },
            );
            theme
                .motion
                .set(gfx_ui_shadcn::gfx_ui::animation::VisualTransition::Instant);
            let mut scene = fixture::Case::build(ctx).unwrap();
            scene.configure(ctx, &theme).unwrap();
            let mut ids = None;
            for phase in report["phases"].as_array().unwrap() {
                scene.fixture.apply(phase["op"].as_str().unwrap()).unwrap();
                settle(scene.as_mut(), ctx);
                let snapshot =
                    settled_semantic_snapshot(scene.as_mut(), ctx, (700., 600.)).unwrap();
                let raw = scene.fixture.read();
                assert_eq!(raw["state"], phase["state"]["state"]);
                let mut current = Vec::new();
                for expected in phase["state"]["controls"].as_array().unwrap() {
                    let name = expected["name"].as_str().unwrap();
                    let node = snapshot.unique_node_by_automation_id(name).unwrap();
                    current.push(node.id);
                    assert_eq!(
                        node.disabled, expected["disabled"],
                        "{} disabled {name}",
                        phase["op"]
                    );
                    assert_eq!(
                        node.focusable, expected["focusable"],
                        "{} focus {name}",
                        phase["op"]
                    );
                    let actual = raw["controls"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|c| c["name"] == name)
                        .unwrap();
                    assert_eq!(actual["disabled"], expected["disabled"]);
                }
                if let Some(ids) = &ids {
                    assert_eq!(&current, ids);
                } else {
                    ids = Some(current);
                }
            }
        });
    }
}
#[test]
fn label_pointer_oracle_has_all_themes_operations_and_unchanged_official_sources() {
    use sha2::{Digest, Sha256};
    use std::collections::BTreeSet;
    let source: Value =
        serde_json::from_str(include_str!("fixtures/label-pointer-browser.json")).unwrap();
    let reports = source["reports"].as_array().unwrap();
    assert_eq!(reports.len(), 4);
    let mut seen = BTreeSet::new();
    for r in reports {
        assert!(seen.insert((r["style"].as_str().unwrap(), r["mode"].as_str().unwrap())));
        assert_eq!(
            r["phases"]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| p["op"].as_str().unwrap())
                .collect::<Vec<_>>(),
            fixture::OPERATIONS
        );
        assert_eq!(r["keyboard"]["state"]["focused"], "plain");
        for phase in r["phases"].as_array().unwrap() {
            assert_eq!(
                phase["cursors"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|c| c["name"].as_str().unwrap())
                    .collect::<Vec<_>>(),
                ["caption", "plain", "override", "peer-caption", "peer"]
            );
        }
        assert_eq!(
            r["stationary"],
            serde_json::json!([
                {"peer":false,"cursor":"Default"},{"peer":true,"cursor":"NotAllowed"},{"peer":false,"cursor":"Default"}
            ])
        );
    }
    for style in ["nova", "vega"] {
        for mode in ["light", "dark"] {
            assert!(seen.contains(&(style, mode)));
        }
    }
    for (path, hash) in source["sources"].as_object().unwrap() {
        let bytes =
            std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap();
        assert_eq!(
            format!("{:x}", Sha256::digest(bytes)),
            hash.as_str().unwrap(),
            "{path}"
        );
    }
}
