//! Shared development-only source scenarios. Runtime APIs accept typed options, never JSON.
use gfx_ui_shadcn::{gfx_ui::var::State, slider::*};
use serde_json::Value;
#[path = "../../src/number_format/oracle_options.rs"]
mod options;

pub fn locale(spec: &Value) -> NumberLocale {
    if let Some(locales) = spec["locale"].as_array() {
        NumberLocale::new(locales.iter().map(|tag| tag.as_str().unwrap()))
    } else {
        NumberLocale::from(spec["locale"].as_str().unwrap_or("en-US"))
    }
}
pub fn state(spec: &Value) -> SliderState {
    let mut value = if let Some(value) = spec["value"].as_f64() {
        SliderValue::Scalar(if spec["negativeZero"] == true {
            -0.
        } else {
            value
        })
    } else {
        SliderValue::Array(
            spec["value"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_f64().unwrap())
                .collect(),
        )
    };
    if spec["negativeZeroFirst"] == true {
        let SliderValue::Array(values) = &mut value else {
            panic!("negativeZeroFirst requires an array")
        };
        values[0] = -0.;
    }
    let state = SliderState::controlled(State::new(value));
    state.scale.set(SliderScale {
        min: spec["min"].as_f64().unwrap_or(0.),
        max: spec["max"].as_f64().unwrap_or(100.),
        step: spec["step"].as_f64().unwrap_or(0.001),
        ..Default::default()
    });
    state.locale.set(locale(spec));
    state.format.set(spec.get("format").map(options::options));
    state.disabled.set(spec["disabled"] == true);
    state.orientation.set(if spec["orientation"] == "vertical" {
        SliderOrientation::Vertical
    } else {
        SliderOrientation::Horizontal
    });
    state
}
pub fn action(state: &SliderState, initial_locale: &NumberLocale, op: &str) {
    match op {
        "initial" => {}
        "locale" => state
            .locale
            .set(if state.locale.get_ref().locales() == ["de-DE"] {
                "ar-EG".into()
            } else {
                "de-DE".into()
            }),
        "format" => state.format.set(Some(NumberFormatOptions {
            style: NumberStyle::Currency,
            currency: Some("USD".into()),
            currency_display: NumberCurrencyDisplay::Code,
            ..Default::default()
        })),
        "clear" => {
            state.format.set(None);
            state.locale.set(initial_locale.clone());
        }
        "values" => state.set_value(match state.value().unwrap() {
            SliderValue::Scalar(v) => SliderValue::Scalar(v + 0.25),
            SliderValue::Array(values) => {
                SliderValue::Array(values.iter().map(|v| v + 0.25).collect())
            }
        }),
        _ => panic!("Unknown official Slider action {op}"),
    }
}
pub fn bits(value: &SliderValue) -> Vec<String> {
    let values = match value {
        SliderValue::Scalar(v) => std::slice::from_ref(v),
        SliderValue::Array(values) => values,
    };
    values
        .iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect()
}
