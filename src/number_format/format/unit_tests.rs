//! Each expected string comes from raw CLDR + Python Decimal; browser differences stay explicit.
use super::*;
#[test]
fn unit_options_match_the_independent_cldr_and_decimal_matrix() {
    let browser: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/number-unit-browser.json"
    ))
    .unwrap();
    let independent: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/number-unit-cldr.json"
    ))
    .unwrap();
    let mut checked = 0;
    let mut differences = 0;
    let mut failures = Vec::new();
    for (row, expected) in browser["reports"]
        .as_array()
        .unwrap()
        .iter()
        .zip(independent["reports"].as_array().unwrap())
    {
        let formatter = NumberFormatter::new(
            &NumberLocale::from(row["locale"].as_str().unwrap()),
            &super::tests::options(&row["options"]),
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
            let actual = formatter.as_ref().map(|f| f.format(value));
            if actual.as_ref().ok().map(String::as_str) != expected.as_str() {
                failures.push(format!(
                    "{} {:?}/{value:?}: {actual:?} != {expected:?}",
                    row["locale"], row["options"]
                ));
            }
        }
    }
    assert_eq!(checked, 84_900);
    assert!(
        failures.is_empty(),
        "{} independent mismatches; first {:?}",
        failures.len(),
        &failures[..failures.len().min(12)]
    );
    eprintln!(
        "units: {checked} independently checked values; {differences} browser differences retained"
    );
}
#[test]
fn unit_oracles_and_plural_data_keep_their_frozen_provenance() {
    use sha2::{Digest, Sha256};
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let sha = |path: &str| {
        format!(
            "{:x}",
            Sha256::digest(std::fs::read(root.join(path)).unwrap())
        )
    };
    let browser: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/number-unit-browser.json"
    ))
    .unwrap();
    for (path, expected) in browser["sources"].as_object().unwrap() {
        assert_eq!(sha(path), expected.as_str().unwrap(), "{path}");
    }
    let independent: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/number-unit-cldr.json"
    ))
    .unwrap();
    for (key, path) in [
        ("browser_sha256", "tests/fixtures/number-unit-browser.json"),
        ("generator_sha256", "tools/generate_cldr_units.py"),
        ("plural_helper_sha256", "tools/cldr_plurals.py"),
        ("loader_sha256", "tools/cldr_oracle.py"),
        ("numeric_sha256", "tools/generate_cldr_number_options.py"),
        ("plural_sha256", "tools/generate_cldr_currency.py"),
    ] {
        assert_eq!(sha(path), independent[key].as_str().unwrap());
    }
    let receipt: serde_json::Value =
        serde_json::from_str(include_str!("../../../upstream/cldr/plural-data.json")).unwrap();
    assert_eq!(sha(receipt["asset"].as_str().unwrap()), receipt["sha256"]);
    assert_eq!(receipt["markers"], serde_json::json!(["PluralsCardinalV1"]));
}
