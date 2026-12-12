use gfx_ui_shadcn::{
    checkable::{CheckableEvents, CheckableState},
    gfx_ui::{
        build::Widget,
        elements::Rect,
        hit_test::result::BoxHitTestResult,
        layout::StyleExt,
        macros::component,
        motion::MotionPolicy,
        prelude::*,
        testing::{settled_semantic_snapshot, with_build_context},
    },
    switch::{Switch, SwitchProps, SwitchSize},
    theme::Theme,
};
use std::time::Duration;

#[test]
fn field_child_width_does_not_override_switch_size_or_authored_width() {
    use gfx_ui_shadcn::field::{Field, FieldProps, FieldState, Orientation};

    #[component(hierarchy:field {control})]
    struct FieldScene {
        #[child]
        field: Field,
        #[child]
        control: Switch,
    }

    with_build_context(|ctx| {
        let mut scene = FieldScene::build(ctx).unwrap();
        let theme = Theme::default();
        let state = CheckableState::default();
        let id = scene.control.id();
        for (size, width) in [(SwitchSize::Default, 32.), (SwitchSize::Sm, 24.)] {
            scene
                .control
                .configure(
                    ctx,
                    &theme,
                    &state,
                    SwitchProps {
                        size,
                        accessible_name: "Updates",
                    },
                    Default::default(),
                )
                .unwrap();
            for orientation in [
                Orientation::Vertical,
                Orientation::Horizontal,
                Orientation::Responsive,
            ] {
                scene.field.configure(
                    &theme,
                    &FieldState::default(),
                    FieldProps {
                        orientation,
                        ..Default::default()
                    },
                );
                settled_semantic_snapshot(scene.as_mut(), ctx, (244., 64.)).unwrap();
                assert_eq!(ctx.tree.layout(id).unwrap().size.width, width);
            }
        }
        scene.control.width(px(48.));
        settled_semantic_snapshot(scene.as_mut(), ctx, (244., 64.)).unwrap();
        assert_eq!(ctx.tree.layout(id).unwrap().size.width, 48.);
    });
}

#[component(hierarchy:root {switch})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    switch: Switch,
}

#[test]
fn switch_pseudo_element_extends_pointer_hits_but_not_semantic_bounds() {
    for (size, width, height) in [(SwitchSize::Default, 32., 18.4), (SwitchSize::Sm, 24., 14.)] {
        with_build_context(|ctx| {
            let mut scene = Scene::build(ctx).unwrap();
            scene.root.width(px(160.)).height(px(80.));
            scene
                .switch
                .configure(
                    ctx,
                    &Theme::default(),
                    &CheckableState::default(),
                    SwitchProps {
                        accessible_name: "Alerts",
                        size,
                    },
                    CheckableEvents::default(),
                )
                .unwrap();
            scene
                .switch
                .automation_id("switch")
                .position(absolute())
                .inset_left(px(48.))
                .inset_top(px(30.));

            let snapshot = settled_semantic_snapshot(scene.as_mut(), ctx, (160., 80.)).unwrap();
            let node = snapshot.unique_node_by_automation_id("switch").unwrap();
            assert_eq!((node.bounds.x, node.bounds.y), (48., 30.));
            assert!((node.bounds.width - width).abs() < 0.001);
            assert!((node.bounds.height - height).abs() < 0.001);

            for point in [
                (37., 37.),
                (48. + width + 10., 37.),
                (52., 23.),
                (52., 30. + height + 6.),
            ] {
                assert!(
                    hit_switch(&scene, point),
                    "expanded hit missed {size:?} at {point:?}"
                );
            }
            for point in [
                (36., 37.),
                (48. + width + 11., 37.),
                (52., 22.),
                (52., 30. + height + 7.),
            ] {
                assert!(
                    !hit_switch(&scene, point),
                    "expanded hit leaked {size:?} at {point:?}"
                );
            }
        });
    }
}

fn hit_switch(scene: &Scene, point: (f32, f32)) -> bool {
    let mut hits = BoxHitTestResult::default();
    scene.hit_test(&mut hits, point, None).unwrap();
    hits.entries()
        .iter()
        .any(|entry| entry.target == scene.switch.id())
}

#[test]
fn the_extended_hit_obeys_ancestor_clips_and_pointer_events() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        scene
            .root
            .width(px(46.))
            .height(px(80.))
            .clip_children(true);
        scene
            .switch
            .configure(
                ctx,
                &Theme::default(),
                &CheckableState::default(),
                SwitchProps::default(),
                CheckableEvents::default(),
            )
            .unwrap();
        scene
            .switch
            .position(absolute())
            .inset_left(px(48.))
            .inset_top(px(30.));
        settled_semantic_snapshot(scene.as_mut(), ctx, (160., 80.)).unwrap();
        assert!(hit_switch(&scene, (44., 35.)));
        assert!(!hit_switch(&scene, (47., 35.)));
        scene
            .switch
            .set_pointer_events(gfx_ui_shadcn::gfx_ui::interaction::PointerEvents::None);
        assert!(!hit_switch(&scene, (44., 35.)));
    });
}

#[test]
fn both_thumb_sizes_use_the_authored_motion_and_allow_immediate_updates() {
    for (size, travel) in [(SwitchSize::Default, 14.), (SwitchSize::Sm, 10.)] {
        with_build_context(|ctx| {
            let mut switch = Switch::build(ctx).unwrap();
            let theme = Theme::default();
            let state = CheckableState::new(false);
            switch
                .configure(
                    ctx,
                    &theme,
                    &state,
                    SwitchProps {
                        accessible_name: "Alerts",
                        size,
                    },
                    CheckableEvents::default(),
                )
                .unwrap();
            switch.thumb.automation_id("thumb");
            let thumb_x =
                |switch: &mut Switch, ctx: &mut gfx_ui_shadcn::gfx_ui::build::BuildContext| {
                    settled_semantic_snapshot(switch, ctx, (100., 60.))
                        .unwrap()
                        .unique_node_by_automation_id("thumb")
                        .unwrap()
                        .bounds
                        .x
                };
            let start = thumb_x(switch.as_mut(), ctx);
            state.checked.set(true);
            assert_eq!(thumb_x(switch.as_mut(), ctx), start);
            ctx.motion_manager.update_animations().unwrap();
            let ids = ctx
                .motion_manager
                .get_component_animations(&switch.id())
                .to_vec();
            assert!(ctx.motion_manager.has_running_animations());
            for id in ids {
                ctx.motion_manager.pause_animation(id);
                ctx.motion_manager
                    .get_mut(id)
                    .unwrap()
                    .seek(Duration::from_millis(75));
            }
            ctx.motion_manager.update_animations().unwrap();
            let mid = thumb_x(switch.as_mut(), ctx);
            assert!(
                (mid - start - travel * 0.7755613).abs() < 0.002,
                "{size:?}: {mid}"
            );
            theme.motion.set(MotionPolicy::Instant);
            state.checked.set(false);
            assert_eq!(thumb_x(switch.as_mut(), ctx), start);
            state.checked.set(true);
            assert_eq!(thumb_x(switch.as_mut(), ctx), start + travel);
        });
    }
}
