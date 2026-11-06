//! A nested fixed surface must reset the whole ancestor presentation basis.
use gfx_ui_shadcn::{
    drawer::DrawerPortal,
    gfx_ui::{
        build::Widget,
        elements::Rect,
        layout::StyleExt,
        lib::peniko::kurbo::Affine,
        macros::component,
        prelude::*,
        testing::{settled_semantic_snapshot, with_build_context},
        var::StateCell,
    },
};

#[component(hierarchy:root {transformed {portal}})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    #[view_transform]
    transformed: Rect,
    #[child]
    portal: DrawerPortal<Rect>,
}

#[test]
fn viewport_portal_cancels_an_ancestor_affine_without_replacing_its_child() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        let viewport = StateCell::new((320.0, 240.0));
        scene.portal.root.configure_viewport(Some(&viewport));
        scene.portal.root.content.automation_id("window surface");
        let placement = StateCell::new(Affine::scale(0.8));
        scene
            .transformed
            .position(absolute())
            .inset_left(px(24.0))
            .inset_top(px(80.0))
            .width(px(200.0))
            .height(px(140.0))
            .translate(&placement);
        let child = scene.portal.root.content.id();
        for transform in [Affine::scale(0.8), Affine::rotate(0.25).then_scale(1.15)] {
            placement.set(transform);
            let snapshot =
                settled_semantic_snapshot(scene.as_mut(), ctx, viewport.get_val()).unwrap();
            let node = snapshot
                .unique_node_by_automation_id("window surface")
                .unwrap();
            assert!(node.bounds.x.abs() < 0.0001, "{node:?}");
            assert!(node.bounds.y.abs() < 0.0001, "{node:?}");
            assert!((node.bounds.width - 320.0).abs() < 0.0001, "{node:?}");
            assert!((node.bounds.height - 240.0).abs() < 0.0001, "{node:?}");
            assert_eq!(scene.portal.root.content.id(), child);
        }
    });
}
