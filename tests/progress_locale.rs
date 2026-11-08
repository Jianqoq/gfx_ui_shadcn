//! Root locale updates preserve raw values, owner identity and real render-error recovery.
use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        semantics::SemanticRole,
        testing::{settled_semantic_snapshot, with_build_context},
        var::StateCell,
    },
    progress::{NumberLocale, Progress, ProgressProps},
    theme::Theme,
};
fn expected(tag: &str, value: f64) -> String {
    static SOURCE: std::sync::OnceLock<serde_json::Value> = std::sync::OnceLock::new();
    let source = SOURCE.get_or_init(|| {
        serde_json::from_str(include_str!("fixtures/progress-locale-browser.json")).unwrap()
    });
    let bits = format!("{:016x}", value.to_bits());
    source["reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["locale"] == tag)
        .unwrap()["values"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["bits"] == bits)
        .unwrap()["text"]
        .as_str()
        .unwrap()
        .to_owned()
}
#[test]
fn progress_default_format_keeps_source_grouping_and_raw_numeric_values() {
    with_build_context(|ctx| {
        let mut progress = Progress::build(ctx).unwrap();
        progress
            .configure(
                ctx,
                &Theme::default(),
                &StateCell::new(Some(1_234_567.5)),
                ProgressProps {
                    locale: "en-US".into(),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(progress.display().get().formatted_value, "1,234,568%");
        assert_eq!(progress.display().get().reading.value, Some(1_234_567.5));
    });
}
#[test]
fn changing_locale_reformats_current_and_later_readings_without_replacing_parts() {
    with_build_context(|ctx| {
        let mut progress = Progress::build(ctx).unwrap();
        let theme = Theme::default();
        let source = StateCell::new(Some(1234.5));
        let ids = (progress.id(), progress.indicator.id(), progress.track.id());
        for tag in [
            "en-US", "de-DE", "fr-FR", "tr", "so", "ar-EG", "fa", "hi-IN",
        ] {
            progress
                .configure(
                    ctx,
                    &theme,
                    &source,
                    ProgressProps {
                        locale: tag.into(),
                        ..Default::default()
                    },
                )
                .unwrap();
            assert_eq!(
                progress.display().get().formatted_value,
                expected(tag, source.get_val().unwrap())
            );
            source.set(Some(-0.));
            assert_eq!(progress.display().get().formatted_value, expected(tag, -0.));
            assert_eq!(
                progress.reading().get_val().value.unwrap().to_bits(),
                (-0f64).to_bits()
            );
            source.set(Some(1234.5));
            assert_eq!(
                (progress.id(), progress.indicator.id(), progress.track.id()),
                ids
            );
        }
    });
}
#[test]
fn rejected_used_locale_preserves_accepted_names_values_and_source_bindings() {
    with_build_context(|ctx| {
        let mut progress = Progress::build(ctx).unwrap();
        let old = StateCell::new(Some(1234.5));
        progress
            .configure(
                ctx,
                &Theme::default(),
                &old,
                ProgressProps {
                    accessible_name: Some("Accepted"),
                    locale: "de-DE".into(),
                    ..Default::default()
                },
            )
            .unwrap();
        let replacement = StateCell::new(Some(80.));
        assert!(
            progress
                .configure(
                    ctx,
                    &Theme::default(),
                    &replacement,
                    ProgressProps {
                        accessible_name: Some("Rejected"),
                        locale: "bad_locale".into(),
                        ..Default::default()
                    }
                )
                .is_err()
        );
        old.set(Some(-0.));
        assert_eq!(
            progress.display().get().formatted_value,
            expected("de-DE", -0.)
        );
        replacement.set(Some(1234.5));
        assert_eq!(
            progress.display().get().reading.value.unwrap().to_bits(),
            (-0f64).to_bits()
        );
        let snapshot = settled_semantic_snapshot(progress.as_mut(), ctx, (300., 80.)).unwrap();
        assert_eq!(
            snapshot
                .nodes
                .iter()
                .find(|n| n.role == SemanticRole::ProgressBar)
                .unwrap()
                .name
                .as_deref(),
            Some("Accepted")
        );
    });
}
#[test]
fn null_defers_locale_errors_and_a_later_null_schedules_recovery() {
    with_build_context(|ctx| {
        let mut progress = Progress::build(ctx).unwrap();
        let source = StateCell::new(None);
        progress
            .configure(
                ctx,
                &Theme::default(),
                &source,
                ProgressProps {
                    locale: "bad_locale".into(),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(progress.display().get().formatted_value, "");
        source.set(Some(5.));
        assert!(settled_semantic_snapshot(progress.as_mut(), ctx, (300., 80.)).is_err());
        let redraw = progress.get_base().get_redraw_signal();
        redraw.set(false);
        source.set(None);
        assert!(
            redraw.get(),
            "recovering the failed render requires a new frame even when null display is unchanged"
        );
        settled_semantic_snapshot(progress.as_mut(), ctx, (300., 80.)).unwrap();
        progress
            .configure(
                ctx,
                &Theme::default(),
                &source,
                ProgressProps {
                    locale: "fr-FR".into(),
                    ..Default::default()
                },
            )
            .unwrap();
        source.set(Some(1234.5));
        assert_eq!(
            progress.display().get().formatted_value,
            expected("fr-FR", 1234.5)
        );
    });
}
#[test]
fn ordered_locale_preferences_validate_the_whole_used_list() {
    with_build_context(|ctx| {
        let mut progress = Progress::build(ctx).unwrap();
        let source = StateCell::new(Some(1234.5));
        progress
            .configure(
                ctx,
                &Theme::default(),
                &source,
                ProgressProps {
                    locale: NumberLocale::new(["zz-ZZ", "de-DE"]),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(
            progress.display().get().formatted_value,
            expected("de-DE", 1234.5)
        );
        assert!(
            progress
                .configure(
                    ctx,
                    &Theme::default(),
                    &source,
                    ProgressProps {
                        locale: NumberLocale::new(["en-US", "bad_locale"]),
                        ..Default::default()
                    }
                )
                .is_err()
        );
        assert_eq!(
            progress.display().get().formatted_value,
            expected("de-DE", 1234.5)
        );
    });
}
