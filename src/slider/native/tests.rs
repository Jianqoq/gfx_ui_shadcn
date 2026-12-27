use super::*;
use crate::{
    direction::DirectionProvider,
    slider::fixtures::{fixture, value},
    theme::Mode,
};
use gfx_ui::{
    semantics::{AutomationSnapshot, SemanticRole},
    testing::{settled_semantic_snapshot, with_build_context},
};
use serde_json::Value;
#[component(hierarchy:root {scope})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    scope: DirectionProvider<Slider>,
}
fn idle(scene: &mut Scene, ctx: &mut BuildContext) -> AutomationSnapshot {
    for _ in 0..64 {
        let generation = ctx.tree.structure_generation();
        let redraw = scene.get_base().get_redraw_signal();
        redraw.set(false);
        let snapshot = settled_semantic_snapshot(scene, ctx, (600., 400.)).unwrap();
        if generation == ctx.tree.structure_generation() && !redraw.get() {
            return snapshot;
        }
    }
    panic!("Slider failed to settle");
}
fn slider_base(root: &Rect) -> (f32, f32, f32, f32) {
    let p = root.get_base().get_global_pos();
    let s = root.get_base().get_size();
    (p.0, p.1, s.0, s.1)
}
#[test]
fn native_initial_parts_match_all_100_official_scene_boxes_without_clamping_array_values() {
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("../../../tests/fixtures/slider-cases.json")).unwrap();
    let oracle: Value =
        serde_json::from_str(include_str!("../../../tests/fixtures/slider-browser.json")).unwrap();
    let mut differences = Vec::new();
    for report in oracle["reports"].as_array().unwrap() {
        with_build_context(|ctx| {
            let case = cases.iter().find(|c| c["name"] == report["name"]).unwrap();
            let (state, events, _, dir) = fixture(case);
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
            let mut scene = Scene::build(ctx).unwrap();
            scene
                .root
                .display(gfx_ui::lib::taffy::Display::Block)
                .width(pct(100.))
                .height(pct(100.));
            scene
                .scope
                .configure(ctx, Some(&StateCell::new(dir)))
                .unwrap();
            let slider = &mut scene.scope.root;
            slider
                .configure(
                    ctx,
                    &theme,
                    &state,
                    SliderProps {
                        accessible_name: "Risk",
                        ..Default::default()
                    },
                    events,
                )
                .unwrap();
            let vertical = state.orientation.get_val() == SliderOrientation::Vertical;
            slider
                .position(absolute())
                .inset_left(px(32.))
                .inset_top(px(48.))
                .width(px(if vertical { 32. } else { 320. }));
            if vertical {
                slider.height(px(200.));
            }
            let snapshot = idle(scene.as_mut(), ctx);
            let actual: Vec<_> = snapshot
                .nodes
                .iter()
                .filter(|n| n.role == SemanticRole::Slider)
                .collect();
            let expected = &report["phases"][0]["state"];
            for (name, base) in [
                ("root", slider_base(scene.scope.root.inner.root.as_ref())),
                (
                    "control",
                    slider_base(scene.scope.root.inner.control.as_ref()),
                ),
                ("track", slider_base(scene.scope.root.inner.track.as_ref())),
                (
                    "range",
                    slider_base(scene.scope.root.inner.indicator.as_ref()),
                ),
            ] {
                let source = if name == "root" || name == "control" {
                    &expected[name]
                } else {
                    &expected[name]["box"]
                };
                for (key, value) in [
                    ("x", base.0),
                    ("y", base.1),
                    ("width", base.2),
                    ("height", base.3),
                ] {
                    if (f64::from(value) - source[key].as_f64().unwrap()).abs() > 0.025 {
                        differences.push(format!(
                            "{} {} {name} {key}: {value} vs {}",
                            report["style"], report["name"], source[key]
                        ));
                    }
                }
            }
            let thumbs = expected["thumbs"].as_array().unwrap();
            assert_eq!(actual.len(), thumbs.len());
            for (i, (node, expected)) in actual.iter().zip(thumbs).enumerate() {
                for (key, value) in [
                    ("x", node.bounds.x),
                    ("y", node.bounds.y),
                    ("width", node.bounds.width),
                    ("height", node.bounds.height),
                ] {
                    let source = expected["box"][key].as_f64().unwrap();
                    if (f64::from(value) - source).abs() > 0.025 {
                        differences.push(format!(
                            "{} {} thumb{i} {key}: {value} vs {source}",
                            report["style"], report["name"]
                        ));
                    }
                }
            }
        });
    }
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}
#[test]
fn controlled_shape_edits_retain_surviving_thumb_identity_and_idle_frames_do_not_rebuild() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        scene.root.width(pct(100.)).height(pct(100.));
        let state = SliderState::controlled(gfx_ui::var::State::new(
            super::super::SliderValue::Array(vec![20., 70.]),
        ));
        let slider = &mut scene.scope.root;
        slider
            .configure(
                ctx,
                &Theme::default(),
                &state,
                SliderProps::default(),
                SliderEvents::default(),
            )
            .unwrap();
        slider.width(px(320.));
        let first = idle(scene.as_mut(), ctx);
        let ids: Vec<_> = first
            .nodes
            .iter()
            .filter(|n| n.role == SemanticRole::Slider)
            .map(|n| n.id)
            .collect();
        state.set_value(super::super::SliderValue::Array(vec![10., 50., 90.]));
        let next = idle(scene.as_mut(), ctx);
        let next_ids: Vec<_> = next
            .nodes
            .iter()
            .filter(|n| n.role == SemanticRole::Slider)
            .map(|n| n.id)
            .collect();
        assert_eq!(&next_ids[..2], &ids);
        assert_eq!(next_ids.len(), 3);
        let generation = ctx.tree.structure_generation();
        idle(scene.as_mut(), ctx);
        assert_eq!(ctx.tree.structure_generation(), generation);
        state.set_value(super::super::SliderValue::Array(vec![]));
        assert!(
            !idle(scene.as_mut(), ctx)
                .nodes
                .iter()
                .any(|n| n.role == SemanticRole::Slider)
        );
    });
}

#[test]
fn reconfiguration_updates_existing_thumb_skin_without_replacing_its_identity() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        scene.root.width(pct(100.)).height(pct(100.));
        let state = SliderState::new(super::super::SliderValue::Array(vec![20., 70.]));
        scene
            .scope
            .root
            .configure(
                ctx,
                &Theme::new(Mode::Light, Style::Nova),
                &state,
                SliderProps::default(),
                SliderEvents::default(),
            )
            .unwrap();
        scene.scope.root.width(px(320.));
        let first = idle(scene.as_mut(), ctx);
        let first: Vec<_> = first
            .nodes
            .iter()
            .filter(|n| n.role == SemanticRole::Slider)
            .map(|n| (n.id, n.bounds.width))
            .collect();
        assert_eq!(first[0].1, 12.);
        scene
            .scope
            .root
            .configure(
                ctx,
                &Theme::new(Mode::Dark, Style::Vega),
                &state,
                SliderProps::default(),
                SliderEvents::default(),
            )
            .unwrap();
        let next = idle(scene.as_mut(), ctx);
        let next: Vec<_> = next
            .nodes
            .iter()
            .filter(|n| n.role == SemanticRole::Slider)
            .map(|n| (n.id, n.bounds.width))
            .collect();
        assert_eq!(
            next[0].0, first[0].0,
            "reconfiguration must preserve retained identity"
        );
        assert_eq!(
            next[0].1, 16.,
            "existing thumbs must use the new theme's skin"
        );
    });
}

#[test]
fn value_publications_preserve_custom_track_geometry() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        scene.root.width(pct(100.)).height(pct(100.));
        let state = SliderState::new(super::super::SliderValue::Array(vec![20., 70.]));
        scene
            .scope
            .root
            .configure(
                ctx,
                &Theme::default(),
                &state,
                SliderProps::default(),
                SliderEvents::default(),
            )
            .unwrap();
        scene.scope.root.width(px(320.));
        idle(scene.as_mut(), ctx);
        scene.scope.root.track_mut().height(px(8.));
        idle(scene.as_mut(), ctx);
        assert_eq!(scene.scope.root.inner.track.get_base().get_size().1, 8.);
        state.set_value(super::super::SliderValue::Array(vec![30., 80.]));
        idle(scene.as_mut(), ctx);
        assert_eq!(
            scene.scope.root.inner.track.get_base().get_size().1,
            8.,
            "numeric publications must not restore recipe geometry over custom styling"
        );
    });
}

mod projection;

mod identity;

mod lifecycle;

mod paint;

mod field;
