use super::*;
use serde_json::Value;

#[test]
fn clamp_preserves_javascript_nan_propagation_and_infinite_intermediates() {
    for (value, min, max) in [
        (f64::NAN, 0., 100.),
        (0., f64::NAN, 100.),
        (0., 0., f64::NAN),
    ] {
        assert!(
            clamp(value, min, max).is_nan(),
            "ECMAScript min/max propagate NaN"
        );
    }
    assert_eq!(clamp(f64::INFINITY, 0., 100.), 100.);
    assert_eq!(clamp(f64::NEG_INFINITY, 0., 100.), 0.);
    assert_eq!(
        clamp(1., 2., 0.),
        2.,
        "the source clamps maximum first, minimum last"
    );
}

fn fixture() -> Value {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/slider-math.json"
    )))
    .unwrap()
}
fn number(v: &Value) -> f64 {
    v.as_f64().unwrap()
}
fn values(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(number).collect()
}
fn scale(v: &Value) -> SliderScale {
    SliderScale {
        min: number(&v["min"]),
        max: number(&v["max"]),
        step: number(&v["step"]),
        min_steps_between_values: number(&v["minStepsBetweenValues"]),
        ..Default::default()
    }
}
fn value(v: &Value) -> SliderValue {
    if v.is_array() {
        SliderValue::Array(values(v))
    } else {
        SliderValue::Scalar(number(v))
    }
}
fn exact(actual: anyhow::Result<f64>, expected: &Value, case: &Value) {
    if expected.get("error").is_some() {
        assert!(actual.is_err(), "{case}");
        return;
    }
    let actual = actual.unwrap();
    assert_eq!(actual, number(&expected["value"]), "{case}");
    assert_eq!(
        actual == 0. && actual.is_sign_negative(),
        expected["negativeZero"].as_bool().unwrap(),
        "negative zero: {case}"
    );
}
#[test]
fn official_decimal_and_step_rounding_match_exact_ieee_results() {
    let f = fixture();
    for c in f["fixed"].as_array().unwrap() {
        exact(
            fixed_number(
                number(&c["value"]),
                c["precision"].as_u64().unwrap() as usize,
            ),
            &c["result"],
            c,
        );
    }
    for c in f["rounded"].as_array().unwrap() {
        assert_eq!(
            decimal_precision(number(&c["min"])).max(decimal_precision(number(&c["step"]))),
            c["precision"].as_u64().unwrap() as usize,
            "{c}"
        );
        exact(
            round_to_step(number(&c["value"]), number(&c["step"]), number(&c["min"])),
            &c["result"],
            c,
        );
    }
}
#[test]
fn all_official_collision_modes_preserve_current_and_press_baseline_semantics() {
    let f = fixture();
    for c in f["collision"].as_array().unwrap() {
        let a = &c["args"];
        let original = values(&a["values"]);
        let current = a.get("currentValues").map(values);
        let initial = a.get("initialValues").map(values);
        let r = scale(a)
            .collision(SliderCollision {
                values: &original,
                current_values: current.as_deref(),
                initial_values: initial.as_deref(),
                pressed_index: a["pressedIndex"].as_u64().unwrap() as usize,
                next_value: number(&a["nextValue"]),
                behavior: match a["behavior"].as_str().unwrap() {
                    "push" => SliderCollisionBehavior::Push,
                    "swap" => SliderCollisionBehavior::Swap,
                    _ => SliderCollisionBehavior::None,
                },
            })
            .unwrap();
        let expected = &c["result"];
        assert_eq!(r.value, value(&expected["value"]), "{c}");
        assert_eq!(
            r.thumb_index,
            expected["thumbIndex"].as_u64().unwrap() as usize,
            "{c}"
        );
        assert_eq!(r.did_swap, expected["didSwap"].as_bool().unwrap(), "{c}");
    }
}
#[test]
fn official_input_projection_and_distance_veto_are_distinct_from_pointer_collisions() {
    let f = fixture();
    for c in f["input"].as_array().unwrap() {
        let domain = scale(&c["domain"]);
        let v = values(&c["values"]);
        let result = domain
            .input_value(
                number(&c["nextValue"]),
                c["index"].as_u64().unwrap() as usize,
                c["range"].as_bool().unwrap(),
                &v,
            )
            .unwrap();
        assert_eq!(result, value(&c["result"]), "{c}");
        assert_eq!(
            domain.valid_distance(&result),
            c["valid"].as_bool().unwrap(),
            "{c}"
        );
    }
}
#[test]
fn source_hashes_are_checked_for_the_numeric_oracle() {
    use sha2::{Digest, Sha256};
    let f = fixture();
    for (relative, expected) in f["sources"].as_object().unwrap() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
        assert_eq!(
            format!("{:x}", Sha256::digest(std::fs::read(path).unwrap())),
            expected.as_str().unwrap(),
            "{relative}"
        );
    }
}
#[test]
fn keyboard_direction_distance_and_off_grid_values_have_native_error_boundaries() {
    let s = SliderScale {
        min: 3.,
        max: 101.,
        step: 7.,
        large_step: 15.,
        ..Default::default()
    };
    assert_eq!(
        s.keyboard(
            &SliderValue::Scalar(18.),
            0,
            SliderKey::Right,
            Direction::Ltr,
            false
        )
        .unwrap(),
        Some(SliderValue::Scalar(24.))
    );
    assert_eq!(
        s.keyboard(
            &SliderValue::Scalar(18.),
            0,
            SliderKey::Right,
            Direction::Rtl,
            false
        )
        .unwrap(),
        Some(SliderValue::Scalar(10.))
    );
    assert_eq!(
        s.keyboard(
            &SliderValue::Scalar(18.),
            0,
            SliderKey::Up,
            Direction::Ltr,
            true
        )
        .unwrap(),
        Some(SliderValue::Scalar(32.))
    );
    let s = SliderScale {
        step: 5.,
        min_steps_between_values: 2.,
        ..Default::default()
    };
    assert_eq!(
        s.keyboard(
            &SliderValue::Array(vec![20., 30.]),
            0,
            SliderKey::Up,
            Direction::Ltr,
            false
        )
        .unwrap(),
        None
    );
    assert!(
        s.keyboard(
            &SliderValue::Array(vec![]),
            0,
            SliderKey::Up,
            Direction::Ltr,
            false
        )
        .is_err()
    );
    assert!(
        SliderScale {
            step: 0.,
            ..Default::default()
        }
        .validate()
        .is_err()
    );
    assert!(SliderValue::Array(vec![f64::NAN]).values(s).is_err());
}

#[test]
fn oracle_json_numbers_keep_the_authored_f64_bit_pattern() {
    let decoded: f64 = serde_json::from_str("1e-30").unwrap();
    assert_eq!(
        decoded.to_bits(),
        1e-30f64.to_bits(),
        "A differential oracle must not change its input before calling the native algorithm"
    );
}

#[test]
fn keyboard_increment_precision_uses_the_rounded_current_value() {
    let scale = SliderScale {
        min: 0.,
        max: 1.,
        step: 0.1,
        ..Default::default()
    };
    assert_eq!(
        scale
            .keyboard(
                &SliderValue::Scalar(0.20000000000000004),
                0,
                SliderKey::Right,
                Direction::Ltr,
                false
            )
            .unwrap(),
        Some(SliderValue::Scalar(0.3))
    );
}

#[test]
fn source_keyboard_increment_helper_matches_before_native_input_projection() {
    let f = fixture();
    for c in f["keyIncrements"].as_array().unwrap() {
        let mut domain = scale(&c["domain"]);
        domain.large_step = number(&c["increment"]);
        let key = if c["direction"] == 1 {
            SliderKey::Up
        } else {
            SliderKey::Down
        };
        let actual = domain
            .keyboard(
                &SliderValue::Array(vec![number(&c["current"])]),
                0,
                key,
                Direction::Ltr,
                true,
            )
            .unwrap()
            .unwrap();
        assert_eq!(
            actual,
            SliderValue::Array(vec![number(&c["result"]["value"])]),
            "{c}"
        );
    }
}

#[test]
fn keyboard_intermediate_overflow_still_clamps_to_the_finite_domain() {
    let scale = SliderScale {
        min: 0.,
        max: 1e300,
        step: 1e-100,
        ..Default::default()
    };
    assert_eq!(
        scale
            .keyboard(
                &SliderValue::Array(vec![1e299]),
                0,
                SliderKey::Up,
                Direction::Ltr,
                false
            )
            .unwrap(),
        Some(SliderValue::Array(vec![1e300]))
    );
}
