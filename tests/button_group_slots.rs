#[path = "../examples/support/button_group_slots_fixture.rs"]
mod fixture;
#[path = "support/context.rs"]
mod font_context;
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    button_group::Orientation,
    gfx_ui::{build::Widget, lib::taffy::LengthPercentage},
    style::Style,
    theme::{Mode, Theme},
};
use serde_json::Value;

#[test]
fn authored_slots_rejoin_existing_surfaces_and_recompute_the_css_gap() {
    let source: Value =
        serde_json::from_str(include_str!("fixtures/button-group-slots-browser.json")).unwrap();
    for profile in source["profiles"].as_array().unwrap() {
        font_context::with_fonts(|ctx| {
            let style = if profile["style"] == "vega" {
                Style::Vega
            } else {
                Style::Nova
            };
            let mode = if profile["mode"] == "dark" {
                Mode::Dark
            } else {
                Mode::Light
            };
            let orientation = if profile["orientation"] == "vertical" {
                Orientation::Vertical
            } else {
                Orientation::Horizontal
            };
            let state = fixture::SlotState::default();
            let mut scene = fixture::Scene::build(ctx).unwrap();
            scene
                .configure(ctx, &Theme::new(mode, style), orientation, &state)
                .unwrap();
            let handle = scene.group.handle();
            let mut original = None;
            for phase in profile["phases"].as_array().unwrap() {
                let index = phase["index"].as_u64().unwrap() as u8;
                state.select(index);
                let snapshot = frames::idle(scene.as_mut(), ctx, (420., 260.)).unwrap();
                let origin = snapshot
                    .unique_node_by_automation_id(fixture::GROUP)
                    .unwrap()
                    .bounds;
                let [content]: [_; 1] = ctx
                    .tree
                    .children(scene.group.id())
                    .unwrap()
                    .try_into()
                    .unwrap();
                let nodes = ctx.tree.children(content).unwrap();
                let keys = handle.child_ids();
                assert_eq!(nodes.len(), 3);
                let mut ids = Vec::new();
                for ((node_id, key), part) in nodes
                    .into_iter()
                    .zip(keys)
                    .zip(phase["parts"].as_array().unwrap())
                {
                    let id = part["id"].as_str().unwrap();
                    let node = snapshot.unique_node_by_automation_id(id).unwrap();
                    ids.push(node.id);
                    let bounds = node.bounds;
                    let actual = [
                        bounds.x - origin.x,
                        bounds.y - origin.y,
                        bounds.width,
                        bounds.height,
                    ];
                    let expected: [f32; 4] =
                        serde_json::from_value(part["bounds"].clone()).unwrap();
                    assert_eq!(
                        actual, expected,
                        "{style:?}/{mode:?}/{orientation:?} phase {index} {id}"
                    );
                    let geometry = handle.item(key).unwrap().geometry();
                    assert_eq!(geometry.joined, part["slot"].is_string());
                    if id != "middle" {
                        let radius = geometry.corners(geometry.end_radius, false);
                        let actual = [
                            radius.top_left,
                            radius.top_right,
                            radius.bottom_right,
                            radius.bottom_left,
                        ];
                        let expected: [f32; 4] =
                            serde_json::from_value(part["radii"].clone()).unwrap();
                        assert_eq!(
                            actual, expected,
                            "{style:?}/{mode:?}/{orientation:?} phase {index} {id} radius"
                        );
                        let surface = ctx.tree.children(node_id).unwrap()[0];
                        let border = ctx.tree.taffy_style(surface).unwrap().border;
                        let expected: [f32; 4] =
                            serde_json::from_value(part["borders"].clone()).unwrap();
                        assert_eq!(
                            [border.top, border.right, border.bottom, border.left],
                            expected.map(LengthPercentage::length)
                        );
                    }
                }
                let gap = LengthPercentage::length(phase["gap"].as_f64().unwrap() as f32);
                let actual = ctx.tree.taffy_style(content).unwrap().gap;
                assert_eq!((actual.width, actual.height), (gap, gap));
                if let Some(base) = &original {
                    assert_eq!(base, &(ids, ctx.tree.structure_generation()));
                } else {
                    original = Some((ids, ctx.tree.structure_generation()));
                }
            }
        });
    }
}
