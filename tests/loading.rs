use gfx_ui_shadcn::{
    gfx_ui::{
        self,
        build::Widget,
        elements::Rect,
        layout::StyleExt,
        macros::component,
        motion::{MotionPolicy, binding::property::Keyframe},
        prelude::*,
        semantics::SemanticRole,
        testing::{semantic_snapshot, with_build_context},
    },
    skeleton::Skeleton,
    spinner::{Spinner, SpinnerProps},
    theme::{Mode, Theme},
};
#[test]
fn loading_placeholders_are_decorative_and_reconfiguration_keeps_one_timeline() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut skeleton = Skeleton::build(ctx).unwrap();
        skeleton.root.width(px(160.0)).height(px(24.0));
        for mode in [Mode::Light, Mode::Dark] {
            theme.set_mode(mode);
            skeleton.configure(ctx, &theme).unwrap();
            let s = semantic_snapshot(&mut *skeleton, ctx, (300.0, 100.0)).unwrap();
            assert!(s.nodes.iter().all(|n| !n.focusable && !n.clickable));
            assert_eq!(skeleton.root.get_base().get_size(), (160.0, 24.0));
            assert_eq!(
                ctx.motion_manager
                    .get_component_animations(&skeleton.root.id())
                    .len(),
                1
            );
        }
        theme.motion.set(MotionPolicy::Instant);
        ctx.motion_manager.update_animations().unwrap();
    });
}
#[test]
fn spinner_has_a_named_noninteractive_status_and_retains_its_size_while_rotating() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut spinner = Spinner::build(ctx).unwrap();
        spinner
            .configure(ctx, &theme, SpinnerProps::default())
            .unwrap();
        let before = semantic_snapshot(&mut *spinner, ctx, (80.0, 80.0)).unwrap();
        let node = before
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::Status)
            .unwrap();
        assert_eq!(node.name.as_deref(), Some("Loading"));
        assert!(!node.focusable && !node.clickable);
        assert_eq!(spinner.root.get_base().get_size(), (16.0, 16.0));
        ctx.motion_manager.update_animations().unwrap();
        let animation = ctx
            .motion_manager
            .get_component_animations(&spinner.root.id())[0];
        {
            let mut track = ctx.motion_manager.get_mut(animation).unwrap();
            track.pause();
            track.seek(std::time::Duration::from_millis(125));
        }
        ctx.motion_manager.update_animations().unwrap();
        semantic_snapshot(&mut *spinner, ctx, (80.0, 80.0)).unwrap();
        assert_eq!(spinner.root.get_base().get_size(), (16.0, 16.0));
        assert!(spinner.root.get_base().world_bounds().width() > 20.0);
        for (label, size) in [("Refreshing", 24.0), ("", 0.0)] {
            spinner
                .configure(ctx, &theme, SpinnerProps { label, size })
                .unwrap();
            semantic_snapshot(&mut *spinner, ctx, (80.0, 80.0)).unwrap();
            assert_eq!(spinner.root.get_base().get_size(), (size, size));
            assert_eq!(
                ctx.motion_manager
                    .get_component_animations(&spinner.root.id())
                    .len(),
                1
            );
        }
    });
}
#[test]
fn invalid_spinner_sizes_leave_the_existing_status_and_animation_intact() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut spinner = Spinner::build(ctx).unwrap();
        spinner
            .configure(
                ctx,
                &theme,
                SpinnerProps {
                    label: "Keep",
                    size: 20.0,
                },
            )
            .unwrap();
        let ids = ctx
            .motion_manager
            .get_component_animations(&spinner.root.id());
        for size in [-1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(
                spinner
                    .configure(
                        ctx,
                        &theme,
                        SpinnerProps {
                            label: "Lost",
                            size
                        }
                    )
                    .is_err()
            );
            let s = semantic_snapshot(&mut *spinner, ctx, (80.0, 80.0)).unwrap();
            assert!(
                s.nodes
                    .iter()
                    .any(|n| n.role == SemanticRole::Status && n.name.as_deref() == Some("Keep"))
            );
            assert_eq!(spinner.root.get_base().get_size(), (20.0, 20.0));
            assert_eq!(
                ctx.motion_manager
                    .get_component_animations(&spinner.root.id()),
                ids
            );
        }
    });
}

#[test]
fn skeleton_preserves_arbitrary_children_across_theme_and_motion_reconfiguration() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut skeleton = Skeleton::build(ctx).unwrap();
        skeleton.root.width(px(160.0)).height(px(40.0));
        let (child, _) = skeleton
            .root
            .handle()
            .push_with::<gfx_ui_shadcn::gfx_ui::elements::Text, _>(|text, _| {
                text.text("Preview".to_owned())
                    .semantic_role(SemanticRole::Label)
                    .accessible_name("Preview");
                Ok(())
            })
            .unwrap();
        for mode in [Mode::Light, Mode::Dark] {
            theme.set_mode(mode);
            skeleton.configure(ctx, &theme).unwrap();
            let s = semantic_snapshot(&mut *skeleton, ctx, (200.0, 100.0)).unwrap();
            assert!(skeleton.root.contains(child));
            assert!(s.nodes.iter().any(|n| n.name.as_deref() == Some("Preview")));
        }
    });
}

#[test]
fn reconfiguring_skeleton_preserves_authored_animation_and_reuses_its_pulse() {
    use std::{cell::Cell, rc::Rc, time::Duration};

    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut skeleton = Skeleton::build(ctx).unwrap();
        skeleton.configure(ctx, &theme).unwrap();
        let authored = Rc::new(Cell::new(None));
        let output = authored.clone();
        skeleton
            .root
            .handle()
            .push_with::<Rect, _>(move |child, ctx| {
                child.width(px(20.0)).height(px(20.0));
                output.set(Some(child.id()));
                ctx.motion_manager
                    .binding(child.id(), Duration::from_secs(1))
                    .property(
                        [
                            Keyframe {
                                time: 0.0,
                                value: 0.0.into(),
                            },
                            Keyframe {
                                time: 1.0,
                                value: 1.0.into(),
                            },
                        ],
                        |_| {},
                    )
                    .build_with_trigger();
                Ok(())
            })
            .unwrap();
        semantic_snapshot(skeleton.as_mut(), ctx, (200.0, 100.0)).unwrap();
        let child = authored.get().unwrap();
        let authored_ids = ctx.motion_manager.get_component_animations(&child);
        assert_eq!(authored_ids.len(), 1);
        let pulse = ctx.motion_manager.get_component_animations(&skeleton.id());
        assert_eq!(pulse.len(), 1);

        skeleton
            .configure(ctx, &Theme::new(Mode::Dark, Default::default()))
            .unwrap();
        semantic_snapshot(skeleton.as_mut(), ctx, (200.0, 100.0)).unwrap();
        assert_eq!(
            ctx.motion_manager.get_component_animations(&child),
            authored_ids
        );
        assert_eq!(
            ctx.motion_manager.get_component_animations(&skeleton.id()),
            pulse
        );
    });
}

#[test]
fn skeleton_layout_applies_directly_to_its_authored_children() {
    with_build_context(|ctx| {
        let mut skeleton = Skeleton::build(ctx).unwrap();
        skeleton.configure(ctx, &Theme::default()).unwrap();
        skeleton.root.width(px(100.0)).height(px(30.0));
        for name in ["first", "second"] {
            skeleton
                .root
                .handle()
                .push_with::<Rect, _>(move |child, _| {
                    child.width(px(20.0)).height(px(10.0)).automation_id(name);
                    Ok(())
                })
                .unwrap();
        }
        let snapshot = semantic_snapshot(skeleton.as_mut(), ctx, (160.0, 100.0)).unwrap();
        let first = snapshot.unique_node_by_automation_id("first").unwrap();
        let second = snapshot.unique_node_by_automation_id("second").unwrap();
        assert_eq!(first.parent, second.parent);
        assert_eq!(second.bounds.x, first.bounds.x);
        assert_eq!(second.bounds.y - first.bounds.y, 10.0);

        skeleton
            .root
            .display(flex())
            .flex_direction(flex_row())
            .gap(px(6.0));
        let snapshot = semantic_snapshot(skeleton.as_mut(), ctx, (160.0, 100.0)).unwrap();
        let first = snapshot.unique_node_by_automation_id("first").unwrap();
        let second = snapshot.unique_node_by_automation_id("second").unwrap();
        assert_eq!(second.bounds.x - first.bounds.x, 26.0);
        assert_eq!(second.bounds.y, first.bounds.y);
    });
}

#[component(hierarchy:row { spinner fixed })]
struct NarrowSpinner {
    #[child]
    row: Rect,
    #[child]
    spinner: Spinner,
    #[child]
    fixed: Rect,
}

#[test]
fn spinner_can_shrink_like_the_source_svg_in_a_flex_row() {
    with_build_context(|ctx| {
        let mut scene = NarrowSpinner::build(ctx).unwrap();
        scene
            .row
            .width(px(42.0))
            .height(px(30.0))
            .flex_direction(flex_row());
        scene
            .fixed
            .width(px(32.0))
            .height(px(12.0))
            .flex_shrink(0.0);
        scene
            .spinner
            .configure(ctx, &Theme::default(), SpinnerProps::default())
            .unwrap();
        scene
            .spinner
            .root
            .min_width(px(0.0))
            .automation_id("spinner");
        let snapshot = semantic_snapshot(scene.as_mut(), ctx, (160.0, 100.0)).unwrap();
        let spinner = snapshot.unique_node_by_automation_id("spinner").unwrap();
        assert_eq!((spinner.bounds.width, spinner.bounds.height), (10.0, 16.0));
        assert_eq!(spinner.role, SemanticRole::Status);
    });
}
