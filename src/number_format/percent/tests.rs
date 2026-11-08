use super::*;
use std::collections::HashMap;
fn locale(value: &serde_json::Value) -> NumberLocale {
    if let Some(tag) = value.as_str() {
        tag.into()
    } else {
        NumberLocale::new(
            value
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap()),
        )
    }
}
fn source() -> serde_json::Value {
    serde_json::from_str(include_str!(
        "../../../tests/fixtures/progress-locale-browser.json"
    ))
    .unwrap()
}
fn official() -> serde_json::Value {
    serde_json::from_str(include_str!(
        "../../../tests/fixtures/progress-locale-cldr.json"
    ))
    .unwrap()
}
#[test]
fn default_percent_matches_the_unmodified_official_helper() {
    let source = source();
    let official = official();
    let rows: HashMap<_, _> = official["reports"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (r["locale"].as_str().unwrap(), r))
        .collect();
    let mut failures = Vec::new();
    let mut checked = 0;
    let mut data_differences = 0;
    let mut expected_differences = 0;
    for report in source["reports"].as_array().unwrap() {
        let formatter = DefaultPercentFormatter::new(&locale(&report["locale"]));
        let independent = report["locale"].as_str().and_then(|tag| rows.get(tag));
        for sample in report["values"].as_array().unwrap() {
            if sample["bits"].is_null() {
                assert_eq!(sample["text"], "");
                continue;
            }
            if sample.get("error").is_some() {
                assert!(formatter.is_err(), "{:?}", report["locale"]);
                continue;
            }
            let formatter = formatter.as_ref().unwrap();
            let value =
                f64::from_bits(u64::from_str_radix(sample["bits"].as_str().unwrap(), 16).unwrap());
            let actual = formatter.format(value / 100.);
            if report["supported"] == false {
                continue;
            }
            checked += 1;
            let cldr = independent.and_then(|row| {
                row["values"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|v| v["bits"] == sample["bits"])
            });
            if cldr.is_some_and(|v| v["text"] != sample["text"]) {
                expected_differences += 1;
            }
            if actual != sample["text"].as_str().unwrap() {
                // Locale data versions legitimately differ. Every difference must exactly equal
                // the independent raw-CLDR result; never patch a locale to copy browser samples.
                if cldr.is_some_and(|v| v["text"] == actual) {
                    data_differences += 1;
                } else {
                    failures.push(format!(
                        "{:?}/{value:?}: {actual:?} != {:?}",
                        report["locale"], sample["text"]
                    ));
                }
            }
        }
    }
    assert!(checked > 30_000);
    assert_eq!(data_differences, expected_differences);
    assert!(
        failures.is_empty(),
        "{} differences; first: {:?}",
        failures.len(),
        &failures[..failures.len().min(40)]
    );
}
#[test]
fn default_percent_matches_every_independent_official_cldr_expectation() {
    let source = official();
    let mut checked = 0;
    let mut failures = Vec::new();
    for row in source["reports"].as_array().unwrap() {
        let formatter = DefaultPercentFormatter::new(&locale(&row["locale"])).unwrap();
        for sample in row["values"].as_array().unwrap() {
            let actual = if sample["bits"].is_null() {
                String::new()
            } else {
                let value = f64::from_bits(
                    u64::from_str_radix(sample["bits"].as_str().unwrap(), 16).unwrap(),
                );
                formatter.format(value / 100.)
            };
            checked += 1;
            if actual != sample["text"].as_str().unwrap() {
                failures.push(format!(
                    "{:?}/{:?}: {actual:?} != {:?}",
                    row["locale"], sample["bits"], sample["text"]
                ));
            }
        }
    }
    assert_eq!(checked, 47_863);
    assert!(
        failures.is_empty(),
        "{} CLDR differences; first: {:?}",
        failures.len(),
        &failures[..failures.len().min(32)]
    );
}
#[test]
fn default_percent_keeps_affix_signs_grouping_and_nonfinite_values() {
    for (tag, value, expected) in [
        ("en-US", 1234567.5, "1,234,568%"),
        ("de-DE", 1234.5, "1.235\u{a0}%"),
        ("tr", -1234.5, "-%1.235"),
        ("tr", -0., "-%0"),
        ("en-US", -0., "-0%"),
        ("hi-IN", 1234567.5, "12,34,568%"),
        ("en-US", f64::INFINITY, "∞%"),
        ("en-US", f64::NAN, "NaN%"),
    ] {
        assert_eq!(
            DefaultPercentFormatter::new(&tag.into())
                .unwrap()
                .format(value / 100.),
            expected,
            "{tag}/{value:?}"
        );
    }
}
#[test]
fn percent_oracles_and_generated_policies_keep_their_pinned_inputs() {
    use sha2::{Digest, Sha256};
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let browser = source();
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
    let metadata: serde_json::Value =
        serde_json::from_str(include_str!("../../../upstream/cldr/percent-manifest.json")).unwrap();
    for (key, path) in [
        ("subset_sha256", "upstream/cldr/percent-policies.json"),
        ("generator_sha256", "tools/generate_percent_data.py"),
        ("generated_sha256", "src/number_format/percent_data.rs"),
    ] {
        assert_eq!(
            format!(
                "{:x}",
                Sha256::digest(std::fs::read(root.join(path)).unwrap())
            ),
            metadata[key].as_str().unwrap(),
            "{path}"
        );
    }
}
