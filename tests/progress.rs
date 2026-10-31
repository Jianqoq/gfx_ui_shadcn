use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        semantics::{AutomationValue, SemanticRole},
        testing::{semantic_snapshot, with_build_context},
        var::StateCell,
    },
    progress::{Progress, ProgressProps, ProgressReading, ProgressStatus},
    theme::Theme,
};

#[test]
fn progress_normalizes_domains_clamps_values_and_treats_nonfinite_as_indeterminate() {
    let cases = [
        (
            Some(5.0),
            Some(10.0),
            Some(0.0),
            ProgressStatus::Progressing,
        ),
        (
            Some(15.0),
            Some(15.0),
            Some(50.0),
            ProgressStatus::Progressing,
        ),
        (
            Some(30.0),
            Some(20.0),
            Some(100.0),
            ProgressStatus::Complete,
        ),
        (None, None, None, ProgressStatus::Indeterminate),
        (Some(f64::NAN), None, None, ProgressStatus::Indeterminate),
        (
            Some(f64::INFINITY),
            None,
            None,
            ProgressStatus::Indeterminate,
        ),
    ];
    for (input, value, percent, status) in cases {
        let reading = ProgressReading::new(input, 10.0, 20.0).unwrap();
        assert_eq!(reading.value, value);
        assert_eq!(reading.percent, percent);
        assert_eq!(reading.status, status);
    }
    assert!(ProgressReading::new(Some(1.0), 20.0, 10.0).is_err());
    assert!(ProgressReading::new(Some(1.0), f64::NAN, 10.0).is_err());
    assert!(ProgressReading::new(Some(1.0), 0.0, f64::INFINITY).is_err());
    let equal = ProgressReading::new(Some(1.0), 1.0, 1.0).unwrap();
    assert_eq!(equal.percent, Some(0.0));
    assert_eq!(equal.status, ProgressStatus::Complete);
}

#[test]
fn native_progress_publishes_clamped_value_and_clears_numeric_value_when_indeterminate() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let value = StateCell::new(Some(25.0));
        let mut progress = Progress::build(ctx).unwrap();
        progress
            .configure(
                &theme,
                &value,
                ProgressProps {
                    label: "Uploading",
                    min: 10.0,
                    max: 20.0,
                    show_value: true,
                    ..Default::default()
                },
            )
            .unwrap();
        let id = progress.id();
        let snapshot = semantic_snapshot(&mut *progress, ctx, (300.0, 80.0)).unwrap();
        let node = snapshot
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::ProgressBar)
            .unwrap();
        assert_eq!(node.name.as_deref(), Some("Uploading"));
        assert_eq!(node.value, Some(AutomationValue::Number(20.0)));
        assert_eq!(node.numeric_range.unwrap().min(), 10.0);
        assert_eq!(node.numeric_range.unwrap().max(), 20.0);
        value.set(None);
        let snapshot = semantic_snapshot(&mut *progress, ctx, (300.0, 80.0)).unwrap();
        let node = snapshot
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::ProgressBar)
            .unwrap();
        assert!(!matches!(node.value, Some(AutomationValue::Number(_))));
        assert_eq!(progress.id(), id);
    });
}

#[test]
fn progress_handles_extreme_finite_domains_and_half_up_percent_formatting() {
    let reading = ProgressReading::new(Some(0.0), -f64::MAX, f64::MAX).unwrap();
    assert_eq!(reading.percent, Some(50.0));
    assert_eq!(
        ProgressReading::new(Some(2.5), 0.0, 100.0)
            .unwrap()
            .formatted(),
        "3%"
    );
    assert_eq!(
        ProgressReading::new(None, 0.0, 100.0).unwrap().formatted(),
        ""
    );
}

#[test]
fn progress_rebinding_retires_old_values_and_style_updates_track_size_in_place() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let old = StateCell::new(Some(10.0));
        let new = StateCell::new(Some(40.0));
        let mut progress = Progress::build(ctx).unwrap();
        for source in [&old, &new] {
            progress
                .configure(
                    &theme,
                    source,
                    ProgressProps {
                        label: "Importing",
                        ..Default::default()
                    },
                )
                .unwrap();
        }
        let id = progress.id();
        old.set(Some(90.0));
        for (style, height) in [
            (gfx_ui_shadcn::style::Style::Nova, 4.0),
            (gfx_ui_shadcn::style::Style::Vega, 6.0),
        ] {
            theme.style.set(style);
            let snapshot = semantic_snapshot(&mut *progress, ctx, (300.0, 80.0)).unwrap();
            let node = snapshot
                .nodes
                .iter()
                .find(|n| n.role == SemanticRole::ProgressBar)
                .unwrap();
            assert_eq!(node.value, Some(AutomationValue::Number(40.0)));
            assert_eq!(progress.track.root.get_size().1, height);
            assert_eq!(progress.id(), id);
        }
    });
}
