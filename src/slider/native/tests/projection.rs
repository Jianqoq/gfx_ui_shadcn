//! Live geometry, retained part identity and measurement lifetime use an independent source oracle.
use super::*;
use crate::slider::{SliderScale, SliderValue};

pub(super) fn value(v: &Value) -> SliderValue {
    if let Some(values) = v.as_array() {
        SliderValue::Array(values.iter().map(|n| n.as_f64().unwrap()).collect())
    } else {
        SliderValue::Scalar(v.as_f64().unwrap())
    }
}
pub(super) fn check_box(
    differences: &mut Vec<String>,
    label: &str,
    actual: (f32, f32, f32, f32),
    source: &Value,
) {
    for (key, actual) in [
        ("x", actual.0),
        ("y", actual.1),
        ("width", actual.2),
        ("height", actual.3),
    ] {
        let expected = source[key].as_f64().unwrap();
        if (f64::from(actual) - expected).abs() > 0.025 {
            differences.push(format!(
                "{label}.{key}: native={actual}, official={expected}"
            ));
        }
    }
}
#[test]
fn source_oracles_keep_their_official_sources_and_inputs_hash_verified() {
    use sha2::{Digest, Sha256};
    for (scenes, states, text) in [
        (
            48,
            432,
            include_str!("../../../../tests/fixtures/slider-field-browser.json"),
        ),
        (
            20,
            400,
            include_str!("../../../../tests/fixtures/slider-paint-browser.json"),
        ),
        (
            20,
            140,
            include_str!("../../../../tests/fixtures/slider-projection-browser.json"),
        ),
        (
            12,
            84,
            include_str!("../../../../tests/fixtures/slider-identity-browser.json"),
        ),
        (
            24,
            176,
            include_str!("../../../../tests/fixtures/slider-lifecycle-browser.json"),
        ),
        (
            34,
            374,
            include_str!("../../../../tests/fixtures/slider-form-browser.json"),
        ),
        (
            100,
            1400,
            include_str!("../../../../tests/fixtures/slider-window-browser.json"),
        ),
        (
            20,
            140,
            include_str!("../../../../tests/fixtures/slider-recovery-projection-browser.json"),
        ),
        (
            24,
            176,
            include_str!("../../../../tests/fixtures/slider-recovery-lifecycle-browser.json"),
        ),
    ] {
        let oracle: Value = serde_json::from_str(text).unwrap();
        let reports = oracle["reports"].as_array().unwrap();
        assert_eq!(reports.len(), scenes);
        assert_eq!(
            reports
                .iter()
                .map(|r| r["phases"].as_array().unwrap().len())
                .sum::<usize>(),
            states
        );
        for (path, expected) in oracle["sources"].as_object().unwrap() {
            let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
            assert_eq!(
                format!("{:x}", Sha256::digest(std::fs::read(file).unwrap())),
                expected.as_str().unwrap(),
                "{path}"
            );
        }
    }
}
#[test]
fn retained_projection_matches_140_measured_states_across_resize_shape_orientation_and_zero_sizes()
{
    let cases: Vec<Value> = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/slider-projection-cases.json"
    ))
    .unwrap();
    // Keep the literal defect fixture above. This independent source measurement records
    // reference-only invalidation/restoration and preserves finite caches and physical IDs.
    let oracle: Value = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/slider-recovery-projection-browser.json"
    ))
    .unwrap();
    let mut differences = Vec::new();
    let mut states = 0;
    for report in oracle["reports"].as_array().unwrap() {
        with_build_context(|ctx| {
            let spec = cases.iter().find(|c| c["name"] == report["name"]).unwrap();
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
            let mut props = serde_json::json!({"orientation":"horizontal","css":"ltr","context":"ltr","min":0,"max":100});
            props
                .as_object_mut()
                .unwrap()
                .extend(spec["initial"].as_object().unwrap().clone());
            let state = SliderState::controlled(gfx_ui::var::State::new(value(&props["value"])));
            let direction = StateCell::new(Direction::Ltr);
            scene.scope.configure(ctx, Some(&direction)).unwrap();
            scene
                .scope
                .root
                .configure(
                    ctx,
                    &theme,
                    &state,
                    SliderProps::default(),
                    SliderEvents::default(),
                )
                .unwrap();
            scene
                .scope
                .root
                .position(absolute())
                .inset_left(px(32.))
                .inset_top(px(48.));
            let phases = report["phases"].as_array().unwrap();
            assert_eq!(phases.len(), spec["changes"].as_array().unwrap().len() + 1);
            for (phase_index, phase) in phases.iter().enumerate() {
                if phase_index > 0 {
                    let change = &spec["changes"][phase_index - 1];
                    assert_eq!(phase["op"], change["label"]);
                    props
                        .as_object_mut()
                        .unwrap()
                        .extend(change.as_object().unwrap().clone());
                } else {
                    assert_eq!(phase["op"], "initial");
                }
                let vertical = props["orientation"] == "vertical";
                state.set_value(value(&props["value"]));
                state.scale.set_if_changed(SliderScale {
                    min: props["min"].as_f64().unwrap(),
                    max: props["max"].as_f64().unwrap(),
                    ..SliderScale::default()
                });
                state.orientation.set_if_changed(if vertical {
                    SliderOrientation::Vertical
                } else {
                    SliderOrientation::Horizontal
                });
                state
                    .css_direction
                    .set_if_changed(Some(if props["css"] == "rtl" {
                        Direction::Rtl
                    } else {
                        Direction::Ltr
                    }));
                direction.set_if_changed(if props["context"] == "rtl" {
                    Direction::Rtl
                } else {
                    Direction::Ltr
                });
                scene
                    .scope
                    .root
                    .width(px(props["width"].as_f64().unwrap() as f32))
                    .height(if vertical {
                        gfx_ui::lib::taffy::Dimension::length(
                            props["height"].as_f64().unwrap_or(200.) as f32,
                        )
                    } else {
                        gfx_ui::lib::taffy::Dimension::auto()
                    });
                let snapshot = idle(scene.as_mut(), ctx);
                let label = format!(
                    "{}/{}/{}/{}",
                    report["style"], report["mode"], report["name"], phase["op"]
                );
                let expected = &phase["state"];
                let slider = &scene.scope.root;
                for (part, rect) in [
                    ("root", slider.inner.root.as_ref()),
                    ("control", slider.inner.control.as_ref()),
                    ("track", slider.inner.track.as_ref()),
                    ("range", slider.inner.indicator.as_ref()),
                ] {
                    check_box(
                        &mut differences,
                        &format!("{label}/{part}"),
                        slider_base(rect),
                        &expected[part],
                    );
                }
                let thumbs = expected["thumbs"].as_array().unwrap();
                assert_eq!(
                    slider.parts.borrow().len(),
                    thumbs.len(),
                    "{label}: physical part count"
                );
                let expected_visible: Vec<_> = thumbs
                    .iter()
                    .filter(|t| t["visibility"] != "hidden")
                    .collect();
                let actual: Vec<_> = snapshot
                    .nodes
                    .iter()
                    .filter(|n| n.role == SemanticRole::Slider)
                    .collect();
                if actual.len() != expected_visible.len() {
                    differences.push(format!(
                        "{label}: visible thumbs native={} official={}",
                        actual.len(),
                        expected_visible.len()
                    ));
                } else {
                    for (i, (node, thumb)) in actual.iter().zip(expected_visible).enumerate() {
                        check_box(
                            &mut differences,
                            &format!("{label}/thumb{i}"),
                            (
                                node.bounds.x,
                                node.bounds.y,
                                node.bounds.width,
                                node.bounds.height,
                            ),
                            &thumb["box"],
                        );
                        assert_eq!(
                            node.value,
                            Some(gfx_ui::semantics::AutomationValue::Number(
                                thumb["now"].as_f64().unwrap()
                            )),
                            "{label}/thumb{i}: accessible value"
                        );
                    }
                }
                states += 1;
            }
        });
    }
    assert_eq!(states, 140, "all captured source phases must be exercised");
    assert!(
        differences.is_empty(),
        "{} projection differences:\n{}",
        differences.len(),
        differences
            .iter()
            .take(80)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}
