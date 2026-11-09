//! Initial non-measurable layout must not permanently hide a zero-valued slider.
use gfx_ui_shadcn::{
    gfx_ui::{
        self,
        build::{BuildContext, Widget},
        elements::Rect,
        layout::StyleExt,
        macros::component,
        prelude::*,
        semantics::{AutomationSnapshot, AutomationValue, SemanticRole},
        testing::{settled_semantic_snapshot, with_build_context},
        var::State,
    },
    slider::{Slider, SliderEvents, SliderProps, SliderState, SliderThumbAlignment, SliderValue},
    style::Style,
    theme::{Mode, Theme},
};
use std::{cell::Cell, rc::Rc};
#[component(hierarchy:root {parent {slider}})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    parent: Rect,
    #[child]
    slider: Slider,
}
fn frames(scene: &mut Scene, ctx: &mut BuildContext) -> AutomationSnapshot {
    let mut snapshot = AutomationSnapshot::default();
    for _ in 0..16 {
        snapshot = settled_semantic_snapshot(scene, ctx, (600., 400.)).unwrap();
    }
    snapshot
}
#[test]
fn zero_scalar_survives_initial_hidden_or_zero_width_then_visible_without_remount_or_value_change()
{
    for style in [Style::Nova, Style::Vega] {
        for mode in [Mode::Light, Mode::Dark] {
            for kind in ["root-hidden", "ancestor-hidden", "zero-width"] {
                for alignment in [
                    SliderThumbAlignment::Edge,
                    SliderThumbAlignment::EdgeClientOnly,
                ] {
                    with_build_context(|ctx| {
                        let mut scene = Scene::build(ctx).unwrap();
                        scene
                            .root
                            .display(gfx_ui::lib::taffy::Display::Block)
                            .width(px(600.))
                            .height(px(400.));
                        scene
                            .parent
                            .display(gfx_ui::lib::taffy::Display::Block)
                            .width(px(600.))
                            .height(px(400.));
                        let state = SliderState::controlled(State::new(SliderValue::Scalar(0.)));
                        state.thumb_alignment.set(alignment);
                        let changes = Rc::new(Cell::new(0));
                        let changed = changes.clone();
                        scene
                            .slider
                            .configure(
                                ctx,
                                &Theme::new(mode, style),
                                &state,
                                SliderProps::default(),
                                SliderEvents {
                                    on_value_change: Some(Rc::new(move |_| {
                                        changed.set(changed.get() + 1);
                                        Ok(gfx_ui_shadcn::checkable::ChangeDecision::Accept)
                                    })),
                                    ..Default::default()
                                },
                            )
                            .unwrap();
                        scene
                            .slider
                            .position(absolute())
                            .inset_left(px(32.))
                            .inset_top(px(64.))
                            .width(px(320.))
                            .automation_id("slider");
                        match kind {
                            "root-hidden" => {
                                scene.slider.display(gfx_ui::lib::taffy::Display::None);
                            }
                            "ancestor-hidden" => {
                                scene.parent.display(gfx_ui::lib::taffy::Display::None);
                            }
                            _ => {
                                scene.slider.width(px(0.));
                            }
                        }
                        frames(scene.as_mut(), ctx);
                        let owner = scene.slider.id();
                        scene
                            .slider
                            .display(gfx_ui::lib::taffy::Display::Block)
                            .width(px(320.));
                        scene.parent.display(gfx_ui::lib::taffy::Display::Block);
                        let snapshot = frames(scene.as_mut(), ctx);
                        assert_eq!(
                            scene.slider.id(),
                            owner,
                            "Visibility must not remount the Slider"
                        );
                        let thumbs: Vec<_> = snapshot
                            .nodes
                            .iter()
                            .filter(|n| {
                                n.role == SemanticRole::Slider && n.visible && n.bounds.width > 0.
                            })
                            .collect();
                        assert_eq!(
                            thumbs.len(),
                            2,
                            "{style:?}/{mode:?}/{kind}/{alignment:?}: invalid initial geometry stayed cached"
                        );
                        for thumb in thumbs {
                            assert_eq!(thumb.value, Some(AutomationValue::Number(0.)));
                            assert!((thumb.bounds.x - 32.).abs() < 0.001);
                        }
                        assert_eq!(state.value().unwrap(), SliderValue::Scalar(0.));
                        assert_eq!(
                            changes.get(),
                            0,
                            "Visibility must not simulate a value event"
                        );
                    });
                }
            }
        }
    }
}
#[test]
fn successful_first_measurement_keeps_its_original_resize_cache_semantics() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        scene
            .root
            .display(gfx_ui::lib::taffy::Display::Block)
            .width(px(600.))
            .height(px(400.));
        scene
            .parent
            .display(gfx_ui::lib::taffy::Display::Block)
            .width(px(600.))
            .height(px(400.));
        let state = SliderState::controlled(State::new(SliderValue::Scalar(20.)));
        scene
            .slider
            .configure(
                ctx,
                &Theme::default(),
                &state,
                SliderProps::default(),
                SliderEvents::default(),
            )
            .unwrap();
        scene
            .slider
            .position(absolute())
            .inset_left(px(32.))
            .inset_top(px(64.))
            .width(px(320.));
        let initial = frames(scene.as_mut(), ctx);
        let thumb = initial
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::Slider)
            .unwrap();
        let identity = thumb.id;
        let ratio = (thumb.bounds.x + thumb.bounds.width * 0.5 - 32.) / 320.;
        scene.slider.width(px(240.));
        let resized = frames(scene.as_mut(), ctx);
        let thumb = resized
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::Slider)
            .unwrap();
        assert_eq!(thumb.id, identity);
        assert!(
            ((thumb.bounds.x + thumb.bounds.width * 0.5 - 32.) / 240. - ratio).abs() < 0.000001
        );
    });
}

#[test]
fn upstream_visibility_defect_is_preserved_as_independent_source_evidence() {
    use serde_json::Value;
    use sha2::{Digest, Sha256};
    let source: Value =
        serde_json::from_str(include_str!("fixtures/slider-visibility-browser.json")).unwrap();
    let reports = source["reports"].as_array().unwrap();
    assert_eq!(reports.len(), 12);
    let mut seen = std::collections::BTreeSet::new();
    for report in reports {
        assert!(seen.insert((
            report["style"].as_str().unwrap(),
            report["mode"].as_str().unwrap(),
            report["name"].as_str().unwrap()
        )));
        let phases = report["phases"].as_array().unwrap();
        assert_eq!(
            phases
                .iter()
                .map(|p| p["op"].as_str().unwrap())
                .collect::<Vec<_>>(),
            ["initial", "shown", "changed", "hidden-again", "shown-again"]
        );
        let shown = &phases[1]["state"];
        assert_eq!(shown["control"]["width"], 320);
        assert!(
            shown["thumbs"]
                .as_array()
                .unwrap()
                .iter()
                .all(|t| t["visibility"] == "hidden" && t["now"] == "0")
        );
        assert!(
            phases[2]["state"]["thumbs"]
                .as_array()
                .unwrap()
                .iter()
                .all(|t| t["visibility"] == "visible" && t["now"] == "1")
        );
    }
    for (path, sha) in source["sources"].as_object().unwrap() {
        let bytes =
            std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap();
        assert_eq!(
            format!("{:x}", Sha256::digest(bytes)),
            sha.as_str().unwrap(),
            "{path}"
        );
    }
}

#[test]
fn corrected_geometry_references_keep_original_oracles_and_finite_cache_lifetimes() {
    use serde_json::Value;
    use sha2::{Digest, Sha256};
    let mut total_states = 0;
    let mut recoveries = 0;
    for (kind, states, repairs) in [("lifecycle", 176, 4), ("projection", 140, 8)] {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let source: Value = serde_json::from_str(
            &std::fs::read_to_string(root.join(format!(
                "tests/fixtures/slider-recovery-{kind}-browser.json"
            )))
            .unwrap(),
        )
        .unwrap();
        let original: Value = serde_json::from_str(
            &std::fs::read_to_string(
                root.join(format!("tests/fixtures/slider-{kind}-browser.json")),
            )
            .unwrap(),
        )
        .unwrap();
        let reports = source["reports"].as_array().unwrap();
        assert_eq!(reports.len(), original["reports"].as_array().unwrap().len());
        let mut actual_states = 0;
        let mut actual_repairs = 0;
        let mut seen = std::collections::BTreeSet::new();
        for report in reports {
            let key = (
                report["style"].as_str().unwrap(),
                report["mode"].as_str().unwrap(),
                report["name"].as_str().unwrap(),
            );
            assert!(seen.insert(key));
            let previous = original["reports"]
                .as_array()
                .unwrap()
                .iter()
                .find(|r| {
                    r["style"] == report["style"]
                        && r["mode"] == report["mode"]
                        && r["name"] == report["name"]
                })
                .unwrap();
            let phases = report["phases"].as_array().unwrap();
            assert_eq!(phases.len(), previous["phases"].as_array().unwrap().len());
            let mut nonmeasurable = false;
            for (phase, old) in phases.iter().zip(previous["phases"].as_array().unwrap()) {
                assert_eq!(phase["op"], old["op"]);
                actual_states += 1;
                let control = &phase["state"]["control"];
                if control["width"] == 0 || control["height"] == 0 {
                    nonmeasurable = true;
                }
                let repair = &phase["reference_recovery"];
                if repair.is_null() {
                    continue;
                }
                actual_repairs += 1;
                assert!(
                    nonmeasurable,
                    "A reference without a prior invalid extent was intervened"
                );
                assert_eq!(repair["kind"], "reference_only_controlled_value_cycle");
                let before = &repair["before"];
                let restored = &repair["restored"];
                assert_eq!(before["props"], restored["props"]);
                assert_eq!(before["props"]["value"], repair["restored_value"]);
                assert!(restored["events"].as_array().unwrap().is_empty());
                for key in ["root", "control", "track"] {
                    assert_eq!(before[key], restored[key]);
                }
                assert!(
                    before["thumbs"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|t| t["visibility"] == "hidden")
                );
                for snapshot in repair["temporary"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .chain(std::iter::once(restored))
                {
                    assert_eq!(snapshot["owner"], before["owner"]);
                    let ids = |s: &Value| {
                        s["thumbs"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(|t| t["identity"].clone())
                            .collect::<Vec<_>>()
                    };
                    assert_eq!(ids(snapshot), ids(before), "Reference remounted an input");
                }
                for (a, b) in before["thumbs"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .zip(restored["thumbs"].as_array().unwrap())
                {
                    assert_eq!(a["now"], b["now"]);
                    assert_eq!(b["visibility"], "visible");
                    if a["visibility"] != "hidden" {
                        assert_eq!(a["positionPercent"], b["positionPercent"]);
                        assert_eq!(
                            a["box"], b["box"],
                            "Reference changed an already finite cache"
                        );
                    }
                }
            }
        }
        assert_eq!(actual_states, states);
        assert_eq!(actual_repairs, repairs);
        assert_eq!(source["interventions"], repairs);
        for (path, sha) in source["sources"].as_object().unwrap() {
            assert_eq!(
                format!(
                    "{:x}",
                    Sha256::digest(std::fs::read(root.join(path)).unwrap())
                ),
                sha.as_str().unwrap(),
                "{path}"
            );
        }
        total_states += actual_states;
        recoveries += actual_repairs;
    }
    assert_eq!(total_states, 316);
    assert_eq!(recoveries, 12);
}
