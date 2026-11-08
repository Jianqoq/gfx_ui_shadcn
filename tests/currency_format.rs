//! Currency uses the same raw-value and owner contract as other explicit formats.
use gfx_ui_shadcn::{
    gfx_ui::{build::Widget, testing::with_build_context, var::StateCell},
    progress::{NumberFormatOptions, NumberStyle, Progress, ProgressProps},
    theme::Theme,
};
#[test]
fn currency_default_formats_the_raw_value_with_its_currency_fraction_rules() {
    with_build_context(|ctx| {
        let mut progress = Progress::build(ctx).unwrap();
        let source = StateCell::new(Some(12.5));
        progress
            .configure(
                ctx,
                &Theme::default(),
                &source,
                ProgressProps {
                    locale: "en-US".into(),
                    format: Some(NumberFormatOptions {
                        style: NumberStyle::Currency,
                        currency: Some("usd".into()),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(progress.display().get().formatted_value, "$12.50");
        assert_eq!(progress.reading().get_val().value, Some(12.5));
    });
}
#[test]
fn explicit_precision_is_not_rounded_again_to_currency_defaults() {
    with_build_context(|ctx| {
        let mut progress = Progress::build(ctx).unwrap();
        progress
            .configure(
                ctx,
                &Theme::default(),
                &StateCell::new(Some(12.345)),
                ProgressProps {
                    locale: "en-US".into(),
                    format: Some(NumberFormatOptions {
                        style: NumberStyle::Currency,
                        currency: Some("USD".into()),
                        maximum_significant_digits: Some(3),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(progress.display().get().formatted_value, "$12.3");
    });
}

#[test]
fn an_identity_currency_symbol_does_not_fall_through_to_a_parent_symbol() {
    with_build_context(|ctx| {
        let mut progress = Progress::build(ctx).unwrap();
        progress
            .configure(
                ctx,
                &Theme::default(),
                &StateCell::new(Some(12.5)),
                ProgressProps {
                    locale: "de-DE".into(),
                    format: Some(NumberFormatOptions {
                        style: NumberStyle::Currency,
                        currency: Some("XXX".into()),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(progress.display().get().formatted_value, "12,50\u{a0}XXX");
    });
}

#[test]
fn currency_specific_separators_are_preserved() {
    with_build_context(|ctx| {
        let mut progress = Progress::build(ctx).unwrap();
        progress
            .configure(
                ctx,
                &Theme::default(),
                &StateCell::new(Some(12.5)),
                ProgressProps {
                    locale: "pt-PT".into(),
                    format: Some(NumberFormatOptions {
                        style: NumberStyle::Currency,
                        currency: Some("PTE".into()),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(progress.display().get().formatted_value, "12$50");
    });
}

#[test]
fn a_currency_separator_override_keeps_the_selected_numbering_system_and_unset_group() {
    use gfx_ui_shadcn::progress::NumberCurrencyDisplay;
    with_build_context(|ctx| {
        let mut progress = Progress::build(ctx).unwrap();
        progress
            .configure(
                ctx,
                &Theme::default(),
                &StateCell::new(Some(1_234_567.89)),
                ProgressProps {
                    locale: "pt-CV-u-nu-arab".into(),
                    format: Some(NumberFormatOptions {
                        style: NumberStyle::Currency,
                        currency: Some("CVE".into()),
                        currency_display: NumberCurrencyDisplay::Code,
                        ..Default::default()
                    }),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(
            progress.display().get().formatted_value,
            "١٬٢٣٤٬٥٦٧$٨٩\u{a0}CVE"
        );
    });
}
#[test]
fn an_unused_currency_is_lazy_and_can_recover_after_an_active_validation_error() {
    use gfx_ui_shadcn::gfx_ui::testing::settled_semantic_snapshot;
    with_build_context(|ctx| {
        let mut progress = Progress::build(ctx).unwrap();
        let source = StateCell::new(None);
        let owner = progress.id();
        progress
            .configure(
                ctx,
                &Theme::default(),
                &source,
                ProgressProps {
                    locale: "en-US".into(),
                    format: Some(NumberFormatOptions {
                        style: NumberStyle::Currency,
                        ..Default::default()
                    }),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(progress.display().get().formatted_value, "");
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
                        style: NumberStyle::Currency,
                        currency: Some("JPY".into()),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
            )
            .unwrap();
        source.set(Some(12.5));
        assert_eq!(progress.display().get().formatted_value, "¥13");
        assert_eq!(progress.id(), owner);
    });
}

#[test]
fn currency_symbol_and_name_use_their_respective_grouping_patterns() {
    use gfx_ui_shadcn::progress::NumberCurrencyDisplay;
    with_build_context(|ctx| {
        let mut progress = Progress::build(ctx).unwrap();
        let source = StateCell::new(Some(1_234_567.89));
        let configure = |display| ProgressProps {
            locale: "ml".into(),
            format: Some(NumberFormatOptions {
                style: NumberStyle::Currency,
                currency: Some("USD".into()),
                currency_display: display,
                ..Default::default()
            }),
            ..Default::default()
        };
        progress
            .configure(
                ctx,
                &Theme::default(),
                &source,
                configure(NumberCurrencyDisplay::Code),
            )
            .unwrap();
        assert_eq!(
            progress.display().get().formatted_value,
            "USD\u{a0}1,234,567.89"
        );
        progress
            .configure(
                ctx,
                &Theme::default(),
                &source,
                configure(NumberCurrencyDisplay::Name),
            )
            .unwrap();
        assert!(
            progress
                .display()
                .get()
                .formatted_value
                .starts_with("12,34,567.89 ")
        );
    });
}

#[test]
fn an_explicit_numbering_system_uses_its_own_decimal_group_sizes() {
    with_build_context(|ctx| {
        let mut progress = Progress::build(ctx).unwrap();
        progress
            .configure(
                ctx,
                &Theme::default(),
                &StateCell::new(Some(1_234_567.89)),
                ProgressProps {
                    locale: "te-u-nu-telu".into(),
                    format: Some(NumberFormatOptions::default()),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(progress.display().get().formatted_value, "౧,౨౩౪,౫౬౭.౮౯");
    });
}
