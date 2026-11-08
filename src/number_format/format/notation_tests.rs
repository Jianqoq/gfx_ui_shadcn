use super::*;
use crate::number_format::*;
// Large fixtures stay external; their exact bytes and independent generators are checked below.
fn fixture(name: &str) -> serde_json::Value {
    serde_json::from_slice(
        &std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures")
                .join(name),
        )
        .unwrap(),
    )
    .unwrap()
}

#[test]
fn a_currency_name_prefix_does_not_move_the_numeric_sign_in_front_of_the_name() {
    let formatter = NumberFormatter::new(
        &NumberLocale::from("my"),
        &NumberFormatOptions {
            style: NumberStyle::Currency,
            currency: Some("USD".into()),
            currency_display: NumberCurrencyDisplay::Name,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(formatter.format(-12.5), "အမေရိကန် ဒေါ်လာ -၁၂.၅၀");
}

#[test]
fn notation_options_match_the_independent_decimal_and_cldr_matrix() {
    let browser: serde_json::Value = fixture("number-notation-browser.json");
    let independent: serde_json::Value = fixture("number-notation-cldr.json");
    let mut count = 0;
    let mut failures = Vec::new();
    let mut differences = 0;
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
            count += 1;
            differences += usize::from(expected != source);
            if input.is_null() {
                assert_eq!(expected, "");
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
    assert_eq!(count, 93408);
    assert!(
        failures.is_empty(),
        "{} independent mismatches; first {:?}",
        failures.len(),
        &failures[..failures.len().min(20)]
    );
    eprintln!(
        "notations: {count} independent values; {differences} browser differences remain open"
    );
}
#[test]
fn notation_oracles_and_official_patterns_keep_their_provenance() {
    use sha2::{Digest, Sha256};
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let sha = |p: &str| format!("{:x}", Sha256::digest(std::fs::read(root.join(p)).unwrap()));
    let browser: serde_json::Value = fixture("number-notation-browser.json");
    let independent: serde_json::Value = fixture("number-notation-cldr.json");
    for document in [&browser, &independent] {
        for (path, hash) in document["sources"].as_object().unwrap() {
            assert_eq!(sha(path), hash.as_str().unwrap(), "{path}");
        }
    }
    assert_eq!(
        sha("tests/fixtures/number-notation-browser.json"),
        independent["browser_sha256"]
    );
    let receipt: serde_json::Value =
        serde_json::from_str(include_str!("../../../upstream/cldr/notation-data.json")).unwrap();
    assert_eq!(sha(receipt["asset"].as_str().unwrap()), receipt["sha256"]);
    assert_eq!(
        sha(receipt["generator"].as_str().unwrap()),
        receipt["generator_sha256"]
    );
}
