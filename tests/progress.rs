use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        semantics::{AutomationValue, SemanticRole},
        testing::{semantic_snapshot, with_build_context},
        var::StateCell,
    },
    progress::{Progress, ProgressProps, ProgressReading},
    theme::Theme,
};

#[test]
fn invalid_progress_domains_preserve_the_accepted_source_and_semantics() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let value = StateCell::new(Some(15.));
        let mut progress = Progress::build(ctx).unwrap();
        progress
            .configure(
                &theme,
                &value,
                ProgressProps {
                    label: "Uploading",
                    min: 10.,
                    max: 20.,
                    ..Default::default()
                },
            )
            .unwrap();
        for (min, max) in [(20., 10.), (f64::NAN, 10.), (0., f64::INFINITY)] {
            assert!(ProgressReading::new(Some(1.), min, max).is_err());
            assert!(
                progress
                    .configure(
                        &theme,
                        &StateCell::new(Some(1.)),
                        ProgressProps {
                            label: "Rejected",
                            min,
                            max,
                            ..Default::default()
                        }
                    )
                    .is_err()
            );
        }
        value.set(Some(26.));
        let snapshot = semantic_snapshot(&mut *progress, ctx, (300., 80.)).unwrap();
        let node = snapshot
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::ProgressBar)
            .unwrap();
        assert_eq!(node.name.as_deref(), Some("Uploading"));
        assert_eq!(node.value, Some(AutomationValue::Number(26.)));
        assert_eq!(node.value_text.as_deref(), Some("26%"));
        assert_eq!(node.numeric_range.unwrap().min(), 10.);
        assert_eq!(node.numeric_range.unwrap().max(), 20.);
    });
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
            assert_eq!(node.value_text.as_deref(), Some("40%"));
            assert_eq!(progress.track.root.get_size().1, height);
            assert_eq!(progress.id(), id);
        }
    });
}
