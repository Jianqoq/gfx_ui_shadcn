//! Public Root naming must not be rewritten as per-thumb aria-label.
use gfx_ui_shadcn::{
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::Rect,
        layout::StyleExt,
        macros::component,
        prelude::*,
        semantics::SemanticRole,
        testing::{settled_semantic_snapshot, with_build_context},
    },
    slider::{Slider, SliderEvents, SliderProps, SliderState},
    theme::Theme,
};
#[component(hierarchy:root {slider})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    slider: Slider,
}
fn settle(
    scene: &mut Scene,
    ctx: &mut BuildContext,
) -> gfx_ui_shadcn::gfx_ui::semantics::AutomationSnapshot {
    for _ in 0..64 {
        let generation = ctx.tree.structure_generation();
        let redraw = scene.get_base().get_redraw_signal();
        redraw.set(false);
        let snapshot = settled_semantic_snapshot(scene, ctx, (600., 400.)).unwrap();
        if generation == ctx.tree.structure_generation() && !redraw.get() {
            return snapshot;
        }
    }
    panic!("Slider did not settle");
}
#[test]
fn accessible_name_names_the_group_without_labelling_each_nested_range() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        scene.root.width(px(600.)).height(px(400.));
        scene
            .slider
            .configure(
                ctx,
                &Theme::default(),
                &SliderState::default(),
                SliderProps {
                    accessible_name: "Trade risk",
                    ..Default::default()
                },
                SliderEvents::default(),
            )
            .unwrap();
        scene.slider.automation_id("slider-root").width(px(320.));
        let snapshot = settle(scene.as_mut(), ctx);
        let root = snapshot
            .unique_node_by_automation_id("slider-root")
            .unwrap();
        assert_eq!(root.role, SemanticRole::Group);
        assert_eq!(
            root.name.as_deref(),
            Some("Trade risk"),
            "Root aria-label belongs to the group"
        );
        let thumbs: Vec<_> = snapshot
            .nodes
            .iter()
            .filter(|n| n.role == SemanticRole::Slider)
            .collect();
        assert_eq!(thumbs.len(), 2);
        assert!(
            thumbs.iter().all(|n| n.name.is_none()),
            "Root aria-label must not become Thumb aria-label"
        );
    });
}

#[path = "support/slider_accessibility.rs"]
mod fixture;
#[path = "support/context.rs"]
mod font_context;
use serde_json::Value;
#[test]
fn public_root_metadata_matches_every_official_phase_without_value_events_or_remounts() {
    let source: Value =
        serde_json::from_str(include_str!("fixtures/slider-accessibility-browser.json")).unwrap();
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("fixtures/slider-accessibility-cases.json")).unwrap();
    let mut count = 0;
    for report in source["reports"].as_array().unwrap() {
        font_context::with_fonts(|ctx| {
            let theme = Theme::new(
                if report["mode"] == "dark" {
                    gfx_ui_shadcn::theme::Mode::Dark
                } else {
                    gfx_ui_shadcn::theme::Mode::Light
                },
                if report["style"] == "vega" {
                    gfx_ui_shadcn::style::Style::Vega
                } else {
                    gfx_ui_shadcn::style::Style::Nova
                },
            );
            let spec = cases.iter().find(|s| s["name"] == report["name"]).unwrap();
            let mut scene = fixture::Case::build(ctx).unwrap();
            scene.configure(ctx, &theme, &spec["initial"]).unwrap();
            let mut previous = Vec::new();
            for (index, phase) in report["phases"].as_array().unwrap().iter().enumerate() {
                if index > 0 {
                    scene
                        .authored
                        .as_ref()
                        .unwrap()
                        .apply(&spec["changes"][index - 1]["patch"]);
                }
                let snapshot = idle_fixture(scene.as_mut(), ctx);
                let mut actual = fixture::project(
                    &snapshot,
                    scene
                        .authored
                        .as_ref()
                        .unwrap()
                        .state_json(&scene.slider)
                        .unwrap(),
                )
                .unwrap();
                let mut expected = phase["state"].clone();
                // Focus is seeded by real windows, not by this layout-only semantic projection.
                for thumb in actual["thumbs"].as_array_mut().unwrap() {
                    thumb.as_object_mut().unwrap().remove("focused");
                }
                for thumb in expected["thumbs"].as_array_mut().unwrap() {
                    thumb.as_object_mut().unwrap().remove("focused");
                }
                let current: Vec<_> = actual["thumbs"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|n| n["id"].clone())
                    .collect();
                for (a, b) in current.iter().zip(&previous) {
                    assert_eq!(a, b, "metadata remounted a retained input");
                }
                previous = current;
                for thumb in actual["thumbs"].as_array_mut().unwrap() {
                    thumb.as_object_mut().unwrap().remove("id");
                }
                compare(&actual, &expected, "state");
                count += 1;
            }
        });
    }
    assert_eq!(count, 256);
}
fn idle_fixture(
    scene: &mut fixture::Case,
    ctx: &mut BuildContext,
) -> gfx_ui_shadcn::gfx_ui::semantics::AutomationSnapshot {
    for _ in 0..64 {
        let generation = ctx.tree.structure_generation();
        let redraw = scene.get_base().get_redraw_signal();
        redraw.set(false);
        let snapshot = settled_semantic_snapshot(scene, ctx, (600., 400.)).unwrap();
        if generation == ctx.tree.structure_generation() && !redraw.get() {
            return snapshot;
        }
    }
    panic!("accessibility fixture did not settle");
}
fn compare(actual: &Value, expected: &Value, path: &str) {
    match (actual, expected) {
        (Value::Number(a), Value::Number(b)) => assert!(
            (a.as_f64().unwrap() - b.as_f64().unwrap()).abs()
                <= if path.contains(".box.") { 0.025 } else { 0. },
            "{path}: {a} != {b}"
        ),
        (Value::Array(a), Value::Array(b)) => {
            assert_eq!(a.len(), b.len(), "{path}");
            for (i, (a, b)) in a.iter().zip(b).enumerate() {
                compare(a, b, &format!("{path}[{i}]"));
            }
        }
        (Value::Object(a), Value::Object(b)) => {
            assert_eq!(
                a.keys().collect::<Vec<_>>(),
                b.keys().collect::<Vec<_>>(),
                "{path}"
            );
            for (k, a) in a {
                compare(a, &b[k], &format!("{path}.{k}"));
            }
        }
        _ => assert_eq!(actual, expected, "{path}"),
    }
}
#[test]
fn root_accessibility_source_is_complete_and_hashes_are_unchanged() {
    use sha2::{Digest, Sha256};
    let source: Value =
        serde_json::from_str(include_str!("fixtures/slider-accessibility-browser.json")).unwrap();
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("fixtures/slider-accessibility-cases.json")).unwrap();
    let reports = source["reports"].as_array().unwrap();
    assert_eq!(reports.len(), cases.len() * 4);
    let mut seen = std::collections::BTreeSet::new();
    for report in reports {
        assert!(seen.insert((
            report["style"].as_str().unwrap(),
            report["mode"].as_str().unwrap(),
            report["name"].as_str().unwrap()
        )));
        let spec = cases.iter().find(|s| s["name"] == report["name"]).unwrap();
        let phases = report["phases"].as_array().unwrap();
        assert_eq!(phases.len(), spec["changes"].as_array().unwrap().len() + 1);
        assert_eq!(phases[0]["op"], "initial");
        for (phase, op) in phases
            .iter()
            .skip(1)
            .zip(spec["changes"].as_array().unwrap())
        {
            assert_eq!(phase["op"], op["label"]);
        }
        for phase in phases {
            assert!(phase["state"]["events"].as_array().unwrap().is_empty());
            assert!(
                phase["browser_ax"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|n| n["role"] == "group")
            );
        }
    }
    for (path, sha) in source["sources"].as_object().unwrap() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
        assert_eq!(
            format!("{:x}", Sha256::digest(std::fs::read(path).unwrap())),
            sha.as_str().unwrap()
        );
    }
}

#[test]
fn reconfiguration_retires_old_relations_and_failed_configuration_is_atomic() {
    use gfx_ui_shadcn::gfx_ui::var::State;
    font_context::with_fonts(|ctx| {
        let theme = Theme::default();
        let mut scene = fixture::Case::build(ctx).unwrap();
        scene
            .configure(ctx, &theme, &serde_json::json!({"value":[20,70]}))
            .unwrap();
        let state = scene.authored.as_ref().unwrap().state.clone();
        let old = State::new(vec![scene.label_a.id()]);
        let current = State::new(vec![scene.label_b.id()]);
        scene
            .slider
            .configure(
                ctx,
                &theme,
                &state,
                SliderProps {
                    accessible_name: "First group",
                    labelled_by: Some((&old).into()),
                    described_by: Some([scene.desc_a.id()].into()),
                },
                SliderEvents::default(),
            )
            .unwrap();
        let first = idle_fixture(scene.as_mut(), ctx);
        let identities: Vec<_> = first
            .nodes
            .iter()
            .filter(|n| n.role == SemanticRole::Slider)
            .map(|n| n.id)
            .collect();
        scene
            .slider
            .configure(
                ctx,
                &theme,
                &state,
                SliderProps {
                    accessible_name: "Second group",
                    labelled_by: Some((&current).into()),
                    ..Default::default()
                },
                SliderEvents::default(),
            )
            .unwrap();
        old.set(vec![scene.desc_b.id()]);
        let snapshot = idle_fixture(scene.as_mut(), ctx);
        let root = snapshot.unique_node_by_automation_id("slider").unwrap();
        let label = snapshot.unique_node_by_automation_id("label-b").unwrap().id;
        assert_eq!(root.name.as_deref(), Some("Second group"));
        assert_eq!(root.labelled_by, vec![label]);
        assert!(root.described_by.is_empty());
        let thumbs: Vec<_> = snapshot
            .nodes
            .iter()
            .filter(|n| n.role == SemanticRole::Slider)
            .collect();
        assert_eq!(thumbs.iter().map(|n| n.id).collect::<Vec<_>>(), identities);
        assert!(thumbs.iter().all(|n| n.labelled_by == vec![label]
            && n.name.is_none()
            && n.described_by.is_empty()));
        let invalid = SliderState::default();
        invalid.scale.set(gfx_ui_shadcn::slider::SliderScale {
            min: 100.,
            max: 0.,
            ..Default::default()
        });
        assert!(
            scene
                .slider
                .configure(
                    ctx,
                    &theme,
                    &invalid,
                    SliderProps {
                        accessible_name: "Rejected",
                        labelled_by: Some([scene.desc_b.id()].into()),
                        ..Default::default()
                    },
                    SliderEvents::default()
                )
                .is_err()
        );
        let snapshot = idle_fixture(scene.as_mut(), ctx);
        let root = snapshot.unique_node_by_automation_id("slider").unwrap();
        assert_eq!(root.name.as_deref(), Some("Second group"));
        assert_eq!(root.labelled_by, vec![label]);
        scene
            .slider
            .configure(
                ctx,
                &theme,
                &state,
                SliderProps::default(),
                SliderEvents::default(),
            )
            .unwrap();
        current.set(vec![scene.desc_a.id()]);
        let snapshot = idle_fixture(scene.as_mut(), ctx);
        for node in snapshot.nodes.iter().filter(|n| {
            n.role == SemanticRole::Slider || n.automation_id.as_deref() == Some("slider")
        }) {
            assert!(node.name.as_deref().is_none_or(str::is_empty));
            assert!(node.labelled_by.is_empty());
            assert!(node.described_by.is_empty());
        }
    });
}
