use gfx_ui_shadcn::{
    gfx_ui::{
        animation::VisualTransition,
        build::Widget,
        layout::StyleExt,
        prelude::*,
        semantics::SemanticRole,
        testing::{semantic_snapshot, with_build_context},
    },
    skeleton::Skeleton,
    spinner::{Spinner, SpinnerProps},
    theme::{Mode, Theme},
};
#[test]
fn loading_placeholders_are_decorative_and_reconfiguration_retires_old_timelines() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut skeleton = Skeleton::build(ctx).unwrap();
        skeleton.root.width(px(160.0)).height(px(24.0));
        for mode in [Mode::Light, Mode::Dark] {
            theme.set_mode(mode);
            skeleton.configure(ctx, &theme).unwrap();
            let s = semantic_snapshot(&mut *skeleton, ctx, (300.0, 100.0)).unwrap();
            assert!(s.nodes.iter().all(|n| !n.focusable && !n.clickable));
            assert_eq!(skeleton.root.get_size(), (160.0, 24.0));
            assert_eq!(
                ctx.animation_manager
                    .get_component_animations(&skeleton.root.id())
                    .len(),
                1
            );
        }
        theme.motion.set(VisualTransition::Instant);
        ctx.animation_manager.update_animations().unwrap();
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
        assert_eq!(spinner.root.get_size(), (16.0, 16.0));
        ctx.animation_manager.update_animations().unwrap();
        let animation = ctx
            .animation_manager
            .get_component_animations(&spinner.root.id())[0];
        ctx.animation_manager.get_mut(animation).unwrap().start_time =
            Some(std::time::Instant::now() - std::time::Duration::from_millis(125));
        ctx.animation_manager.update_animations().unwrap();
        semantic_snapshot(&mut *spinner, ctx, (80.0, 80.0)).unwrap();
        assert_eq!(spinner.root.get_size(), (16.0, 16.0));
        assert!(spinner.icon.get_base().world_bounds().width() > 20.0);
        for (label, size) in [("Refreshing", 24.0), ("", 0.0)] {
            spinner
                .configure(ctx, &theme, SpinnerProps { label, size })
                .unwrap();
            semantic_snapshot(&mut *spinner, ctx, (80.0, 80.0)).unwrap();
            assert_eq!(spinner.root.get_size(), (size, size));
            assert_eq!(
                ctx.animation_manager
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
            .animation_manager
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
            assert_eq!(spinner.root.get_size(), (20.0, 20.0));
            assert_eq!(
                ctx.animation_manager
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
            .content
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
            assert!(skeleton.content.contains(child));
            assert!(s.nodes.iter().any(|n| n.name.as_deref() == Some("Preview")));
        }
    });
}
