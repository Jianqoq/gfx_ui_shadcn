//! Actual Progress updates use the source transition, including consumer-owned dimensions.
#[path = "support/context.rs"]
mod fonts;
use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget, layout::StyleExt, lib::taffy::Dimension, prelude::*,
        testing::settled_semantic_snapshot, var::StateCell,
    },
    progress::{Progress, ProgressProps},
    theme::Theme,
};
#[test]
fn progress_value_updates_hold_the_displayed_fill_until_the_native_animation_frame() {
    fonts::with_fonts(|ctx| {
        let mut progress = Progress::build(ctx).unwrap();
        let source = StateCell::new(Some(40.));
        progress
            .configure(ctx, &Theme::default(), &source, ProgressProps::default())
            .unwrap();
        progress.width(px(300.));
        settled_semantic_snapshot(progress.as_mut(), ctx, (300., 80.)).unwrap();
        assert_eq!(progress.indicator.get_base().get_size().0, 120.);
        source.set(Some(80.));
        let snapshot = settled_semantic_snapshot(progress.as_mut(), ctx, (300., 80.)).unwrap();
        assert_eq!(
            progress.indicator.get_base().get_size().0,
            120.,
            "transition-all must begin at the last displayed fill"
        );
        assert!(snapshot.nodes.iter().any(|node| node.value
            == Some(gfx_ui_shadcn::gfx_ui::semantics::AutomationValue::Number(
                80.
            ))));
        assert!(ctx.motion_manager.has_running_animations());
    });
}
#[test]
fn progress_consumer_width_rebinding_also_transitions_without_losing_the_authored_source() {
    fonts::with_fonts(|ctx| {
        let mut progress = Progress::build(ctx).unwrap();
        progress
            .configure(
                ctx,
                &Theme::default(),
                &StateCell::new(Some(40.)),
                ProgressProps::default(),
            )
            .unwrap();
        progress.width(px(300.));
        let width = StateCell::new(Dimension::length(60.));
        progress.indicator.width(&width);
        settled_semantic_snapshot(progress.as_mut(), ctx, (300., 80.)).unwrap();
        width.set(Dimension::length(180.));
        settled_semantic_snapshot(progress.as_mut(), ctx, (300., 80.)).unwrap();
        assert_eq!(
            progress.indicator.get_base().get_size().0,
            60.,
            "a consumer override replaces the target declaration, not the transition contract"
        );
        let style: gfx_ui_shadcn::gfx_ui::lib::taffy::Style<String> =
            progress.indicator.style().clone().into();
        assert_eq!(style.size.width, Dimension::length(180.));
        assert!(ctx.motion_manager.has_running_animations());
    });
}

#[test]
fn a_consumer_can_disable_the_source_transition_and_progress_rebind_does_not_restore_it() {
    fonts::with_fonts(|ctx| {
        let mut progress = Progress::build(ctx).unwrap();
        let theme = Theme::default();
        let source = StateCell::new(Some(40.));
        progress
            .configure(ctx, &theme, &source, ProgressProps::default())
            .unwrap();
        progress.width(px(300.));
        progress
            .indicator
            .root
            .surface_mut()
            .style_transition(ctx, None)
            .unwrap();
        settled_semantic_snapshot(progress.as_mut(), ctx, (300., 80.)).unwrap();
        source.set(Some(80.));
        settled_semantic_snapshot(progress.as_mut(), ctx, (300., 80.)).unwrap();
        assert_eq!(progress.indicator.get_base().get_size().0, 240.);
        progress
            .configure(ctx, &theme, &source, ProgressProps::default())
            .unwrap();
        source.set(Some(20.));
        settled_semantic_snapshot(progress.as_mut(), ctx, (300., 80.)).unwrap();
        assert_eq!(progress.indicator.get_base().get_size().0, 60.);
        assert!(
            ctx.motion_manager
                .get_component_animations(&progress.indicator.id())
                .is_empty()
        );
    });
}
#[test]
fn live_theme_instant_policy_reaches_the_retained_indicator() {
    fonts::with_fonts(|ctx| {
        let mut progress = Progress::build(ctx).unwrap();
        let theme = Theme::default();
        let source = StateCell::new(Some(40.));
        progress
            .configure(ctx, &theme, &source, ProgressProps::default())
            .unwrap();
        progress.width(px(300.));
        settled_semantic_snapshot(progress.as_mut(), ctx, (300., 80.)).unwrap();
        source.set(Some(80.));
        settled_semantic_snapshot(progress.as_mut(), ctx, (300., 80.)).unwrap();
        assert_eq!(progress.indicator.get_base().get_size().0, 120.);
        theme
            .motion
            .set(gfx_ui_shadcn::gfx_ui::motion::MotionPolicy::Instant);
        settled_semantic_snapshot(progress.as_mut(), ctx, (300., 80.)).unwrap();
        assert_eq!(progress.indicator.get_base().get_size().0, 240.);
    });
}
#[test]
fn progress_transition_oracle_keeps_the_frozen_official_sources() {
    use sha2::{Digest, Sha256};
    let oracle: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/progress-transition-browser.json")).unwrap();
    for (relative, expected) in oracle["sources"].as_object().unwrap() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
        assert_eq!(
            format!("{:x}", Sha256::digest(std::fs::read(path).unwrap())),
            expected.as_str().unwrap()
        );
    }
}
