#[path = "../examples/pagination_direction/fixture.rs"]
mod fixture;

use gfx_ui_shadcn::{
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::Rect,
        layout::StyleExt,
        lib::peniko::kurbo::Rect as Bounds,
        motion::MotionPolicy,
        semantics::SemanticRole,
        testing::{semantic_snapshot, with_build_context},
    },
    style::Style,
    theme::{FONT_INTER, Mode, Theme},
};
use serde_json::Value;

fn check_box(
    phase: &str,
    part: &str,
    metric: &str,
    node: &impl Widget,
    origin: Bounds,
    expected: &Value,
) {
    let bounds = node.get_base().world_bounds();
    let actual = [
        bounds.x0 - origin.x0,
        bounds.y0 - origin.y0,
        bounds.width(),
        bounds.height(),
    ];
    for (index, (coordinate, target)) in actual
        .into_iter()
        .zip(expected.as_array().unwrap())
        .enumerate()
    {
        let target = target.as_f64().unwrap();
        assert!(
            (coordinate - target).abs() < 0.07,
            "{phase}/{part}/{metric}[{index}]: native={coordinate}, source={target}"
        );
    }
}

fn check_padding(ctx: &BuildContext, surface: &Rect, expected: &Value) {
    let padding = ctx.tree.node(surface.id()).unwrap().layout().padding;
    assert_eq!(f64::from(padding.left), expected[0].as_f64().unwrap());
    assert_eq!(f64::from(padding.right), expected[1].as_f64().unwrap());
}

#[test]
fn native_pagination_matches_official_physical_and_logical_recipes_through_live_direction_changes()
{
    let reference: Value =
        serde_json::from_str(include_str!("fixtures/pagination-directions-browser.json")).unwrap();
    for profile in reference["profiles"].as_array().unwrap() {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let style = if profile["style"] == "vega" {
                Style::Vega
            } else {
                Style::Nova
            };
            let mode = if profile["palette"] == "dark" {
                Mode::Dark
            } else {
                Mode::Light
            };
            let theme = Theme::new(mode, style);
            theme.motion.set(MotionPolicy::Instant);
            let width = profile["width"].as_f64().unwrap() as f32;
            let logical = profile["recipe"] == "logical";
            let mut scene = fixture::Scene::build(ctx).unwrap();
            scene.configure(ctx, &theme, logical).unwrap();
            let identity = scene.panel().navigation.id();
            for state in profile["states"].as_array().unwrap() {
                let stage = state["phase"].as_str().unwrap();
                scene.set_phase(stage);
                let snapshot = semantic_snapshot(scene.as_mut(), ctx, (width, 140.0)).unwrap();
                let pane = scene.panel();
                let origin = pane.navigation.get_base().world_bounds();
                let phase = format!("{style:?}/{mode:?}/{logical}/{width}/{stage}");
                assert_eq!(pane.navigation.id(), identity);
                check_box(
                    &phase,
                    "list",
                    "box",
                    pane.list.as_ref(),
                    origin,
                    &state["list"],
                );
                let parts = &state["parts"];
                let previous = &pane.previous.root.root;
                let next = &pane.next.root.root;
                for (id, button, icon) in [
                    ("previous", previous.as_ref(), previous.leading.as_ref()),
                    ("next", next.as_ref(), next.trailing.as_ref()),
                ] {
                    let expected = &parts[id];
                    check_box(&phase, id, "box", button, origin, &expected["box"]);
                    check_box(&phase, id, "icon", icon, origin, &expected["icon"]);
                    check_padding(ctx, button.surface.as_ref(), &expected["padding"]);
                    if expected["label"].is_null() {
                        assert!(!button.label.is_visible());
                    } else {
                        check_box(
                            &phase,
                            id,
                            "label",
                            button.label.as_ref(),
                            origin,
                            &expected["label"],
                        );
                    }
                    assert_eq!(
                        snapshot.unique_node_by_automation_id(id).unwrap().role,
                        SemanticRole::Button
                    );
                }
                check_box(
                    &phase,
                    "current",
                    "box",
                    pane.current.as_ref(),
                    origin,
                    &parts["current"]["box"],
                );
                check_box(
                    &phase,
                    "ellipsis",
                    "icon",
                    pane.ellipsis.icon.as_ref(),
                    origin,
                    &parts["ellipsis"]["icon"],
                );
                assert_eq!(
                    snapshot
                        .unique_node_by_automation_id("current")
                        .unwrap()
                        .current_page,
                    Some(true)
                );
            }
        });
    }
}
