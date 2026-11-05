#[path = "../examples/support/field_label_fixture.rs"]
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
        settled_semantic_snapshot(scene, ctx, (600., 600.)).unwrap();
        if generation == ctx.tree.structure_generation() && !redraw.get() {
            return;
        }
    }
    panic!("FieldLabel did not settle");
}
#[test]
fn field_label_metadata_preserves_native_control_focus_and_disability() {
    let source: Value =
        serde_json::from_str(include_str!("fixtures/field-label-browser.json")).unwrap();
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
            scene
                .configure(ctx, &theme, report["name"].as_str().unwrap())
                .unwrap();
            let mut ids = None;
            for phase in report["phases"].as_array().unwrap() {
                scene.fixture.apply(phase["op"].as_str().unwrap()).unwrap();
                settle(scene.as_mut(), ctx);
                let snapshot =
                    settled_semantic_snapshot(scene.as_mut(), ctx, (600., 600.)).unwrap();
                let raw = scene.fixture.read();
                assert_eq!(raw["state"], phase["state"]["state"]);
                let mut current = Vec::new();
                for expected in phase["state"]["controls"].as_array().unwrap() {
                    let name = expected["name"].as_str().unwrap();
                    let node = snapshot.unique_node_by_automation_id(name).unwrap();
                    current.push(node.id);
                    assert_eq!(
                        node.disabled, expected["disabled"],
                        "{} / {} disabled {name}",
                        report["name"], phase["op"]
                    );
                    assert_eq!(
                        node.focusable, expected["focusable"],
                        "{} / {} focus {name}",
                        report["name"], phase["op"]
                    );
                    let control = raw["controls"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|c| c["name"] == name)
                        .unwrap();
                    assert_eq!(control["disabled"], expected["disabled"]);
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
fn official_field_label_coverage_and_source_hashes_are_complete() {
    use sha2::{Digest, Sha256};
    use std::collections::BTreeSet;
    let source: Value =
        serde_json::from_str(include_str!("fixtures/field-label-browser.json")).unwrap();
    let reports = source["reports"].as_array().unwrap();
    assert_eq!(reports.len(), 12);
    let mut seen = BTreeSet::new();
    for report in reports {
        assert!(seen.insert((
            report["style"].as_str().unwrap(),
            report["mode"].as_str().unwrap(),
            report["name"].as_str().unwrap()
        )));
        assert_eq!(
            report["phases"]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| p["op"].as_str().unwrap())
                .collect::<Vec<_>>(),
            fixture::OPERATIONS
        );
        assert_eq!(report["keyboard"]["state"]["focused"], "embedded");
    }
    for style in ["nova", "vega"] {
        for mode in ["light", "dark"] {
            for name in ["direct", "content", "wrapped"] {
                assert!(seen.contains(&(style, mode, name)));
            }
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

#[test]
fn field_label_reconfiguration_preserves_root_availability_and_retires_metadata() {
    use gfx_ui_shadcn::field::{FieldContext, FieldLabel, FieldLabelProps};
    font_context::with_fonts(|ctx| {
        let theme = Theme::default();
        let mut label = FieldLabel::build(ctx).unwrap();
        let old = FieldContext::default();
        label.root.set_enabled(false);
        label
            .configure(
                ctx,
                &theme,
                &old,
                FieldLabelProps {
                    text: "Old",
                    ..Default::default()
                },
            )
            .unwrap();
        assert!(
            !label.root.interaction_handle().is_enabled(),
            "Label metadata overwrote explicit caller availability"
        );
        let current = FieldContext::default();
        label
            .configure(
                ctx,
                &theme,
                &current,
                FieldLabelProps {
                    text: "Current",
                    ..Default::default()
                },
            )
            .unwrap();
        label.root.set_enabled(true);
        old.disabled.set(true);
        current.disabled.set(true);
        assert!(
            label.root.interaction_handle().is_enabled(),
            "Field metadata is not label disability"
        );
        current.disabled.set(false);
        old.disabled.set(false);
        assert!(label.root.interaction_handle().is_enabled());
    });
}
