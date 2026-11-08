//! Source defaults are zero-width; consumer declarations survive controller and theme rebinding.
#[path = "support/context.rs"]
mod fonts;
#[path = "support/frames.rs"]
mod frames;
#[path = "support/progress.rs"]
mod scene;
use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        layout::StyleExt,
        lib::taffy::LengthPercentage,
        motion::MotionPolicy,
        prelude::*,
        props::{BorderStyle, BorderWidths},
        var::StateCell,
    },
    progress::ProgressProps,
    theme::Theme,
};
#[test]
fn all_progress_surfaces_keep_zero_default_width_and_consumer_borders_on_rebind() {
    fonts::with_fonts(|ctx| {
        let mut case = scene::Case::build(ctx).unwrap();
        let theme = Theme::default();
        // This case verifies final border declarations. Actual animated frames have a
        // separate native/browser oracle and must not be mistaken for their endpoints.
        theme.motion.set(MotionPolicy::Instant);
        let widths = StateCell::new(BorderWidths::all(2.));
        case.configure(
            ctx,
            &theme,
            &StateCell::new(Some(40.)),
            ProgressProps::default(),
            "Transfer",
            true,
        )
        .unwrap();
        for part in [
            case.progress.root.as_mut(),
            case.label.root.as_mut(),
            case.value.root.as_mut(),
            case.progress.track.root.as_mut(),
            case.progress.indicator.root.as_mut(),
        ] {
            let border = ctx.tree.taffy_style(part.id()).unwrap().border;
            assert_eq!(
                [border.left, border.top, border.right, border.bottom],
                [LengthPercentage::length(0.); 4]
            );
            part.surface_mut()
                .border_widths(&widths)
                .border_style(BorderStyle::Dashed);
        }
        case.progress.width(px(300.)).height(px(120.));
        let replacement_theme = Theme::default();
        replacement_theme.motion.set(MotionPolicy::Instant);
        case.configure(
            ctx,
            &replacement_theme,
            &StateCell::new(Some(75.)),
            ProgressProps::default(),
            "Transfer",
            true,
        )
        .unwrap();
        for width in [2., 3.] {
            widths.set(BorderWidths::all(width));
            frames::idle(case.as_mut(), ctx, (300., 120.)).unwrap();
            for part in [
                case.progress.root.as_mut(),
                case.label.root.as_mut(),
                case.value.root.as_mut(),
                case.progress.track.root.as_mut(),
                case.progress.indicator.root.as_mut(),
            ] {
                let border = ctx.tree.taffy_style(part.id()).unwrap().border;
                assert_eq!(
                    [border.left, border.top, border.right, border.bottom],
                    [LengthPercentage::length(width); 4]
                );
                assert_eq!(part.surface_mut().get_border_style(), BorderStyle::Dashed);
            }
        }
    });
}

#[test]
fn progress_style_oracle_is_bound_to_the_frozen_official_sources() {
    use sha2::{Digest, Sha256};
    let oracle: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/progress-style-browser.json")).unwrap();
    for (path, expected) in oracle["sources"].as_object().unwrap() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
        assert_eq!(
            format!("{:x}", Sha256::digest(std::fs::read(path).unwrap())),
            expected.as_str().unwrap()
        );
    }
}
