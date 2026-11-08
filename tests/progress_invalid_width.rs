//! Invalid CSS width assignments preserve the accepted declaration; removing it clears it.
use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        layout::StyleExt,
        lib::taffy::{self, Dimension},
        motion::MotionPolicy,
        prelude::*,
        testing::{settled_semantic_snapshot, with_build_context},
        var::StateCell,
    },
    progress::{Progress, ProgressProps},
    theme::Theme,
};
fn width(progress: &Progress) -> Dimension {
    let style: taffy::Style<String> = progress.indicator.style().clone().into();
    style.size.width
}
#[test]
fn invalid_percent_update_retains_the_accepted_width_until_null_removes_the_declaration() {
    with_build_context(|ctx| {
        let mut progress = Progress::build(ctx).unwrap();
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let source = StateCell::new(Some(12.5));
        progress
            .configure(
                ctx,
                &theme,
                &source,
                ProgressProps {
                    locale: "en-US".into(),
                    ..Default::default()
                },
            )
            .unwrap();
        progress.width(px(300.));
        settled_semantic_snapshot(progress.as_mut(), ctx, (300., 80.)).unwrap();
        assert_eq!(width(&progress), Dimension::percent(0.125));
        source.set(Some(-1.25));
        settled_semantic_snapshot(progress.as_mut(), ctx, (300., 80.)).unwrap();
        assert_eq!(
            width(&progress),
            Dimension::percent(0.125),
            "CSS rejects a negative width assignment without clearing its accepted declaration"
        );
        source.set(None);
        settled_semantic_snapshot(progress.as_mut(), ctx, (300., 80.)).unwrap();
        assert_eq!(width(&progress), Dimension::auto());
        source.set(Some(-1.25));
        settled_semantic_snapshot(progress.as_mut(), ctx, (300., 80.)).unwrap();
        assert_eq!(
            width(&progress),
            Dimension::auto(),
            "invalid width cannot resurrect a declaration removed by null"
        );
    });
}
#[test]
fn invalid_domain_percentage_preserves_the_declaration_without_rewriting_raw_inputs() {
    with_build_context(|ctx| {
        let mut progress = Progress::build(ctx).unwrap();
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let source = StateCell::new(Some(12.5));
        progress
            .configure(ctx, &theme, &source, ProgressProps::default())
            .unwrap();
        settled_semantic_snapshot(progress.as_mut(), ctx, (300., 80.)).unwrap();
        for (min, max) in [(0., 0.), (12.5, 12.5)] {
            progress
                .configure(
                    ctx,
                    &theme,
                    &source,
                    ProgressProps {
                        min,
                        max,
                        ..Default::default()
                    },
                )
                .unwrap();
            settled_semantic_snapshot(progress.as_mut(), ctx, (300., 80.)).unwrap();
            assert_eq!(width(&progress), Dimension::percent(0.125));
            assert_eq!(progress.reading().get_val().value, Some(12.5));
            assert_eq!(progress.reading().get_val().min, min);
            assert_eq!(progress.reading().get_val().max, max);
        }
    });
}
