//! Later-born thumbs must follow their actual source measurement/observer lifetime.
use super::projection::{check_box, value};
use super::*;
#[test]
fn dynamically_added_thumb_lifetimes_match_176_measured_reference_states() {
    let cases: Vec<Value> = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/slider-lifecycle-cases.json"
    ))
    .unwrap();
    // Keep the literal defect oracle unchanged. This measured source reference records
    // oracle-only controlled invalidation/restoration and proves finite caches/IDs unchanged.
    let oracle: Value = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/slider-recovery-lifecycle-browser.json"
    ))
    .unwrap();
    let mut differences = Vec::new();
    let mut checked = 0;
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
            let state =
                SliderState::controlled(gfx_ui::var::State::new(value(&spec["initial"]["value"])));
            let mut scene = Scene::build(ctx).unwrap();
            scene
                .root
                .display(gfx_ui::lib::taffy::Display::Block)
                .width(pct(100.))
                .height(pct(100.));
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
                .inset_top(px(48.))
                .width(px(spec["initial"]["width"].as_f64().unwrap() as f32));
            let mut height = 200.;
            for (i, phase) in report["phases"].as_array().unwrap().iter().enumerate() {
                if i != 0 {
                    let change = &spec["changes"][i - 1];
                    assert_eq!(change["label"], phase["op"]);
                    if change.get("value").is_some() {
                        state.set_value(value(&change["value"]));
                    }
                    if let Some(width) = change["width"].as_f64() {
                        scene.scope.root.width(px(width as f32));
                    }
                    if let Some(next) = change["height"].as_f64() {
                        height = next;
                    }
                    if let Some(orientation) = change["orientation"].as_str() {
                        state.orientation.set(if orientation == "vertical" {
                            SliderOrientation::Vertical
                        } else {
                            SliderOrientation::Horizontal
                        });
                    }
                    scene.scope.root.height(
                        if state.orientation.get_val() == SliderOrientation::Vertical {
                            gfx_ui::lib::taffy::Dimension::length(height as f32)
                        } else {
                            gfx_ui::lib::taffy::Dimension::auto()
                        },
                    );
                }
                let snapshot = idle(scene.as_mut(), ctx);
                let label = format!(
                    "{}/{}/{}/{}",
                    report["style"], report["mode"], report["name"], phase["op"]
                );
                let slider = &scene.scope.root;
                let source = &phase["state"];
                for (name, rect) in [
                    ("root", slider.inner.root.as_ref()),
                    ("control", slider.inner.control.as_ref()),
                    ("track", slider.inner.track.as_ref()),
                    ("range", slider.inner.indicator.as_ref()),
                ] {
                    check_box(
                        &mut differences,
                        &format!("{label}/{name}"),
                        slider_base(rect),
                        &source[name],
                    );
                }
                let actual: Vec<_> = snapshot
                    .nodes
                    .iter()
                    .filter(|n| n.role == SemanticRole::Slider)
                    .collect();
                let expected: Vec<_> = source["thumbs"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|t| t["visibility"] != "hidden")
                    .collect();
                if actual.len() != expected.len() {
                    differences.push(format!(
                        "{label}: {} native visible thumbs vs {} official",
                        actual.len(),
                        expected.len()
                    ));
                }
                for (ordinal, (actual, expected)) in actual.iter().zip(expected).enumerate() {
                    let b = actual.bounds;
                    check_box(
                        &mut differences,
                        &format!("{label}/thumb{ordinal}"),
                        (b.x, b.y, b.width, b.height),
                        &expected["box"],
                    );
                    assert_eq!(
                        actual.value,
                        Some(gfx_ui::semantics::AutomationValue::Number(
                            expected["now"].as_f64().unwrap()
                        ))
                    );
                }
                checked += 1;
            }
        });
    }
    assert_eq!(checked, 176);
    assert!(
        differences.is_empty(),
        "{} differences:\n{}",
        differences.len(),
        differences.join("\n")
    );
}
