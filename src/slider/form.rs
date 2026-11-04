//! Form projection follows the nested range inputs; raw display/proposal values remain separate.
mod decimal;
mod range;
use super::{SliderContext, SliderValue};
use crate::form::ValidationError;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SliderFormSnapshot {
    /// One browser-sanitized value per physical thumb, in native document order.
    pub input_values: Vec<String>,
    pub entries: Vec<(String, String)>,
    pub will_validate: bool,
    pub error: Option<ValidationError>,
    /// First invalid physical thumb, used by the native form's validation focus.
    pub invalid_thumb: Option<usize>,
}
impl SliderFormSnapshot {
    pub fn valid(&self) -> bool {
        self.error.is_none()
    }
}
impl SliderContext {
    /// Read successful entries without changing authored values or emitting Slider events.
    pub fn form_snapshot(&self, name: Option<&str>) -> anyhow::Result<SliderFormSnapshot> {
        let snapshot = self.snapshot()?;
        let mut input_values = Vec::with_capacity(snapshot.thumb_count);
        let mut error = None;
        let mut invalid_thumb = None;
        // Inherited fieldset disablement bars the actual range inputs from validity and FormData.
        // The Control div's own disabled flag alone cannot describe that native input state.
        let will_validate = !snapshot.input_disabled && snapshot.thumb_count != 0;
        for ordinal in 0..snapshot.thumb_count {
            let index = if matches!(snapshot.value, SliderValue::Array(_)) {
                ordinal
            } else {
                0
            };
            let projected = range::project(snapshot.values.get(index).copied(), snapshot.scale);
            if will_validate && error.is_none() {
                error = if projected.underflow {
                    Some(ValidationError::RangeUnderflow)
                } else if projected.overflow {
                    Some(ValidationError::RangeOverflow)
                } else if projected.mismatch {
                    Some(ValidationError::StepMismatch)
                } else {
                    None
                };
                if error.is_some() {
                    invalid_thumb = Some(ordinal);
                }
            }
            input_values.push(projected.value);
        }
        let entries = name
            .filter(|n| !snapshot.input_disabled && !n.is_empty())
            .map_or_else(Vec::new, |name| {
                input_values
                    .iter()
                    .map(|value| (name.to_owned(), value.clone()))
                    .collect()
            });
        Ok(SliderFormSnapshot {
            input_values,
            entries,
            will_validate,
            error,
            invalid_thumb,
        })
    }
}
