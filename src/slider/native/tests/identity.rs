//! The live native property path must preserve effects that distinguish negative and positive zero.
use super::projection::{check_box, value};
use super::*;
#[test]
fn live_value_identity_matches_84_source_states_after_resize_and_signed_zero_publications() {
    let cases: Vec<Value> = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/slider-identity-cases.json"
    ))
    .unwrap();
    let oracle: Value = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/slider-identity-browser.json"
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
                .width(px(320.));
            for (i, phase) in report["phases"].as_array().unwrap().iter().enumerate() {
                if i > 0 {
                    let change = &spec["changes"][i - 1];
                    assert_eq!(phase["op"], change["label"]);
                    if change.get("value").is_some() {
                        state.set_value(value(&change["value"]));
                    }
                    if let Some(width) = change["width"].as_f64() {
                        scene.scope.root.width(px(width as f32));
                    }
                }
                let snapshot = idle(scene.as_mut(), ctx);
                let label = format!(
                    "{}/{}/{}/{}",
                    report["style"], report["mode"], report["name"], phase["op"]
                );
                let slider = &scene.scope.root;
                let expected = &phase["state"];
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
                let actual: Vec<_> = snapshot
                    .nodes
                    .iter()
                    .filter(|n| n.role == SemanticRole::Slider)
                    .collect();
                let thumbs = expected["thumbs"].as_array().unwrap();
                assert_eq!(actual.len(), thumbs.len(), "{label}");
                for (index, (node, thumb)) in actual.iter().zip(thumbs).enumerate() {
                    check_box(
                        &mut differences,
                        &format!("{label}/thumb{index}"),
                        (
                            node.bounds.x,
                            node.bounds.y,
                            node.bounds.width,
                            node.bounds.height,
                        ),
                        &thumb["box"],
                    );
                }
                checked += 1;
            }
        });
    }
    assert_eq!(checked, 84);
    assert!(
        differences.is_empty(),
        "{} live identity differences:\n{}",
        differences.len(),
        differences
            .iter()
            .take(40)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}
