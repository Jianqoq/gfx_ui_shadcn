//! Compare the native composite root with independently captured official Field scenes.
use super::*;

#[test]
fn root_preserves_the_official_group_role_for_all_field_scenarios() {
    let source: Value = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/slider-field-browser.json"
    ))
    .unwrap();
    let cases: Vec<Value> = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/slider-field-cases.json"
    ))
    .unwrap();
    let reports = source["reports"].as_array().unwrap();
    assert!(!cases.is_empty());
    assert_eq!(reports.len(), cases.len() * 4);
    let mut seen = std::collections::BTreeSet::new();
    for report in reports {
        assert!(
            seen.insert((
                report["style"].as_str().unwrap(),
                report["mode"].as_str().unwrap(),
                report["name"].as_str().unwrap(),
            )),
            "duplicate official Field scene"
        );
        with_build_context(|ctx| {
            let spec = cases
                .iter()
                .find(|case| case["name"] == report["name"])
                .unwrap();
            let (state, events, _, _) = fixture(spec);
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
            scene.root.width(px(600.)).height(px(400.));
            scene
                .scope
                .root
                .configure(ctx, &theme, &state, SliderProps::default(), events)
                .unwrap();
            scene
                .scope
                .root
                .width(px(320.))
                .automation_id("slider-root");
            let snapshot = idle(scene.as_mut(), ctx);
            let actual = snapshot
                .nodes
                .iter()
                .find(|node| node.automation_id.as_deref() == Some("slider-root"))
                .expect("The official Slider Root must remain in the semantic tree");
            assert_eq!(report["phases"][0]["state"]["root"]["role"], "group");
            assert_eq!(actual.role, SemanticRole::Group, "{}", report["name"]);
            assert!(
                !actual.focusable,
                "Only the nested range inputs are default focus targets"
            );
        });
    }
}
