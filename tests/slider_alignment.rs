//! Verify native alignment against the unchanged official component, not duplicate layout formulas.
#[path = "support/slider_alignment.rs"]
mod authored;
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    direction::DirectionProvider,
    gfx_ui::{
        self,
        build::Widget,
        elements::Rect,
        layout::StyleExt,
        macros::component,
        prelude::*,
        semantics::{AutomationValue, SemanticRole},
        testing::with_build_context,
    },
    slider::Slider,
    style::Style,
    theme::{Mode, Theme},
};
use serde_json::Value;
use std::{cell::RefCell, rc::Rc};
#[component(hierarchy:root {scope})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    scope: DirectionProvider<Slider>,
}
fn check_box(
    errors: &mut Vec<String>,
    label: &str,
    actual: gfx_ui::semantics::AutomationBounds,
    wanted: &Value,
) {
    for (key, n) in [
        ("x", actual.x),
        ("y", actual.y),
        ("width", actual.width),
        ("height", actual.height),
    ] {
        let expected = wanted[key].as_f64().unwrap();
        if (f64::from(n) - expected).abs() > 0.025 {
            errors.push(format!("{label}.{key}: native {n}, official {expected}"));
        }
    }
}
#[test]
fn every_property_only_scene_matches_official_center_edge_and_client_edge_geometry() {
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("fixtures/slider-alignment-cases.json")).unwrap();
    let source: Value =
        serde_json::from_str(include_str!("fixtures/slider-alignment-browser.json")).unwrap();
    let mut errors = Vec::new();
    let mut states = 0;
    let mut scenes = 0;
    for report in source["reports"].as_array().unwrap() {
        let spec = cases.iter().find(|s| s["name"] == report["name"]).unwrap();
        if spec["changes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c.get("action").is_some())
        {
            continue;
        }
        with_build_context(|ctx| {
            let state = authored::Authored::new(&spec["initial"]);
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
            let events = Rc::new(RefCell::new(Vec::new()));
            let mut scene = Scene::build(ctx).unwrap();
            scene
                .root
                .display(gfx_ui::lib::taffy::Display::Block)
                .width(pct(100.))
                .height(pct(100.));
            state
                .configure(ctx, scene.scope.as_mut(), &theme, events.clone())
                .unwrap();
            let mut ids: Option<(Vec<_>, Value)> = None;
            for (index, phase) in report["phases"].as_array().unwrap().iter().enumerate() {
                if index > 0 {
                    state.apply(&spec["changes"][index - 1]["patch"]);
                }
                let snapshot = frames::idle(scene.as_mut(), ctx, (600., 400.)).unwrap();
                let label = format!(
                    "{}/{}/{}/{}",
                    report["style"], report["mode"], report["name"], phase["op"]
                );
                let wanted = &phase["state"];
                for (id, key) in [
                    ("slider", "root"),
                    ("control", "control"),
                    ("track", "track"),
                    ("range", "range"),
                ] {
                    check_box(
                        &mut errors,
                        &format!("{label}/{key}"),
                        snapshot.unique_node_by_automation_id(id).unwrap().bounds,
                        &wanted[key],
                    );
                }
                let nodes: Vec<_> = snapshot
                    .nodes
                    .iter()
                    .filter(|n| n.role == SemanticRole::Slider)
                    .collect();
                let expected: Vec<_> = wanted["thumbs"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|n| n["visibility"] != "hidden")
                    .collect();
                if nodes.len() != expected.len() {
                    errors.push(format!(
                        "{label}: {} visible thumbs vs {}",
                        nodes.len(),
                        expected.len()
                    ));
                }
                for (n, e) in nodes.iter().zip(expected) {
                    check_box(&mut errors, &format!("{label}/thumb"), n.bounds, &e["box"]);
                    assert_eq!(
                        n.value,
                        Some(AutomationValue::Number(e["now"].as_f64().unwrap())),
                        "{label}"
                    );
                    assert_eq!(n.value_text.as_deref(), e["text"].as_str(), "{label}");
                }
                let current_ids: Vec<_> = nodes.iter().map(|n| n.id).collect();
                if let Some((ref before, ref previous)) = ids
                    && current_ids.len() == before.len()
                    && !current_ids.is_empty()
                {
                    assert_eq!(
                        &current_ids, before,
                        "{label}: geometry remounted thumbs after {previous}"
                    );
                }
                ids = Some((current_ids, phase["op"].clone()));
                let own = state.read(&scene.scope.root.context(), &events).unwrap();
                assert_eq!(
                    state.state.value().unwrap(),
                    authored::value(&wanted["value"]),
                    "{label}"
                );
                assert_eq!(own["entries"], wanted["entries"], "{label}");
                assert!(
                    events.borrow().is_empty(),
                    "{label}: property change emitted input events"
                );
                states += 1;
            }
            scenes += 1;
        });
    }
    assert_eq!(scenes, 36);
    assert_eq!(states, 252);
    assert!(
        errors.is_empty(),
        "{} alignment differences:\n{}",
        errors.len(),
        errors
            .iter()
            .take(60)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn alignment_updates_preserve_numeric_state_input_identity_and_authored_track_sizes() {
    with_build_context(|ctx| {
        let authored = authored::Authored::new(&serde_json::json!({"value":[20,70],"width":320}));
        let events = Rc::new(RefCell::new(Vec::new()));
        let mut scene = Scene::build(ctx).unwrap();
        scene
            .root
            .display(gfx_ui::lib::taffy::Display::Block)
            .width(pct(100.))
            .height(pct(100.));
        authored
            .configure(ctx, scene.scope.as_mut(), &Theme::default(), events.clone())
            .unwrap();
        scene.scope.root.track_mut().width(px(275.)).height(px(9.));
        let first = frames::idle(scene.as_mut(), ctx, (600., 400.)).unwrap();
        let ids: Vec<_> = first
            .nodes
            .iter()
            .filter(|n| n.role == SemanticRole::Slider)
            .map(|n| n.id)
            .collect();
        let raw = authored.state.value();
        let context = scene.scope.root.context();
        let form = context.form_snapshot(Some("allocation")).unwrap();
        for alignment in [
            gfx_ui_shadcn::slider::SliderThumbAlignment::Center,
            gfx_ui_shadcn::slider::SliderThumbAlignment::Edge,
            gfx_ui_shadcn::slider::SliderThumbAlignment::EdgeClientOnly,
            gfx_ui_shadcn::slider::SliderThumbAlignment::Center,
        ] {
            authored.state.thumb_alignment.set(alignment);
            let snapshot = frames::idle(scene.as_mut(), ctx, (600., 400.)).unwrap();
            assert_eq!(
                snapshot
                    .nodes
                    .iter()
                    .filter(|n| n.role == SemanticRole::Slider)
                    .map(|n| n.id)
                    .collect::<Vec<_>>(),
                ids
            );
            assert_eq!(context.snapshot().unwrap().thumb_alignment, alignment);
            assert_eq!(
                ctx.tree.size(scene.scope.root.track_mut().id()).unwrap(),
                (275., 9.)
            );
            assert_eq!(authored.state.value(), raw);
            assert_eq!(context.form_snapshot(Some("allocation")).unwrap(), form);
            assert!(events.borrow().is_empty());
        }
    });
}
#[test]
fn alignment_reconfiguration_retires_old_sources_and_keeps_valid_replacements_atomic() {
    use gfx_ui_shadcn::slider::*;
    with_build_context(|ctx| {
        let original = SliderState::new(SliderValue::Array(vec![20., 70.]));
        let replacement = SliderState::new(SliderValue::Array(vec![40., 80.]));
        replacement
            .thumb_alignment
            .set(SliderThumbAlignment::Center);
        let mut slider = Slider::build(ctx).unwrap();
        slider
            .configure(
                ctx,
                &Theme::default(),
                &original,
                SliderProps::default(),
                SliderEvents::default(),
            )
            .unwrap();
        slider.width(px(320.));
        frames::idle(slider.as_mut(), ctx, (400., 100.)).unwrap();
        slider
            .configure(
                ctx,
                &Theme::default(),
                &replacement,
                SliderProps::default(),
                SliderEvents::default(),
            )
            .unwrap();
        frames::idle(slider.as_mut(), ctx, (400., 100.)).unwrap();
        let redraw = slider.get_base().get_redraw_signal();
        redraw.set(false);
        original
            .thumb_alignment
            .set(SliderThumbAlignment::EdgeClientOnly);
        assert!(
            !redraw.get(),
            "retired alignment watcher requested an extra frame"
        );
        let invalid = SliderState::default();
        invalid.scale.set(SliderScale {
            min: 100.,
            max: 100.,
            ..Default::default()
        });
        assert!(
            slider
                .configure(
                    ctx,
                    &Theme::default(),
                    &invalid,
                    SliderProps::default(),
                    SliderEvents::default()
                )
                .is_err()
        );
        replacement.thumb_alignment.set(SliderThumbAlignment::Edge);
        assert!(redraw.get());
        let snapshot = slider.context().snapshot().unwrap();
        assert_eq!(snapshot.thumb_alignment, SliderThumbAlignment::Edge);
        assert_eq!(snapshot.values, [40., 80.]);
    });
}
