use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        elements::Rect,
        hit_test::result::BoxHitTestResult,
        layout::StyleExt,
        macros::component,
        prelude::*,
        testing::{settled_semantic_snapshot, with_build_context},
    },
    toast::ToastClose,
};

#[component(hierarchy:viewport {clip {close}})]
struct Scene {
    #[child]
    viewport: Rect,
    #[child]
    clip: Rect,
    #[child]
    close: ToastClose,
}

#[test]
fn toast_close_pointer_extension_respects_positioning_clips() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        scene.viewport.width(px(96.0)).height(px(64.0));
        scene.clip.width(px(32.0)).height(px(28.0));
        scene
            .close
            .position(absolute())
            .inset_left(px(20.0))
            .inset_top(px(8.0))
            .width(px(10.0))
            .height(px(10.0));
        let close_id = scene.close.id();

        for clipped in [false, true, false] {
            scene.clip.clip_positioned_overflow(clipped);
            settled_semantic_snapshot(scene.as_mut(), ctx, (96.0, 64.0)).unwrap();
            let hits_close = |point| {
                let mut out = BoxHitTestResult::new();
                scene.hit_test(&mut out, point, None).unwrap();
                out.entries()
                    .first()
                    .is_some_and(|entry| entry.target == close_id)
            };
            // Both points rely on the extra 8 pixels. The left point stays within the clip.
            assert!(hits_close((16.0, 12.0)));
            assert_eq!(hits_close((35.0, 12.0)), !clipped);
        }
    });
}
