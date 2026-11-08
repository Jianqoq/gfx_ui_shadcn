//! Root reconfiguration changes presentation without replacing raw readings or native parts.
use gfx_ui_shadcn::{
    gfx_ui::{build::Widget, testing::with_build_context, var::StateCell},
    progress::{NumberFormatOptions, NumberNotation, Progress, ProgressProps},
    theme::Theme,
};
#[test]
fn changing_notation_keeps_raw_values_and_all_part_owners() {
    with_build_context(|ctx| {
        let mut progress = Progress::build(ctx).unwrap();
        let source = StateCell::new(Some(12345.67));
        let theme = Theme::default();
        let ids = (progress.id(), progress.track.id(), progress.indicator.id());
        for (notation, expected) in [
            (NumberNotation::Scientific, "1.235E4"),
            (NumberNotation::Engineering, "12.346E3"),
            (NumberNotation::Compact, "12K"),
        ] {
            progress
                .configure(
                    ctx,
                    &theme,
                    &source,
                    ProgressProps {
                        locale: "en-US".into(),
                        format: Some(NumberFormatOptions {
                            notation,
                            ..Default::default()
                        }),
                        ..Default::default()
                    },
                )
                .unwrap();
            assert_eq!(progress.display().get().formatted_value, expected);
            assert_eq!(
                progress.reading().get_val().value.unwrap().to_bits(),
                12345.67f64.to_bits()
            );
            assert_eq!(
                (progress.id(), progress.track.id(), progress.indicator.id()),
                ids
            );
        }
    });
}
#[test]
fn rejected_compact_precision_keeps_the_accepted_domain_and_source() {
    with_build_context(|ctx| {
        let mut progress = Progress::build(ctx).unwrap();
        let source = StateCell::new(Some(12.5));
        let theme = Theme::default();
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
        assert!(
            progress
                .configure(
                    ctx,
                    &theme,
                    &StateCell::new(Some(80.)),
                    ProgressProps {
                        min: 50.,
                        format: Some(NumberFormatOptions {
                            notation: NumberNotation::Compact,
                            rounding_increment: 5,
                            ..Default::default()
                        }),
                        ..Default::default()
                    }
                )
                .is_err()
        );
        source.set(Some(25.));
        assert_eq!(progress.reading().get_val().min, 0.);
        assert_eq!(progress.display().get().formatted_value, "25%");
    });
}
