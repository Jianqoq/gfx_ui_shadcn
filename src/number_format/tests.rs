use super::*;

#[test]
fn default_decimal_matches_the_unmodified_official_helper_locale_matrix() {
    let source: serde_json::Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/number-defaults-browser.json"
    ))
    .unwrap();
    let cldr: serde_json::Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/number-defaults-cldr.json"
    ))
    .unwrap();
    let mut failures = Vec::new();
    let mut data_differences = 0;
    let mut checked = 0;
    for report in source["reports"].as_array().unwrap() {
        let locale = if let Some(tag) = report["locale"].as_str() {
            NumberLocale::from(tag)
        } else {
            NumberLocale::new(
                report["locale"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|tag| tag.as_str().unwrap()),
            )
        };
        let formatter = DefaultDecimalFormatter::new(&locale);
        if report.get("error").is_some() {
            assert!(
                formatter.is_err(),
                "{:?}: expected source error",
                locale.locales()
            );
            continue;
        }
        let formatter = formatter.unwrap();
        // Native CLDR supports more languages than this Chrome build. Keep those records,
        // but compare strings only where both implementations actually support the language.
        if report["supported"] == false {
            continue;
        }
        for sample in report["values"].as_array().unwrap() {
            let value =
                f64::from_bits(u64::from_str_radix(sample["bits"].as_str().unwrap(), 16).unwrap());
            let actual = formatter.format(value).unwrap();
            let expected = sample["text"].as_str().unwrap();
            if actual != expected {
                let official = cldr["reports"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|item| item["locale"] == report["locale"])
                    .and_then(|item| {
                        item["values"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .find(|item| item["bits"] == sample["bits"])
                    });
                // Chrome and pinned CLDR disagree for a few defaults. Accept a data
                // variation only when the independent official CLDR 49 oracle proves it.
                if official.is_some_and(|item| item["text"] == actual) {
                    data_differences += 1;
                } else {
                    failures.push(format!(
                        "{:?}/{value:?}: {actual:?} != {expected:?}",
                        locale.locales()
                    ));
                }
            }
            checked += 1;
        }
    }
    assert_eq!(checked, 13712);
    let expected_differences = source["reports"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|report| report["supported"] == true)
        .filter_map(|report| {
            cldr["reports"]
                .as_array()
                .unwrap()
                .iter()
                .find(|official| official["locale"] == report["locale"])
                .map(|official| (report, official))
        })
        .map(|(browser, official)| {
            browser["values"]
                .as_array()
                .unwrap()
                .iter()
                .zip(official["values"].as_array().unwrap())
                .filter(|(browser, official)| browser["text"] != official["text"])
                .count()
        })
        .sum::<usize>();
    assert_eq!(
        data_differences, expected_differences,
        "Every browser data variation must be independently proved by official CLDR"
    );
    assert!(
        failures.is_empty(),
        "{} differences; first: {:?}",
        failures.len(),
        &failures[..failures.len().min(64)]
    );
}

#[test]
fn native_locale_defaults_match_independent_official_cldr_49_patterns() {
    let source: serde_json::Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/number-defaults-cldr.json"
    ))
    .unwrap();
    let mut failures = Vec::new();
    for report in source["reports"].as_array().unwrap() {
        let locale = report["locale"].as_str().unwrap();
        let formatter = DefaultDecimalFormatter::new(&locale.into()).unwrap();
        for sample in report["values"].as_array().unwrap() {
            let value =
                f64::from_bits(u64::from_str_radix(sample["bits"].as_str().unwrap(), 16).unwrap());
            let actual = formatter.format(value).unwrap();
            if actual != sample["text"].as_str().unwrap() {
                failures.push(format!(
                    "{locale}/{value:?}: {actual:?} != {:?}",
                    sample["text"]
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} official CLDR differences: {:?}",
        failures.len(),
        &failures[..failures.len().min(32)]
    );
}

#[test]
fn decimal_defaults_preserve_local_digits_grouping_rounding_and_signed_zero() {
    for (locale, value, expected) in [
        ("en-US", 1234.5678, "1,234.568"),
        ("de-DE", 1234.5678, "1.234,568"),
        ("fr-FR", 1234.5, "1\u{202f}234,5"),
        ("hi-IN", 1234567.125, "12,34,567.125"),
        ("ar-EG", 20.125, "٢٠٫١٢٥"),
        ("en-US-u-nu-arab", 1234.5, "١٬٢٣٤٫٥"),
        ("en-US", -0.0, "-0"),
        ("en-US", 0.0, "0"),
        ("en-US", 1.2345, "1.235"),
        ("en-US", -1.2345, "-1.235"),
        ("en-US", 9.9995, "10"),
        ("en-US", f64::MAX, &f64::MAX.to_string()),
    ] {
        let formatter = DefaultDecimalFormatter::new(&locale.into()).unwrap();
        let actual = formatter.format(value).unwrap();
        if value == f64::MAX {
            assert_eq!(actual.replace(',', ""), expected);
        } else {
            assert_eq!(actual, expected, "{locale}/{value:?}");
        }
    }
}

#[test]
fn javascript_exponent_spellings_preserve_large_and_subnormal_finite_inputs() {
    let formatter = DefaultDecimalFormatter::new(&"en-US".into()).unwrap();
    for value in [1e21_f64, 1e300, f64::MAX] {
        assert_eq!(
            formatter.format(value).unwrap().replace(',', ""),
            value.to_string(),
            "finite {value:?} must not fail when its shortest form has e+"
        );
    }
    for value in [1e-7, f64::MIN_POSITIVE, f64::from_bits(1)] {
        assert_eq!(formatter.format(value).unwrap(), "0");
        assert_eq!(formatter.format(-value).unwrap(), "-0");
    }
}

#[test]
fn well_formed_unregistered_long_language_subtags_fall_back_after_validation() {
    for unknown in ["abcde-US", "abcdefgh"] {
        let locale = NumberLocale::new([unknown, "de-DE"]);
        assert_eq!(
            DefaultDecimalFormatter::new(&locale)
                .unwrap()
                .format(1234.5)
                .unwrap(),
            "1.234,5"
        );
    }
    assert!(DefaultDecimalFormatter::new(&NumberLocale::new(["en-US", "abcde_INVALID"])).is_err());
    assert_eq!(
        DefaultDecimalFormatter::new(&"en-t-abcde".into())
            .unwrap()
            .format(1234.5)
            .unwrap(),
        "1,234.5"
    );
}

#[test]
fn locale_lists_validate_every_tag_and_try_the_next_supported_language() {
    let locale = NumberLocale::new(["zz-ZZ", "de-DE"]);
    let formatter = DefaultDecimalFormatter::new(&locale).unwrap();
    assert_eq!(formatter.format(1234.5).unwrap(), "1.234,5");
    let english = NumberLocale::new(["en-US", "de-DE"]);
    assert_eq!(
        DefaultDecimalFormatter::new(&english)
            .unwrap()
            .format(1234.5)
            .unwrap(),
        "1,234.5"
    );
    assert!(DefaultDecimalFormatter::new(&NumberLocale::new(["en-US", "bad_locale"])).is_err());
    assert!(DefaultDecimalFormatter::new(&"".into()).is_err());
    assert!(DefaultDecimalFormatter::new(&"bad_locale".into()).is_err());
}

#[test]
fn nonfinite_numbers_are_rejected_without_changing_a_prepared_formatter() {
    let formatter = DefaultDecimalFormatter::new(&"en-US".into()).unwrap();
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(formatter.format(value).is_err());
    }
    assert_eq!(formatter.format(1.25).unwrap(), "1.25");
}
