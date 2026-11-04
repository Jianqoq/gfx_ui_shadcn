//! Pointer-only push/swap/none semantics preserve a separate press-time baseline.
//! Derived from Base UI (c) 2019 Material-UI SAS, MIT; see upstream/LICENSE.base-ui.
use super::decimal::fixed_number;
use super::{
    SliderCollision, SliderCollisionBehavior, SliderCollisionResult, SliderScale, SliderValue,
    clamp, finite,
};
impl SliderScale {
    /// Pointer collisions use the current interaction values and its independent press baseline.
    pub fn collision(self, request: SliderCollision<'_>) -> anyhow::Result<SliderCollisionResult> {
        self.validate()?;
        finite(request.next_value)?;
        let active = request.current_values.unwrap_or(request.values);
        let baseline = request.initial_values.unwrap_or(request.values);
        for value in active {
            finite(*value)?;
        }
        if !std::ptr::eq(active, baseline) {
            for value in baseline {
                finite(*value)?;
            }
        }
        if active.len() <= 1 {
            return Ok(SliderCollisionResult {
                value: SliderValue::Scalar(request.next_value),
                thumb_index: 0,
                did_swap: false,
            });
        }
        let index = request.pressed_index;
        anyhow::ensure!(
            index < active.len(),
            "Slider thumb index is outside the current value array"
        );
        let next = request.next_value;
        let mut candidate;
        let lower = if index > 0 {
            active[index - 1] + self.gap()
        } else {
            self.min
        };
        let upper = active.get(index + 1).map_or(self.max, |v| v - self.gap());
        let mut thumb_index = index;
        let mut did_swap = false;
        match request.behavior {
            SliderCollisionBehavior::Push => candidate = self.pushed(active, index, next, None)?,
            SliderCollisionBehavior::None => {
                candidate = active.to_vec();
                candidate[index] = fixed_number(clamp(next, lower, upper), 12)?
            }
            SliderCollisionBehavior::Swap => {
                candidate = active.to_vec();
                let pressed = fixed_number(clamp(next, lower, upper), 12)?;
                candidate[index] = pressed;
                let forward =
                    next > active[index] && active.get(index + 1).is_some_and(|v| next >= v - 1e-7);
                let backward =
                    next < active[index] && index > 0 && next <= active[index - 1] + 1e-7;
                if forward || backward {
                    thumb_index = if forward { index + 1 } else { index - 1 };
                    did_swap = true;
                    let initial: Vec<_> = candidate
                        .iter()
                        .enumerate()
                        .map(|(i, _)| {
                            if i == index {
                                pressed
                            } else {
                                baseline.get(i).copied().unwrap_or(active[i])
                            }
                        })
                        .collect();
                    let target = if forward {
                        next.max(candidate[thumb_index])
                    } else {
                        next.min(candidate[thumb_index])
                    };
                    candidate = self.pushed(&candidate, thumb_index, target, Some(&initial))?;
                    let neighbour = if forward {
                        thumb_index - 1
                    } else {
                        thumb_index + 1
                    };
                    let low = if neighbour > 0 {
                        candidate[neighbour - 1] + self.gap()
                    } else {
                        self.min
                    };
                    let high = candidate
                        .get(neighbour + 1)
                        .map_or(self.max, |v| v - self.gap());
                    candidate[neighbour] = fixed_number(
                        clamp(
                            pressed,
                            low.max(self.min + neighbour as f64 * self.gap()),
                            high.min(
                                self.max - (candidate.len() - 1 - neighbour) as f64 * self.gap(),
                            ),
                        ),
                        12,
                    )?;
                }
            }
        }
        Ok(SliderCollisionResult {
            value: SliderValue::Array(candidate),
            thumb_index,
            did_swap,
        })
    }
    fn pushed(
        self,
        values: &[f64],
        index: usize,
        next: f64,
        initial: Option<&[f64]>,
    ) -> anyhow::Result<Vec<f64>> {
        let baseline = initial.unwrap_or(values);
        let mut values = values.to_vec();
        let last = values.len() - 1;
        let gap = self.gap();
        values[index] = clamp(
            next,
            self.min + index as f64 * gap,
            self.max - (last - index) as f64 * gap,
        );
        for i in index + 1..=last {
            let low = values[i - 1] + gap;
            let high = self.max - (last - i) as f64 * gap;
            let before = baseline.get(i).copied().unwrap_or(values[i]);
            let mut candidate = values[i].max(low);
            if before < candidate {
                candidate = before.max(low);
            }
            values[i] = clamp(candidate, low, high);
        }
        for i in (0..index).rev() {
            let high = values[i + 1] - gap;
            let low = self.min + i as f64 * gap;
            let before = baseline.get(i).copied().unwrap_or(values[i]);
            let mut candidate = values[i].min(high);
            if before > candidate {
                candidate = before.min(high);
            }
            values[i] = clamp(candidate, low, high);
        }
        for value in &mut values {
            *value = fixed_number(*value, 12)?;
        }
        Ok(values)
    }
}
