//! Browser fixtures encode single thumbs as numbers and multiple thumbs as arrays.
use super::{SliderChangeReason, SliderValue};
use serde_json::{Value, json};

pub fn value(v: &Value) -> SliderValue {
    if let Some(values) = v.as_array() {
        SliderValue::Array(values.iter().map(|n| n.as_f64().unwrap()).collect())
    } else {
        SliderValue::Scalar(v.as_f64().unwrap())
    }
}

pub fn json_value(v: &SliderValue) -> Value {
    match v {
        SliderValue::Scalar(n) => json!(n),
        SliderValue::Array(values) => json!(values),
    }
}

pub fn reason(r: SliderChangeReason) -> &'static str {
    match r {
        SliderChangeReason::Keyboard => "keyboard",
        SliderChangeReason::InputChange => "input-change",
        SliderChangeReason::TrackPress => "track-press",
        SliderChangeReason::Drag => "drag",
    }
}
