#[path = "support/context.rs"]
mod context;
#[path = "support/input_group_direction.rs"]
mod support;

use gfx_ui_shadcn::{
    gfx_ui::{build::Widget, testing::settled_semantic_snapshot, var::StateCell},
    layout_direction::LayoutDirection,
};
use support::{GroupScene, PARTS, check_layout, reference};

#[test]
fn group_follows_live_direction_without_rebuilding_any_parts() {
    for profile in reference()["profiles"].as_array().unwrap() {
        context::with_fonts(|ctx| {
            let mut scene = GroupScene::build(ctx).unwrap();
            let direction = StateCell::new(LayoutDirection::Ltr);
            scene.configure_view(ctx, profile, &direction).unwrap();
            let mut ids = None;
            for expected in profile["states"].as_array().unwrap() {
                direction.set(if expected["phase"] == "mirrored" {
                    LayoutDirection::Rtl
                } else {
                    LayoutDirection::Ltr
                });
                let view = settled_semantic_snapshot(scene.as_mut(), ctx, (900.0, 180.0)).unwrap();
                let current = PARTS.map(|name| view.unique_node_by_automation_id(name).unwrap().id);
                assert_eq!(*ids.get_or_insert(current), current);
                check_layout(&view, expected).unwrap();
            }
        });
    }
}
