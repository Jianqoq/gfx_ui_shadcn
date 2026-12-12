//! Explicit source options format the raw reading; absence selects the default percent branch.
use gfx_ui_shadcn::{
    gfx_ui::{build::Widget, testing::with_build_context, var::StateCell},
    progress::{NumberFormatOptions, Progress, ProgressProps},
    theme::Theme,
};
#[test]
fn an_explicit_empty_format_uses_decimal_without_scaling_the_raw_reading() {
    with_build_context(|ctx| {
        let mut progress = Progress::build(ctx).unwrap();
        let value = StateCell::new(Some(12.5));
        progress
            .configure(
                ctx,
                &Theme::default(),
                &value,
                ProgressProps {
                    locale: "en-US".into(),
                    format: Some(NumberFormatOptions::default()),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(progress.display().get().formatted_value, "12.5");
        assert_eq!(progress.reading().get_val().value, Some(12.5));
    });
}

#[test]
fn explicit_format_reconfiguration_retires_sources_and_keeps_part_owners() {
    use gfx_ui_shadcn::progress::NumberSignDisplay;
    with_build_context(|ctx| {
        let mut progress = Progress::build(ctx).unwrap();
        let theme = Theme::default();
        let old = StateCell::new(Some(12.5));
        let ids = (progress.id(), progress.track.id(), progress.indicator.id());
        progress
            .configure(
                ctx,
                &theme,
                &old,
                ProgressProps {
                    locale: "en-US".into(),
                    format: Some(NumberFormatOptions::default()),
                    ..Default::default()
                },
            )
            .unwrap();
        let replacement = StateCell::new(Some(-0.1));
        progress
            .configure(
                ctx,
                &theme,
                &replacement,
                ProgressProps {
                    locale: "en-US".into(),
                    format: Some(NumberFormatOptions {
                        minimum_fraction_digits: Some(2),
                        maximum_fraction_digits: Some(2),
                        sign_display: NumberSignDisplay::Always,
                        ..Default::default()
                    }),
                    ..Default::default()
                },
            )
            .unwrap();
        old.set(Some(90.));
        assert_eq!(progress.display().get().formatted_value, "-0.10");
        replacement.set(Some(0.005));
        assert_eq!(progress.display().get().formatted_value, "+0.01");
        assert_eq!(
            progress.reading().get_val().value.unwrap().to_bits(),
            0.005f64.to_bits()
        );
        assert_eq!(
            (progress.id(), progress.track.id(), progress.indicator.id()),
            ids
        );
    });
}
#[test]
fn rejected_format_keeps_the_accepted_name_domain_and_source_subscription() {
    use gfx_ui_shadcn::gfx_ui::{semantics::SemanticRole, testing::settled_semantic_snapshot};
    with_build_context(|ctx| {
        let mut progress = Progress::build(ctx).unwrap();
        let old = StateCell::new(Some(12.5));
        progress
            .configure(
                ctx,
                &Theme::default(),
                &old,
                ProgressProps {
                    locale: "en-US".into(),
                    accessible_name: Some("Accepted"),
                    min: 10.,
                    format: Some(NumberFormatOptions {
                        minimum_fraction_digits: Some(2),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
            )
            .unwrap();
        assert!(
            progress
                .configure(
                    ctx,
                    &Theme::default(),
                    &StateCell::new(Some(80.)),
                    ProgressProps {
                        accessible_name: Some("Rejected"),
                        min: 50.,
                        format: Some(NumberFormatOptions {
                            minimum_integer_digits: 0,
                            ..Default::default()
                        }),
                        ..Default::default()
                    }
                )
                .is_err()
        );
        old.set(Some(13.));
        assert_eq!(progress.display().get().formatted_value, "13.00");
        assert_eq!(progress.reading().get_val().min, 10.);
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
fn null_defers_invalid_options_and_valid_reconfiguration_recovers_the_owner() {
    use gfx_ui_shadcn::gfx_ui::testing::settled_semantic_snapshot;
    with_build_context(|ctx| {
        let mut progress = Progress::build(ctx).unwrap();
        let source = StateCell::new(None);
        let id = progress.id();
        progress
            .configure(
                ctx,
                &Theme::default(),
                &source,
                ProgressProps {
                    locale: "en-US".into(),
                    format: Some(NumberFormatOptions {
                        maximum_fraction_digits: Some(101),
                        ..Default::default()
                    }),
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
                &Theme::default(),
                &source,
                ProgressProps {
                    locale: "en-US".into(),
                    format: Some(NumberFormatOptions {
                        minimum_fraction_digits: Some(3),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
            )
            .unwrap();
        source.set(Some(0.));
        assert_eq!(progress.display().get().formatted_value, "0.000");
        assert_eq!(progress.id(), id);
    });
}
#[test]
fn aria_override_keeps_format_validation_and_receives_the_formatted_raw_value() {
    use gfx_ui_shadcn::progress::ProgressAriaFormatter;
    use std::{cell::RefCell, rc::Rc};
    with_build_context(|ctx| {
        let mut progress = Progress::build(ctx).unwrap();
        let source = StateCell::new(Some(12.5));
        let seen = Rc::new(RefCell::new(Vec::new()));
        let output = seen.clone();
        let aria: ProgressAriaFormatter = Rc::new(move |text, value| {
            output.borrow_mut().push((text.to_owned(), value));
            format!("formatted:{text}")
        });
        assert!(
            progress
                .configure(
                    ctx,
                    &Theme::default(),
                    &source,
                    ProgressProps {
                        locale: "en-US".into(),
                        value_text: Some("Authored"),
                        aria_formatter: Some(aria.clone()),
                        format: Some(NumberFormatOptions {
                            minimum_integer_digits: 0,
                            ..Default::default()
                        }),
                        ..Default::default()
                    }
                )
                .is_err()
        );
        assert!(seen.borrow().is_empty());
        let format = NumberFormatOptions {
            minimum_fraction_digits: Some(2),
            ..Default::default()
        };
        progress
            .configure(
                ctx,
                &Theme::default(),
                &source,
                ProgressProps {
                    locale: "en-US".into(),
                    value_text: Some("Authored"),
                    aria_formatter: Some(aria.clone()),
                    format: Some(format.clone()),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(progress.display().get().formatted_value, "12.50");
        assert_eq!(progress.display().get().value_text, "Authored");
        assert_eq!(&*seen.borrow(), &[("12.50".into(), Some(12.5))]);
        source.set(None);
        assert_eq!(seen.borrow().last().unwrap(), &(String::new(), None));
        assert_eq!(progress.display().get().value_text, "Authored");
        source.set(Some(12.5));
        progress
            .configure(
                ctx,
                &Theme::default(),
                &source,
                ProgressProps {
                    locale: "en-US".into(),
                    aria_formatter: Some(aria),
                    format: Some(format),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(progress.display().get().value_text, "formatted:12.50");
        assert_eq!(seen.borrow().last().unwrap(), &("12.50".into(), Some(12.5)));
    });
}

#[test]
fn aria_empty_override_preserves_reentrant_formatter_updates() {
    use gfx_ui_shadcn::gfx_ui::{
        semantics::{AutomationValue, SemanticRole},
        testing::settled_semantic_snapshot,
    };
    use std::rc::Rc;
    with_build_context(|ctx| {
        let mut progress = Progress::build(ctx).unwrap();
        let source = StateCell::new(Some(40.));
        let newer = source.clone();
        progress
            .configure(
                ctx,
                &Theme::default(),
                &source,
                ProgressProps {
                    locale: "en-US".into(),
                    value_text: Some(""),
                    aria_formatter: Some(Rc::new(move |text, value| {
                        if value == Some(40.) {
                            newer.set(Some(80.));
                        }
                        format!("Loaded {text}")
                    })),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(progress.display().get().formatted_value, "80%");
        assert_eq!(progress.display().get().value_text, "");
        let snapshot = settled_semantic_snapshot(progress.as_mut(), ctx, (300., 80.)).unwrap();
        let bar = snapshot
            .nodes
            .iter()
            .find(|node| node.role == SemanticRole::ProgressBar)
            .unwrap();
        assert_eq!(bar.value, Some(AutomationValue::Number(80.)));
        assert_eq!(bar.value_text.as_deref(), Some(""));
    });
}

#[test]
fn native_custom_formatter_owns_its_policy_without_preparing_unused_options() {
    use std::rc::Rc;
    with_build_context(|ctx| {
        let mut progress = Progress::build(ctx).unwrap();
        let source = StateCell::new(Some(12.5));
        progress
            .configure(
                ctx,
                &Theme::default(),
                &source,
                ProgressProps {
                    locale: "bad_locale".into(),
                    format: Some(NumberFormatOptions {
                        minimum_integer_digits: 0,
                        ..Default::default()
                    }),
                    formatter: Some(Rc::new(|reading| format!("raw:{}", reading.value.unwrap()))),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(progress.display().get().formatted_value, "raw:12.5");
        source.set(None);
        assert_eq!(progress.display().get().formatted_value, "");
        source.set(Some(1.25));
        assert_eq!(progress.display().get().formatted_value, "raw:1.25");
    });
}
