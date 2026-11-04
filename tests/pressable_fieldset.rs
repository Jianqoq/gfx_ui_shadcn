//! Official native button availability cannot be supplied by a whole-subtree FieldSet hit gate.
#[path = "../examples/support/pressable_fieldset_fixture.rs"]
mod fixture;
#[path = "support/context.rs"]
mod font_context;
use gfx_ui_shadcn::{
    gfx_ui::{build::Widget, testing::settled_semantic_snapshot},
    style::Style,
    theme::{Mode, Theme},
};
use serde_json::Value;
fn settle(scene: &mut fixture::Case, ctx: &mut gfx_ui_shadcn::gfx_ui::build::BuildContext) {
    for _ in 0..64 {
        let generation = ctx.tree.structure_generation();
        let redraw = scene.get_base().get_redraw_signal();
        redraw.set(false);
        settled_semantic_snapshot(scene, ctx, (600., 700.)).unwrap();
        if generation == ctx.tree.structure_generation() && !redraw.get() {
            return;
        }
    }
    panic!("Pressable/FieldSet scene did not settle");
}
#[test]
fn source_matrix_preserves_authored_aria_disabled_focus_and_native_fieldset_boundaries() {
    let source: Value =
        serde_json::from_str(include_str!("fixtures/pressable-fieldset-browser.json")).unwrap();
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
            let mut differences = Vec::new();
            for phase in report["phases"].as_array().unwrap() {
                scene.fixture.apply(phase["op"].as_str().unwrap()).unwrap();
                settle(scene.as_mut(), ctx);
                let native = scene.fixture.read();
                assert_eq!(native["state"], phase["state"]["state"]);
                assert_eq!(
                    native["controls"].as_array().unwrap().len(),
                    phase["state"]["controls"].as_array().unwrap().len()
                );
                let snapshot =
                    settled_semantic_snapshot(scene.as_mut(), ctx, (600., 700.)).unwrap();
                for (actual, expected) in native["controls"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .zip(phase["state"]["controls"].as_array().unwrap())
                {
                    assert_eq!(actual["name"], expected["name"]);
                    let node = snapshot
                        .unique_node_by_automation_id(actual["name"].as_str().unwrap())
                        .unwrap();
                    assert_eq!(
                        node.disabled,
                        expected["effectiveDisabled"].as_bool().unwrap()
                            || expected["ariaDisabled"].as_bool().unwrap(),
                        "{} semantic disability",
                        actual["name"]
                    );
                    assert_eq!(
                        node.focusable,
                        expected["focusable"].as_bool().unwrap(),
                        "{} focusability",
                        actual["name"]
                    );
                    if actual["effectiveDisabled"] != expected["effectiveDisabled"] {
                        differences.push(format!(
                            "{}/{}/{}/{} raw native disabled={} expected={}",
                            report["style"],
                            report["name"],
                            phase["op"],
                            actual["name"],
                            actual["effectiveDisabled"],
                            expected["effectiveDisabled"]
                        ));
                    }
                }
            }
            assert!(differences.is_empty(), "{}", differences.join("\n"));
        });
    }
}
#[test]
fn pressable_source_fixture_is_complete_and_hash_verified() {
    use sha2::{Digest, Sha256};
    let source: Value =
        serde_json::from_str(include_str!("fixtures/pressable-fieldset-browser.json")).unwrap();
    assert_eq!(source["reports"].as_array().unwrap().len(), 8);
    assert_eq!(
        source["reports"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["phases"].as_array().unwrap().len())
            .sum::<usize>(),
        72
    );
    for report in source["reports"].as_array().unwrap() {
        assert_eq!(report["callbacks"].as_array().unwrap().len(), 5);
        for callback in report["callbacks"].as_array().unwrap() {
            assert_eq!(
                (
                    callback["pressed"].as_bool().unwrap(),
                    callback["disabled"].as_bool().unwrap()
                ),
                (true, true),
                "{callback}"
            );
        }
    }
    for (path, expected) in source["sources"].as_object().unwrap() {
        let bytes =
            std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap();
        assert_eq!(
            format!("{:x}", Sha256::digest(bytes)),
            expected.as_str().unwrap(),
            "{path}"
        );
    }
}
