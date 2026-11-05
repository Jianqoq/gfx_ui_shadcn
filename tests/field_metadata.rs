#[path = "../examples/support/field_metadata_fixture.rs"]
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
    panic!("Field metadata did not settle");
}
#[test]
fn field_metadata_does_not_disable_independent_or_nested_controls() {
    let source: Value =
        serde_json::from_str(include_str!("fixtures/field-metadata-browser.json")).unwrap();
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
                    settled_semantic_snapshot(scene.as_mut(), ctx, (600., 600.)).unwrap();
                let actual = scene.fixture.read();
                assert_eq!(actual["state"], phase["state"]["state"]);
                let mut current = Vec::new();
                for expected in phase["state"]["controls"].as_array().unwrap() {
                    let name = expected["name"].as_str().unwrap();
                    let node = snapshot.unique_node_by_automation_id(name).unwrap();
                    current.push(node.id);
                    assert_eq!(
                        node.disabled, expected["disabled"],
                        "{} / {} disabled {name}",
                        report["style"], phase["op"]
                    );
                    assert_eq!(
                        node.focusable, expected["focusable"],
                        "{} / {} focus {name}",
                        report["style"], phase["op"]
                    );
                    let raw = actual["controls"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|c| c["name"] == name)
                        .unwrap();
                    assert_eq!(
                        raw["disabled"], expected["disabled"],
                        "{} raw {name}",
                        phase["op"]
                    );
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
fn field_metadata_oracle_is_complete_and_uses_unchanged_official_sources() {
    use sha2::{Digest, Sha256};
    let source: Value =
        serde_json::from_str(include_str!("fixtures/field-metadata-browser.json")).unwrap();
    assert_eq!(source["reports"].as_array().unwrap().len(), 4);
    for report in source["reports"].as_array().unwrap() {
        assert_eq!(
            report["phases"].as_array().unwrap().len(),
            fixture::OPERATIONS.len()
        );
        assert_eq!(report["keyboard"]["focus"], "button");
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
fn reconfiguring_field_metadata_preserves_explicit_root_availability() {
    use gfx_ui_shadcn::field::{Field, FieldProps, FieldState};
    font_context::with_fonts(|ctx| {
        let theme = Theme::default();
        let mut field = Field::build(ctx).unwrap();
        let old = FieldState::default();
        field.root.set_enabled(false);
        field.configure(&theme, &old, FieldProps::default());
        assert!(
            !field.root.interaction_handle().is_enabled(),
            "Styling metadata overwrote the caller's explicit root availability"
        );
        let context = field.context().clone();
        let current = FieldState::default();
        field.configure(&theme, &current, FieldProps::default());
        old.disabled.set(true);
        assert!(
            !context.disabled.get_val(),
            "A retired metadata binding still published to the current context"
        );
        field.root.set_enabled(true);
        current.disabled.set(true);
        assert!(context.disabled.get_val());
        assert!(
            field.root.interaction_handle().is_enabled(),
            "Field metadata is not an input disability gate"
        );
        assert!(
            context.text_state("").disabled.get_val(),
            "Explicitly authored context-bound controls must retain their disability"
        );
    });
}
