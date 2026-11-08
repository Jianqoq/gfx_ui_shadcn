//! Differential options are captured from the unmodified pinned browser helper.
use super::*;
use crate::number_format::*;
pub(super) fn options(value: &serde_json::Value) -> NumberFormatOptions {
    let mut result = NumberFormatOptions::default();
    for (key, value) in value.as_object().unwrap() {
        match key.as_str() {
            "localeMatcher" => {
                result.locale_matcher = match value.as_str().unwrap() {
                    "lookup" => NumberLocaleMatcher::Lookup,
                    "best fit" => NumberLocaleMatcher::BestFit,
                    _ => panic!("locale matcher"),
                }
            }
            "style" => {
                result.style = match value.as_str().unwrap() {
                    "decimal" => NumberStyle::Decimal,
                    "percent" => NumberStyle::Percent,
                    "currency" => NumberStyle::Currency,
                    "unit" => NumberStyle::Unit,
                    _ => panic!("unimplemented style in oracle"),
                }
            }
            "notation" => {
                result.notation = match value.as_str().unwrap() {
                    "standard" => NumberNotation::Standard,
                    "scientific" => NumberNotation::Scientific,
                    "engineering" => NumberNotation::Engineering,
                    "compact" => NumberNotation::Compact,
                    _ => panic!("notation"),
                }
            }
            "compactDisplay" => {
                result.compact_display = match value.as_str().unwrap() {
                    "short" => NumberCompactDisplay::Short,
                    "long" => NumberCompactDisplay::Long,
                    _ => panic!("compact display"),
                }
            }
            "currency" => result.currency = Some(value.as_str().unwrap().into()),
            "unit" => result.unit = Some(value.as_str().unwrap().into()),
            "unitDisplay" => {
                result.unit_display = match value.as_str().unwrap() {
                    "short" => NumberUnitDisplay::Short,
                    "narrow" => NumberUnitDisplay::Narrow,
                    "long" => NumberUnitDisplay::Long,
                    _ => panic!("unit display"),
                }
            }
            "currencyDisplay" => {
                result.currency_display = match value.as_str().unwrap() {
                    "symbol" => NumberCurrencyDisplay::Symbol,
                    "narrowSymbol" => NumberCurrencyDisplay::NarrowSymbol,
                    "code" => NumberCurrencyDisplay::Code,
                    "name" => NumberCurrencyDisplay::Name,
                    _ => panic!("currency display"),
                }
            }
            "currencySign" => {
                result.currency_sign = match value.as_str().unwrap() {
                    "standard" => NumberCurrencySign::Standard,
                    "accounting" => NumberCurrencySign::Accounting,
                    _ => panic!("currency sign"),
                }
            }
            "numberingSystem" => result.numbering_system = Some(value.as_str().unwrap().into()),
            "useGrouping" => {
                result.use_grouping = if value == false {
                    NumberGrouping::Never
                } else {
                    match value.as_str().unwrap() {
                        "auto" => NumberGrouping::Auto,
                        "always" => NumberGrouping::Always,
                        "min2" => NumberGrouping::Min2,
                        _ => panic!("grouping"),
                    }
                }
            }
            "signDisplay" => {
                result.sign_display = match value.as_str().unwrap() {
                    "auto" => NumberSignDisplay::Auto,
                    "always" => NumberSignDisplay::Always,
                    "never" => NumberSignDisplay::Never,
                    "exceptZero" => NumberSignDisplay::ExceptZero,
                    "negative" => NumberSignDisplay::Negative,
                    _ => panic!("sign"),
                }
            }
            "minimumIntegerDigits" => {
                result.minimum_integer_digits = value.as_u64().unwrap().try_into().unwrap()
            }
            "minimumFractionDigits" => {
                result.minimum_fraction_digits = Some(value.as_u64().unwrap().try_into().unwrap())
            }
            "maximumFractionDigits" => {
                result.maximum_fraction_digits = Some(value.as_u64().unwrap().try_into().unwrap())
            }
            "minimumSignificantDigits" => {
                result.minimum_significant_digits =
                    Some(value.as_u64().unwrap().try_into().unwrap())
            }
            "maximumSignificantDigits" => {
                result.maximum_significant_digits =
                    Some(value.as_u64().unwrap().try_into().unwrap())
            }
            "roundingIncrement" => {
                result.rounding_increment = value.as_u64().unwrap().try_into().unwrap()
            }
            "roundingMode" => {
                result.rounding_mode = match value.as_str().unwrap() {
                    "ceil" => NumberRoundingMode::Ceil,
                    "floor" => NumberRoundingMode::Floor,
                    "expand" => NumberRoundingMode::Expand,
                    "trunc" => NumberRoundingMode::Trunc,
                    "halfCeil" => NumberRoundingMode::HalfCeil,
                    "halfFloor" => NumberRoundingMode::HalfFloor,
                    "halfExpand" => NumberRoundingMode::HalfExpand,
                    "halfTrunc" => NumberRoundingMode::HalfTrunc,
                    "halfEven" => NumberRoundingMode::HalfEven,
                    _ => panic!("rounding mode"),
                }
            }
            "roundingPriority" => {
                result.rounding_priority = match value.as_str().unwrap() {
                    "auto" => NumberRoundingPriority::Auto,
                    "morePrecision" => NumberRoundingPriority::MorePrecision,
                    "lessPrecision" => NumberRoundingPriority::LessPrecision,
                    _ => panic!("priority"),
                }
            }
            "trailingZeroDisplay" => {
                result.trailing_zero_display = match value.as_str().unwrap() {
                    "auto" => NumberTrailingZeroDisplay::Auto,
                    "stripIfInteger" => NumberTrailingZeroDisplay::StripIfInteger,
                    _ => panic!("trailing"),
                }
            }
            _ => panic!("unknown source option {key}"),
        }
    }
    result
}
#[test]
fn explicit_number_options_match_independent_standard_and_official_cldr_values() {
    let source: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/number-options-browser.json"
    ))
    .unwrap();
    let independent: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/number-options-cldr.json"
    ))
    .unwrap();
    let inputs = source["input_bits"].as_array().unwrap();
    let mut failures = Vec::new();
    let mut checked = 0;
    let mut browser_differences = 0;
    let mut proved_differences = 0;
    for (row, oracle) in source["reports"]
        .as_array()
        .unwrap()
        .iter()
        .zip(independent["reports"].as_array().unwrap())
    {
        let formatter = NumberFormatter::new(
            &row["locale"].as_str().unwrap().into(),
            &options(&row["options"]),
        );
        for ((input, browser), expected) in inputs
            .iter()
            .zip(row["values"].as_array().unwrap())
            .zip(oracle["values"].as_array().unwrap())
        {
            checked += 1;
            if input.is_null() {
                assert_eq!(browser, "");
                assert_eq!(expected, "");
                continue;
            }
            if expected.is_object() {
                assert_eq!(browser, expected);
                assert!(formatter.is_err(), "{row:?}");
                continue;
            }
            let value = f64::from_bits(u64::from_str_radix(input.as_str().unwrap(), 16).unwrap());
            let actual = formatter.as_ref().map(|f| f.format(value));
            proved_differences += usize::from(browser != expected);
            browser_differences +=
                usize::from(actual.as_ref().ok().map(String::as_str) != browser.as_str());
            if actual.as_ref().ok().map(String::as_str) != expected.as_str() {
                failures.push(format!(
                    "{} {:?}/{value:?}: {actual:?} != {expected:?}",
                    row["locale"], row["options"]
                ));
            }
        }
    }
    assert_eq!(checked, 87_030);
    assert_eq!(browser_differences, proved_differences);
    assert!(
        failures.is_empty(),
        "{} independent differences; first: {:?}",
        failures.len(),
        &failures[..failures.len().min(12)]
    );
}
#[test]
fn explicit_number_options_oracle_keeps_the_official_helper_and_capture_pinned() {
    use sha2::{Digest, Sha256};
    let source: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/number-options-browser.json"
    ))
    .unwrap();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for (path, expected) in source["sources"].as_object().unwrap() {
        assert_eq!(
            format!(
                "{:x}",
                Sha256::digest(std::fs::read(root.join(path)).unwrap())
            ),
            expected.as_str().unwrap(),
            "{path}"
        );
    }

    let independent: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/number-options-cldr.json"
    ))
    .unwrap();
    for (key, path) in [
        ("generator_sha256", "tools/generate_cldr_number_options.py"),
        ("loader_sha256", "tools/cldr_oracle.py"),
        (
            "browser_sha256",
            "tests/fixtures/number-options-browser.json",
        ),
    ] {
        assert_eq!(
            format!(
                "{:x}",
                Sha256::digest(std::fs::read(root.join(path)).unwrap())
            ),
            independent[key].as_str().unwrap(),
            "{path}"
        );
    }
    // ToString(-0) drops the sign. The oracle input must retain the mathematical negative zero.
    for (bits, text) in source["input_bits"]
        .as_array()
        .unwrap()
        .iter()
        .zip(source["input_decimal"].as_array().unwrap())
    {
        if let Some(bits) = bits.as_str() {
            let value = f64::from_bits(u64::from_str_radix(bits, 16).unwrap());
            if value == 0. && value.is_sign_negative() {
                assert_eq!(text, "-0");
            }
        }
    }
}

#[test]
fn currency_options_match_independent_decimal_and_cldr_data() {
    let browser: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/number-currency-browser.json"
    ))
    .unwrap();
    let independent: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/number-currency-cldr.json"
    ))
    .unwrap();
    let mut failures = Vec::new();
    let mut differences = 0;
    let mut native_differences = 0;
    let mut checked = 0;
    for (row, expected) in browser["reports"]
        .as_array()
        .unwrap()
        .iter()
        .zip(independent["reports"].as_array().unwrap())
    {
        let formatter = NumberFormatter::new(
            &row["locale"].as_str().unwrap().into(),
            &options(&row["options"]),
        );
        for ((input, expected), source) in browser["input_bits"]
            .as_array()
            .unwrap()
            .iter()
            .zip(expected["values"].as_array().unwrap())
            .zip(row["values"].as_array().unwrap())
        {
            checked += 1;
            differences += usize::from(expected != source);
            if input.is_null() {
                assert_eq!(expected, "");
                assert_eq!(source, "");
                continue;
            }
            if expected.is_object() {
                assert_eq!(expected, source);
                assert!(formatter.is_err(), "{row:?}");
                continue;
            }
            let value = f64::from_bits(u64::from_str_radix(input.as_str().unwrap(), 16).unwrap());
            let actual = formatter.as_ref().map(|formatter| formatter.format(value));
            native_differences +=
                usize::from(actual.as_ref().ok().map(String::as_str) != source.as_str());
            if actual.as_ref().ok().map(String::as_str) != expected.as_str() {
                failures.push(format!(
                    "{} {:?}/{value:?}: {actual:?} != {expected:?}",
                    row["locale"], row["options"]
                ));
            }
        }
    }
    assert_eq!(checked, 91_908);
    assert!(
        failures.is_empty(),
        "{} independent differences; first: {:?}",
        failures.len(),
        &failures[..failures.len().min(20)]
    );
    assert_eq!(native_differences, differences);
}

#[test]
fn currency_oracles_and_official_data_keep_their_frozen_provenance() {
    use sha2::{Digest, Sha256};
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let browser: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/number-currency-browser.json"
    ))
    .unwrap();
    for (path, expected) in browser["sources"].as_object().unwrap() {
        assert_eq!(
            format!(
                "{:x}",
                Sha256::digest(std::fs::read(root.join(path)).unwrap())
            ),
            expected.as_str().unwrap(),
            "{path}"
        );
    }
    let independent: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/number-currency-cldr.json"
    ))
    .unwrap();
    for (key, path) in [
        (
            "browser_sha256",
            "tests/fixtures/number-currency-browser.json",
        ),
        ("generator_sha256", "tools/generate_cldr_currency.py"),
        ("plural_helper_sha256", "tools/cldr_plurals.py"),
        ("loader_sha256", "tools/cldr_oracle.py"),
        ("numeric_sha256", "tools/generate_cldr_number_options.py"),
    ] {
        assert_eq!(
            format!(
                "{:x}",
                Sha256::digest(std::fs::read(root.join(path)).unwrap())
            ),
            independent[key].as_str().unwrap(),
            "{path}"
        );
    }
    let receipt: serde_json::Value =
        serde_json::from_str(include_str!("../../../upstream/cldr/currency-data.json")).unwrap();
    let bytes = include_bytes!("../../../assets/number-currency.postcard");
    assert_eq!(bytes.len(), receipt["bytes"].as_u64().unwrap() as usize);
    assert_eq!(
        format!("{:x}", Sha256::digest(bytes)),
        receipt["sha256"].as_str().unwrap()
    );
    assert_eq!(receipt["official_datagen"], "icu4x-datagen 2.4.0");
    assert_eq!(receipt["icu_experimental"], "0.7.0");
    assert_eq!(receipt["attribute_filters"], serde_json::json!([]));
}
