//! Test adapter for the frozen official cases; expected values come only from the browser file.
use super::*;
use crate::{checkable::ChangeDecision, direction::Direction};
use gfx_ui::var::State;
use serde_json::{Value, json};
use std::{cell::RefCell, rc::Rc};
pub fn value(v: &Value) -> SliderValue {
    if let Some(v) = v.as_f64() {
        SliderValue::Scalar(v)
    } else {
        SliderValue::Array(
            v.as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_f64().unwrap())
                .collect(),
        )
    }
}
pub fn json_value(v: &SliderValue) -> Value {
    match v {
        SliderValue::Scalar(v) => json!(v),
        SliderValue::Array(v) => json!(v),
    }
}
fn reason(r: SliderChangeReason) -> &'static str {
    match r {
        SliderChangeReason::Keyboard => "keyboard",
        SliderChangeReason::InputChange => "input-change",
        SliderChangeReason::TrackPress => "track-press",
        SliderChangeReason::Drag => "drag",
    }
}
pub type Events = Rc<RefCell<Vec<Value>>>;
pub fn fixture(case: &Value) -> (SliderState, SliderEvents, Events, Direction) {
    let mode = case["controlled"].as_str().unwrap_or("").to_owned();
    let state = if !mode.is_empty() {
        SliderState::controlled(State::new(value(&case["value"])))
    } else if !case["defaultValue"].is_null() {
        SliderState::new(value(&case["defaultValue"]))
    } else {
        SliderState::default()
    };
    let n = |name: &str, default: f64| case[name].as_f64().unwrap_or(default);
    state.scale.set(SliderScale {
        min: n("min", 0.),
        max: n("max", 100.),
        step: n("step", 1.),
        large_step: n("largeStep", 10.),
        min_steps_between_values: n("minStepsBetweenValues", 0.),
    });
    state
        .disabled
        .set(case["disabled"].as_bool().unwrap_or(false));
    state.orientation.set(if case["orientation"] == "vertical" {
        SliderOrientation::Vertical
    } else {
        SliderOrientation::Horizontal
    });
    state.css_direction.set(if case["css"] == "rtl" {
        Direction::Rtl
    } else {
        Direction::Ltr
    });
    state
        .collision
        .set(match case["thumbCollisionBehavior"].as_str() {
            Some("swap") => SliderCollisionBehavior::Swap,
            Some("none") => SliderCollisionBehavior::None,
            _ => SliderCollisionBehavior::Push,
        });
    let context = if case["context"] == "rtl" {
        Direction::Rtl
    } else {
        Direction::Ltr
    };
    let events = Events::default();
    let log = events.clone();
    let committed = events.clone();
    let source = state.clone();
    let cancel = case["cancel"].as_str().unwrap_or("").to_owned();
    let handlers = SliderEvents {
        on_value_change: Some(Rc::new(move |c| {
            let canceled = cancel == reason(c.reason);
            log.borrow_mut().push(json!({"kind":"change","value":json_value(&c.value),"reason":reason(c.reason),"index":c.active_thumb_index,"canceled":canceled}));
            if canceled {
                return Ok(ChangeDecision::Cancel);
            }
            if mode == "accept" {
                source.set_value(c.value.clone());
            }
            if mode == "transform" {
                let snap = |v: f64| (v / 10.).floor() * 10.;
                source.set_value(match &c.value {
                    SliderValue::Scalar(v) => SliderValue::Scalar(snap(*v)),
                    SliderValue::Array(v) => {
                        SliderValue::Array(v.iter().map(|v| snap(*v)).collect())
                    }
                });
            }
            Ok(ChangeDecision::Accept)
        })),
        on_value_committed: Some(Rc::new(move |c| {
            committed.borrow_mut().push(
                json!({"kind":"commit","value":json_value(&c.value),"reason":reason(c.reason)}),
            );
            Ok(())
        })),
    };
    (state, handlers, events, context)
}
