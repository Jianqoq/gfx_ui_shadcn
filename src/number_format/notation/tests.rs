use super::*;
use crate::number_format::{
    NumberCurrencySign, NumberFormatter, NumberGrouping, NumberLocale, NumberRoundingMode,
    NumberStyle,
};
fn format(locale: &str, options: NumberFormatOptions, value: f64) -> String {
    NumberFormatter::new(&NumberLocale::from(locale), &options)
        .unwrap()
        .format(value)
}
#[test]
fn scientific_and_engineering_use_exact_carries_and_floor_negative_exponents() {
    for (notation, input, expected) in [
        (NumberNotation::Scientific, 999.999, "1E3"),
        (NumberNotation::Engineering, 999.999, "1E3"),
        (NumberNotation::Engineering, 99.999, "100E0"),
        (NumberNotation::Engineering, 0.000012345, "12.35E-6"),
        (NumberNotation::Scientific, -9.999, "-1E1"),
    ] {
        assert_eq!(
            format(
                "en",
                NumberFormatOptions {
                    notation,
                    maximum_fraction_digits: Some(2),
                    ..Default::default()
                },
                input
            ),
            expected
        );
    }
    assert_eq!(
        format(
            "en",
            NumberFormatOptions {
                notation: NumberNotation::Scientific,
                maximum_fraction_digits: Some(2),
                rounding_mode: NumberRoundingMode::Ceil,
                ..Default::default()
            },
            -9.999
        ),
        "-9.99E0"
    );
}
#[test]
fn compact_uses_authored_locale_multipliers_and_explicit_positive_word_forms() {
    for (locale, input, display, expected) in [
        ("en", 1000., NumberCompactDisplay::Short, "1K"),
        ("ja", 10000., NumberCompactDisplay::Short, "1万"),
        ("fr", 1000., NumberCompactDisplay::Long, "mille"),
        ("fr", -1000., NumberCompactDisplay::Long, "-1 millier"),
        ("en", 999999.5, NumberCompactDisplay::Short, "1M"),
    ] {
        assert_eq!(
            format(
                locale,
                NumberFormatOptions {
                    notation: NumberNotation::Compact,
                    compact_display: display,
                    ..Default::default()
                },
                input
            ),
            expected
        );
    }
}
#[test]
fn omitted_compact_grouping_and_explicit_auto_are_distinct() {
    let o = NumberFormatOptions {
        notation: NumberNotation::Compact,
        ..Default::default()
    };
    assert_eq!(format("de", o.clone(), 1234.), "1234");
    assert_eq!(
        format(
            "de",
            NumberFormatOptions {
                use_grouping: NumberGrouping::Auto,
                ..o
            },
            1234.
        ),
        "1.234"
    );
}
#[test]
fn compact_symbol_patterns_and_fallback_keep_their_respective_accounting_rules() {
    let options = NumberFormatOptions {
        notation: NumberNotation::Compact,
        style: NumberStyle::Currency,
        currency: Some("USD".into()),
        currency_sign: NumberCurrencySign::Accounting,
        ..Default::default()
    };
    assert_eq!(format("en", options.clone(), -1.), "($1)");
    assert_eq!(format("en", options, -1000.), "-$1K");
}
#[test]
fn exponent_digits_and_symbols_follow_the_accepted_numbering_system() {
    assert_eq!(
        format(
            "sv",
            NumberFormatOptions {
                notation: NumberNotation::Scientific,
                ..Default::default()
            },
            0.0125
        ),
        "1,25×10^−2"
    );
    assert_eq!(
        format(
            "fa",
            NumberFormatOptions {
                notation: NumberNotation::Scientific,
                ..Default::default()
            },
            0.0125
        ),
        "۱٫۲۵×۱۰^\u{200e}−۲"
    );
}
