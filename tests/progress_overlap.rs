//! Source appends its generated Track after authored children; paint and hit must agree.
#[path = "support/context.rs"]
mod fonts;
#[path = "support/frames.rs"]
mod frames;
#[path = "support/progress.rs"]
mod scene;
use gfx_ui_shadcn::{
    gfx_ui::{
        build::{BuildContext, Widget},
        hit_test::result::BoxHitTestResult,
        ids::ElementId,
        input::MouseButton,
        layout::StyleExt,
        motion::MotionPolicy,
        prelude::*,
        var::StateCell,
    },
    progress::ProgressProps,
    theme::Theme,
};

fn configure(ctx: &mut BuildContext<'_>) -> Box<scene::Case> {
    let theme = Theme::default();
    theme.motion.set(MotionPolicy::Instant);
    let mut case = scene::Case::build(ctx).unwrap();
    case.configure(
        ctx,
        &theme,
        &StateCell::new(Some(50.)),
        ProgressProps::default(),
        "Overlay",
        false,
    )
    .unwrap();
    case.progress.width(px(300.)).height(px(40.)).gap(px(0.));
    case.label
        .position(absolute())
        .inset_left(px(0.))
        .inset_top(px(0.))
        .width(px(300.))
        .height(px(40.));
    case.label_text.visible(false);
    case.progress
        .track
        .position(absolute())
        .inset_left(px(0.))
        .inset_top(px(0.))
        .height(px(40.));
    case.label.on_clicked(ctx, MouseButton::Left, |_| Ok(()));
    case.progress
        .track
        .on_clicked(ctx, MouseButton::Left, |_| Ok(()));
    case.progress
        .indicator
        .on_clicked(ctx, MouseButton::Left, |_| Ok(()));
    frames::idle(case.as_mut(), ctx, (300., 40.)).unwrap();
    case
}
fn target(case: &scene::Case, point: (f32, f32)) -> ElementId {
    let mut hit = BoxHitTestResult::default();
    assert!(Widget::hit_test(case, &mut hit, point, None).unwrap());
    hit.entries()
        .first()
        .expect("visible overlap target")
        .target
}
#[test]
fn source_appended_track_and_indicator_win_equal_layer_hits_through_native_root_aliases() {
    fonts::with_fonts(|ctx| {
        let case = configure(ctx);
        assert_eq!(
            ctx.tree.children(case.id()).unwrap().last(),
            Some(&case.progress.track.id())
        );
        assert_eq!(target(&case, (20., 20.)), case.progress.indicator.id());
        assert_eq!(target(&case, (220., 20.)), case.progress.track.id());
    });
}
#[test]
fn caller_elevated_label_retains_pointer_priority_without_reordering_source_children() {
    fonts::with_fonts(|ctx| {
        let mut case = configure(ctx);
        let source_order = ctx.tree.children(case.id()).unwrap();
        for layer in [1, 0, 1] {
            case.label.paint_layer(layer);
            frames::idle(case.as_mut(), ctx, (300., 40.)).unwrap();
            let expected = if layer == 0 {
                case.progress.indicator.id()
            } else {
                case.label.id()
            };
            assert_eq!(target(&case, (20., 20.)), expected);
            assert_eq!(ctx.tree.children(case.id()).unwrap(), source_order);
        }
    });
}

#[test]
fn overlap_oracle_preserves_the_pinned_sources_and_complete_pointer_matrix() {
    use sha2::{Digest, Sha256};
    let oracle: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/progress-overlap-browser.json")).unwrap();
    for (relative, expected) in oracle["sources"].as_object().unwrap() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
        assert_eq!(
            format!("{:x}", Sha256::digest(std::fs::read(path).unwrap())),
            expected.as_str().unwrap(),
            "{relative}"
        );
    }
    let profiles = oracle["profiles"].as_array().unwrap();
    assert_eq!(profiles.len(), 4);
    let pointer_targets: usize = profiles
        .iter()
        .map(|profile| {
            let frames = profile["frames"].as_array().unwrap();
            assert_eq!(frames.len(), 4);
            frames
                .iter()
                .map(|frame| frame["hits"].as_array().unwrap().len())
                .sum::<usize>()
        })
        .sum();
    assert_eq!(pointer_targets, 32);
}
