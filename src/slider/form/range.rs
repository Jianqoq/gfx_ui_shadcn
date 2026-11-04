//! Nested HTML range inputs sanitize submission independently of the Slider's raw value.
use super::decimal::Decimal;
use crate::slider::SliderScale;
use std::cmp::Ordering::{Greater, Less};
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Projection {
    pub value: String,
    pub underflow: bool,
    pub overflow: bool,
    pub mismatch: bool,
}
pub(super) fn project(value: Option<f64>, scale: SliderScale) -> Projection {
    let min = Decimal::number(scale.min);
    let max = Decimal::number(scale.max);
    let step = Decimal::number(scale.step);
    let value = value.map_or_else(
        || min.add(max.sub(min).div(Decimal::number(2.))),
        Decimal::number,
    );
    let clamped = if value.cmp(min) == Less {
        min
    } else if value.cmp(max) == Greater {
        max
    } else {
        value
    };
    let rounded = min.add(clamped.sub(min).div(step).round().mul(step));
    let aligned = if rounded.cmp(max) == Greater {
        rounded.sub(step)
    } else if rounded.cmp(min) == Less {
        rounded.add(step)
    } else {
        rounded
    };
    let value = if aligned.cmp(min) == Less || aligned.cmp(max) == Greater {
        clamped
    } else {
        aligned
    }
    .serialize();
    // Constraints inspect the serialized input again, not its pre-serialization coefficient.
    let parsed = Decimal::parse(&value);
    let offset = parsed.sub(min).abs();
    let remainder = offset.sub(step.mul(offset.div(step).round())).abs();
    let error = step.div(Decimal::number(16_777_216.));
    let mismatch = offset
        .div(Decimal::number(9_007_199_254_740_992.))
        .cmp(step)
        != Greater
        && error.cmp(remainder) == Less
        && remainder.cmp(step.sub(error)) == Less;
    Projection {
        value,
        underflow: parsed.cmp(min) == Less,
        overflow: parsed.cmp(max) == Greater,
        mismatch,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn range_submission_matches_2052_independent_browser_projections() {
        let oracle: serde_json::Value = serde_json::from_str(include_str!(
            "../../../tests/fixtures/slider-range-browser.json"
        ))
        .unwrap();
        let mut differences = Vec::new();
        use sha2::{Digest, Sha256};
        for (path, hash) in oracle["sources"].as_object().unwrap() {
            let bytes =
                std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap();
            assert_eq!(
                format!("{:x}", Sha256::digest(bytes)),
                hash.as_str().unwrap(),
                "{path}"
            );
        }
        let cases = oracle["cases"].as_array().unwrap();
        assert_eq!(cases.len(), 2052);
        for (i, case) in cases.iter().enumerate() {
            let n = |key: &str| case[key].as_f64().unwrap();
            let actual = project(
                Some(n("value")),
                SliderScale {
                    min: n("min"),
                    max: n("max"),
                    step: n("step"),
                    ..SliderScale::default()
                },
            );
            let expected = Projection {
                value: case["result"].as_str().unwrap().into(),
                underflow: case["underflow"].as_bool().unwrap(),
                overflow: case["overflow"].as_bool().unwrap(),
                mismatch: case["mismatch"].as_bool().unwrap(),
            };
            if actual != expected {
                differences.push(format!("{i}: {actual:?} vs {expected:?}"));
            }
        }
        assert!(
            differences.is_empty(),
            "{} differences: {}",
            differences.len(),
            differences.join("\n")
        );
    }
}
