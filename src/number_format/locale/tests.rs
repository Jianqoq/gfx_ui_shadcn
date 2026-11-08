use super::*;
use crate::number_format::{NumberFormatOptions, NumberFormatter};
const MODES: [NumberLocaleMatcher; 2] = [NumberLocaleMatcher::Lookup, NumberLocaleMatcher::BestFit];

#[test]
fn unsupported_script_resolves_to_the_available_prefix_before_the_next_preference() {
    // Root cause: data fallback and locale negotiation are different operations.
    // Keeping an unavailable script can select root data or skip an available language.
    for mode in MODES {
        for (first, second, expected) in [("sr-Arab", "fr-FR", "sr"), ("zh-Latn", "de-DE", "zh")] {
            assert_eq!(
                NumberLocale::new([first, second])
                    .resolve(mode)
                    .unwrap()
                    .to_string(),
                expected
            );
        }
    }
}
#[test]
fn matched_prefix_preserves_unicode_options_without_mutating_authored_requests() {
    let tag = "en-Latn-QQ-t-de-u-nu-arab-x-widget";
    let requests = NumberLocale::new([tag, "fr-FR"]);
    for mode in MODES {
        assert_eq!(
            requests.matched(mode).unwrap().unwrap().to_string(),
            "en-u-nu-arab"
        );
        assert_eq!(requests.locales(), &[tag, "fr-FR"]);
    }
}
#[test]
fn all_preferences_are_validated_before_any_prefix_is_selected() {
    for mode in MODES {
        assert!(
            NumberLocale::new(["en-US", "bad_locale"])
                .matched(mode)
                .is_err()
        );
        assert!(NumberLocale::from("").matched(mode).is_err());
        assert_eq!(
            NumberLocale::new(["abcde-US", "de-DE"])
                .matched(mode)
                .unwrap()
                .unwrap()
                .to_string(),
            "de-DE"
        );
    }
}
#[test]
fn undefined_language_and_an_empty_list_defer_to_the_runtime_default() {
    for mode in MODES {
        for locale in [
            NumberLocale::default(),
            NumberLocale::from("und"),
            NumberLocale::from("und-Arab"),
            NumberLocale::from("zz-ZZ"),
        ] {
            assert!(locale.matched(mode).unwrap().is_none());
        }
        assert_eq!(
            NumberLocale::new(["und", "fr-FR"])
                .matched(mode)
                .unwrap()
                .unwrap()
                .to_string(),
            "fr-FR"
        );
    }
}
#[test]
fn locale_negotiation_precedes_numeric_data_loading_and_numbering_system_resolution() {
    for locale_matcher in MODES {
        let options = NumberFormatOptions {
            locale_matcher,
            ..Default::default()
        };
        assert_eq!(
            NumberFormatter::new(&NumberLocale::new(["sr-Arab", "fr-FR"]), &options)
                .unwrap()
                .format(1234567.89),
            "1.234.567,89"
        );
        assert_eq!(
            NumberFormatter::new(&"en-QQ-u-nu-arab".into(), &options)
                .unwrap()
                .format(1234.5),
            "١٬٢٣٤٫٥"
        );
    }
}
#[test]
fn an_available_variant_is_selected_before_truncating_any_subtags() {
    for mode in MODES {
        assert_eq!(
            NumberLocale::from("ca-ES-valencia")
                .matched(mode)
                .unwrap()
                .unwrap()
                .to_string(),
            "ca-ES-valencia"
        );
    }
}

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
fn locale_matching_and_decimal_values_match_the_independent_full_catalog_matrix() {
    let browser = fixture("number-matching-browser.json");
    let independent = fixture("number-matching-cldr.json");
    let rows = browser["reports"].as_array().unwrap();
    let expected = independent["reports"].as_array().unwrap();
    assert_eq!(rows.len(), 1374);
    assert_eq!(rows.len(), expected.len());
    let mut values = 0;
    let mut differences = 0;
    let mut runtime_defaults = 0;
    let mut failures = Vec::new();
    for (row, wanted) in rows.iter().zip(expected) {
        let locale = if let Some(tag) = row["locale"].as_str() {
            NumberLocale::from(tag)
        } else {
            NumberLocale::new(
                row["locale"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_str().unwrap()),
            )
        };
        let locale_matcher = match row["options"]["localeMatcher"].as_str().unwrap() {
            "lookup" => NumberLocaleMatcher::Lookup,
            "best fit" => NumberLocaleMatcher::BestFit,
            _ => unreachable!(),
        };
        let selected = locale.matched(locale_matcher);
        if wanted.get("error").is_some() {
            assert!(selected.is_err(), "{row:?}");
            continue;
        }
        let selected = selected.unwrap().map(|l| l.to_string());
        assert_eq!(
            selected.as_deref(),
            wanted["matched_locale"].as_str(),
            "{row:?}"
        );
        if selected.is_none() {
            runtime_defaults += 1;
            continue;
        }
        let formatter = NumberFormatter::new(
            &locale,
            &NumberFormatOptions {
                locale_matcher,
                ..Default::default()
            },
        )
        .unwrap();
        for ((input, expected), source) in browser["input_bits"]
            .as_array()
            .unwrap()
            .iter()
            .zip(wanted["values"].as_array().unwrap())
            .zip(row["values"].as_array().unwrap())
        {
            values += 1;
            differences += usize::from(expected != source);
            let actual = if input.is_null() {
                String::new()
            } else {
                let bits = u64::from_str_radix(input.as_str().unwrap(), 16).unwrap();
                formatter.format(f64::from_bits(bits))
            };
            if expected.as_str() != Some(actual.as_str()) {
                failures.push(format!(
                    "{:?}/{:?}: {actual:?} != {expected:?}",
                    row["locale"], input
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} mismatches: {:?}",
        failures.len(),
        &failures[..failures.len().min(15)]
    );
    assert_eq!(values, 6780);
    assert_eq!(runtime_defaults, 12);
    assert_eq!(differences, 874);
    assert_eq!(independent["values"], values);
    assert_eq!(independent["browser_differences"], differences);
}
#[test]
fn locale_matching_oracles_and_the_target_policy_keep_their_frozen_provenance() {
    use sha2::{Digest, Sha256};
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let sha = |p: &str| format!("{:x}", Sha256::digest(std::fs::read(root.join(p)).unwrap()));
    let browser = fixture("number-matching-browser.json");
    let independent = fixture("number-matching-cldr.json");
    for oracle in [&browser, &independent] {
        for (path, digest) in oracle["sources"].as_object().unwrap() {
            assert_eq!(sha(path), digest.as_str().unwrap(), "{path}");
        }
    }
    assert_eq!(
        sha("tests/fixtures/number-matching-browser.json"),
        independent["browser_sha256"]
    );
    let catalog: Vec<_> = browser["catalog"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s.as_str().unwrap())
        .collect();
    assert_eq!(catalog, super::super::data::AVAILABLE_LOCALES);
    let available: Vec<_> = independent["available_locales"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s.as_str().unwrap())
        .collect();
    let mut native: Vec<_> = super::super::data::AVAILABLE_LOCALES
        .iter()
        .chain(super::super::locale_data::INHERITED_LOCALES)
        .copied()
        .collect();
    native.sort_unstable();
    assert_eq!(available, native);
    assert_eq!(available.len(), 975);
    let policy = &browser["policy_reference"];
    for row in policy["standard"].as_array().unwrap() {
        assert_eq!(row[0], row[1]);
    }
    assert_eq!(policy["standard"][0][1], "az");
    assert_eq!(policy["with_experimental_distance_flag"][0][1], "fr-FR");
}
#[test]
fn default_content_and_scriptless_aliases_remain_available_before_prefix_truncation() {
    // Numeric JSON omits inherited default-content locales. That storage deduplication
    // must not discard their regions or the script selected by those regions.
    for mode in MODES {
        for tag in ["en-US", "fr-FR", "zh-TW", "zh-Hant-TW"] {
            assert_eq!(
                NumberLocale::from(tag)
                    .matched(mode)
                    .unwrap()
                    .unwrap()
                    .to_string(),
                tag
            );
        }
        assert_eq!(
            NumberFormatter::new(
                &"zh-TW-u-nu-arab".into(),
                &NumberFormatOptions {
                    locale_matcher: mode,
                    ..Default::default()
                }
            )
            .unwrap()
            .format(-1234.5),
            "-١٬٢٣٤٫٥"
        );
    }
}
