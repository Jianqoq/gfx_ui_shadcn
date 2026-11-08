//! Changing the source formatter policy must retain raw readings and native part owners.
use gfx_ui_shadcn::{
    gfx_ui::{build::Widget, testing::with_build_context, var::StateCell},
    progress::{NumberFormatOptions, NumberLocale, NumberLocaleMatcher, Progress, ProgressProps},
    theme::Theme,
};
#[test]
fn matching_policy_and_preferences_reconfigure_without_replacing_native_parts_or_readings() {
    with_build_context(|ctx| {
        let mut root = Progress::build(ctx).unwrap();
        let theme = Theme::default();
        let source = StateCell::new(Some(1234.5));
        let owners = (root.id(), root.track.id(), root.indicator.id());
        for (locale_matcher, locale, expected) in [
            (
                NumberLocaleMatcher::Lookup,
                NumberLocale::new(["sr-Arab", "fr-FR"]),
                "1.234,5",
            ),
            (
                NumberLocaleMatcher::BestFit,
                NumberLocale::new(["sr-Arab", "fr-FR"]),
                "1.234,5",
            ),
            (
                NumberLocaleMatcher::BestFit,
                NumberLocale::new(["zh-Latn", "de-DE"]),
                "1,234.5",
            ),
        ] {
            root.configure(
                ctx,
                &theme,
                &source,
                ProgressProps {
                    locale,
                    format: Some(NumberFormatOptions {
                        locale_matcher,
                        ..Default::default()
                    }),
                    ..Default::default()
                },
            )
            .unwrap();
            assert_eq!(root.display().get().formatted_value, expected);
            assert_eq!(
                root.reading().get_val().value.unwrap().to_bits(),
                1234.5f64.to_bits()
            );
            assert_eq!((root.id(), root.track.id(), root.indicator.id()), owners);
        }
        source.set(Some(-0.));
        assert_eq!(root.display().get().formatted_value, "-0");
        assert_eq!(
            root.reading().get_val().value.unwrap().to_bits(),
            (-0f64).to_bits()
        );
    });
}
