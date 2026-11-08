//! Unit formatting shares the root's transactional preparation and original raw input.
use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        testing::{settled_semantic_snapshot, with_build_context},
        var::StateCell,
    },
    progress::{NumberFormatOptions, NumberStyle, NumberUnitDisplay, Progress, ProgressProps},
    theme::Theme,
};
fn options(unit: &str) -> NumberFormatOptions {
    NumberFormatOptions {
        style: NumberStyle::Unit,
        unit: Some(unit.into()),
        unit_display: NumberUnitDisplay::Long,
        ..Default::default()
    }
}
#[test]
fn raw_values_and_owners_survive_unit_and_source_reconfiguration() {
    with_build_context(|ctx| {
        let mut progress = Progress::build(ctx).unwrap();
        let theme = Theme::default();
        let source = StateCell::new(Some(12.5));
        let ids = (progress.id(), progress.track.id(), progress.indicator.id());
        progress
            .configure(
                ctx,
                &theme,
                &source,
                ProgressProps {
                    locale: "en".into(),
                    format: Some(options("meter")),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(progress.display().get().formatted_value, "12.5 meters");
        assert_eq!(progress.reading().get_val().value, Some(12.5));
        let next = StateCell::new(Some(-0.0));
        progress
            .configure(
                ctx,
                &theme,
                &next,
                ProgressProps {
                    locale: "en".into(),
                    format: Some(options("byte-per-second")),
                    ..Default::default()
                },
            )
            .unwrap();
        source.set(Some(90.));
        assert_eq!(
            progress.display().get().formatted_value,
            "-0 bytes per second"
        );
        assert_eq!(
            progress.reading().get_val().value.unwrap().to_bits(),
            (-0.0f64).to_bits()
        );
        assert_eq!(
            (progress.id(), progress.track.id(), progress.indicator.id()),
            ids
        );
    });
}
#[test]
fn null_defers_invalid_unit_and_reconfiguration_recovers_the_same_owner() {
    with_build_context(|ctx| {
        let mut progress = Progress::build(ctx).unwrap();
        let theme = Theme::default();
        let source = StateCell::new(None);
        progress
            .configure(
                ctx,
                &theme,
                &source,
                ProgressProps {
                    locale: "en".into(),
                    format: Some(options("invalid")),
                    ..Default::default()
                },
            )
            .unwrap();
        source.set(Some(1.));
        assert!(settled_semantic_snapshot(progress.as_mut(), ctx, (300., 80.)).is_err());
        source.set(None);
        settled_semantic_snapshot(progress.as_mut(), ctx, (300., 80.)).unwrap();
        progress
            .configure(
                ctx,
                &theme,
                &source,
                ProgressProps {
                    locale: "en".into(),
                    format: Some(options("percent")),
                    ..Default::default()
                },
            )
            .unwrap();
        source.set(Some(0.5));
        settled_semantic_snapshot(progress.as_mut(), ctx, (300., 80.)).unwrap();
        assert_eq!(progress.display().get().formatted_value, "0.5 percent");
    });
}
