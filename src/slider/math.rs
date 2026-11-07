//! One numeric contract for pointer proposals, keyboard input and native value metadata.
//! Derived from Base UI (c) 2019 Material-UI SAS, MIT; see upstream/LICENSE.base-ui.
mod collision;
mod decimal;
use crate::direction::Direction;
use decimal::{decimal_precision, fixed_number, round_to_step};
#[derive(Clone, Debug, PartialEq)]
pub enum SliderValue {
    Scalar(f64),
    Array(Vec<f64>),
}
impl SliderValue {
    /// Scalars are clamped by the source root; arrays are copied and sorted without clamping.
    pub fn values(&self, scale: SliderScale) -> anyhow::Result<Vec<f64>> {
        scale.validate()?;
        match self {
            Self::Scalar(v) => {
                finite(*v)?;
                Ok(vec![clamp(*v, scale.min, scale.max)])
            }
            Self::Array(values) => {
                for value in values {
                    finite(*value)?;
                }
                let mut values = values.clone();
                values.sort_by(|a, b| a.partial_cmp(b).unwrap());
                Ok(values)
            }
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SliderScale {
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub large_step: f64,
    pub min_steps_between_values: f64,
}
impl Default for SliderScale {
    fn default() -> Self {
        Self {
            min: 0.,
            max: 100.,
            step: 1.,
            large_step: 10.,
            min_steps_between_values: 0.,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SliderCollisionBehavior {
    #[default]
    Push,
    Swap,
    None,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SliderKey {
    Up,
    Right,
    Down,
    Left,
    PageUp,
    PageDown,
    Home,
    End,
}
#[derive(Clone, Copy)]
pub struct SliderCollision<'a> {
    pub values: &'a [f64],
    pub current_values: Option<&'a [f64]>,
    pub initial_values: Option<&'a [f64]>,
    pub pressed_index: usize,
    pub next_value: f64,
    pub behavior: SliderCollisionBehavior,
}
#[derive(Clone, Debug, PartialEq)]
pub struct SliderCollisionResult {
    pub value: SliderValue,
    pub thumb_index: usize,
    pub did_swap: bool,
}
impl SliderScale {
    pub fn validate(self) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.min.is_finite()
                && self.max.is_finite()
                && self.min < self.max
                && (self.max - self.min).is_finite(),
            "Slider needs a finite increasing domain"
        );
        anyhow::ensure!(
            self.step.is_finite() && self.step > 0.,
            "Slider step must be finite and positive"
        );
        anyhow::ensure!(
            self.large_step.is_finite(),
            "Slider large step must be finite"
        );
        anyhow::ensure!(
            self.min_steps_between_values.is_finite()
                && self.min_steps_between_values >= 0.
                && self.gap().is_finite(),
            "Slider minimum distance must be finite and nonnegative"
        );
        Ok(())
    }
    pub(super) fn pointer_value(self, ratio: f64) -> anyhow::Result<f64> {
        self.validate()?;
        finite(ratio)?;
        Ok(clamp(
            round_to_step(
                self.min + (self.max - self.min) * ratio.clamp(0., 1.),
                self.step,
                self.min,
            )?,
            self.min,
            self.max,
        ))
    }
    fn gap(self) -> f64 {
        self.step * self.min_steps_between_values
    }
    /// Keyboard/input changes never push or swap neighbours; distance validation can reject them.
    pub fn input_value(
        self,
        value: f64,
        index: usize,
        range: bool,
        values: &[f64],
    ) -> anyhow::Result<SliderValue> {
        self.validate()?;
        finite(value)?;
        let value = clamp(value, self.min, self.max);
        if !range {
            return Ok(SliderValue::Scalar(value));
        }
        anyhow::ensure!(
            index < values.len(),
            "Slider thumb index is outside the current value array"
        );
        for value in values {
            finite(*value)?;
        }
        let value = clamp(
            value,
            if index > 0 {
                values[index - 1]
            } else {
                f64::NEG_INFINITY
            },
            values.get(index + 1).copied().unwrap_or(f64::INFINITY),
        );
        let mut next = values.to_vec();
        next[index] = value;
        Ok(SliderValue::Array(next))
    }
    pub fn valid_distance(self, value: &SliderValue) -> bool {
        match value {
            SliderValue::Scalar(_) => true,
            SliderValue::Array(v) => v.windows(2).all(|p| (p[0] - p[1]).abs() >= self.gap()),
        }
    }
    pub fn keyboard(
        self,
        current: &SliderValue,
        index: usize,
        key: SliderKey,
        direction: Direction,
        shift: bool,
    ) -> anyhow::Result<Option<SliderValue>> {
        let values = current.values(self)?;
        anyhow::ensure!(
            index < values.len(),
            "Slider thumb index is outside the current value array"
        );
        let value = values[index];
        let rounded = round_to_step(value, self.step, self.min)?;
        let increment = if shift { self.large_step } else { self.step };
        let range = matches!(current, SliderValue::Array(_));
        let delta = match key {
            SliderKey::Up => Some(increment),
            SliderKey::Down => Some(-increment),
            SliderKey::Right => Some(if direction == Direction::Rtl {
                -increment
            } else {
                increment
            }),
            SliderKey::Left => Some(if direction == Direction::Rtl {
                increment
            } else {
                -increment
            }),
            SliderKey::PageUp => Some(self.large_step),
            SliderKey::PageDown => Some(-self.large_step),
            SliderKey::Home | SliderKey::End => None,
        };
        let next = if let Some(delta) = delta {
            // The source increment helper receives the rounded current value. Authored off-grid
            // binary noise must not increase precision and survive a keyboard step.
            let precision = decimal_precision(rounded)
                .max(decimal_precision(delta))
                .max(decimal_precision(self.min));
            clamp(
                fixed_number(rounded + delta, precision)?,
                self.min,
                self.max,
            )
        } else if key == SliderKey::Home {
            if range && index > 0 {
                values[index - 1] + self.gap()
            } else {
                self.min
            }
        } else if range {
            values.get(index + 1).map_or(self.max, |v| v - self.gap())
        } else {
            self.max
        };
        let next = self.input_value(next, index, range, &values)?;
        Ok(self.valid_distance(&next).then_some(next))
    }
}
fn finite(value: f64) -> anyhow::Result<()> {
    anyhow::ensure!(value.is_finite(), "Slider values must be finite");
    Ok(())
}
// Base UI clamps max first, then min. Its domain minimum wins when neighbouring thumbs
// leave an overconstrained interval; reversing the order emits a value outside the domain.
fn clamp(value: f64, min: f64, max: f64) -> f64 {
    if value.is_nan() || min.is_nan() || max.is_nan() {
        return f64::NAN;
    }
    // Rust min/max leave zero ties unspecified and ignore NaN; ECMAScript defines both.
    // For zero bit patterns, OR selects -0 for min and AND selects +0 for max.
    let upper = if value == 0. && max == 0. {
        f64::from_bits(value.to_bits() | max.to_bits())
    } else {
        value.min(max)
    };
    if upper == 0. && min == 0. {
        f64::from_bits(upper.to_bits() & min.to_bits())
    } else {
        upper.max(min)
    }
}
#[cfg(test)]
mod tests;
