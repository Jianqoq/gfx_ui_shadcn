//! A gesture's baseline, latest accepted proposal and rendered property remain distinct.
use super::*;
use crate::slider::SliderCollision;
#[derive(Clone)]
pub(super) struct Gesture {
    pub index: usize,
    baseline: Vec<f64>,
    current: Vec<f64>,
    last: Option<SliderChange>,
}
impl Model {
    pub fn press(&self, ordinal: usize, direct_thumb: bool, value: f64) -> anyhow::Result<bool> {
        let s = self.snapshot()?;
        if s.disabled || ordinal >= s.thumb_count || s.values.is_empty() {
            return Ok(false);
        }
        let mut index = if direct_thumb && !matches!(s.value, SliderValue::Array(_)) {
            0
        } else {
            ordinal
        };
        if index >= s.values.len() {
            return Ok(false);
        }
        // Only a direct thumb press rewinds overlapping maxima. A track press keeps the
        // closest physical thumb selected by the control, including its last-wins tie.
        if direct_thumb && s.values[index] == s.scale.max {
            while index > 0 && s.values[index - 1] == s.scale.max {
                index -= 1;
            }
        }
        self.stop();
        self.0.gesture.replace(Some(Gesture {
            index,
            baseline: s.values.clone(),
            current: s.values,
            last: None,
        }));
        self.0.dragging.set(true);
        self.0.captured.set_if_changed(true);
        self.invalidate();
        if !direct_thumb {
            self.pointer_value(value, SliderChangeReason::TrackPress)?;
        }
        Ok(true)
    }
    pub fn move_to(&self, value: f64) -> anyhow::Result<bool> {
        self.pointer_value(value, SliderChangeReason::Drag)
    }
    fn pointer_value(&self, value: f64, reason: SliderChangeReason) -> anyhow::Result<bool> {
        let s = self.snapshot()?;
        let Some(g) = self.0.gesture.borrow().clone() else {
            return Ok(false);
        };
        if s.disabled {
            self.stop();
            return Ok(false);
        }
        let epoch = self.0.epoch.get();
        let behavior = self.configuration()?.state.collision.get_val();
        let result = s.scale.collision(SliderCollision {
            values: &s.values,
            current_values: Some(&g.current),
            initial_values: Some(&g.baseline),
            pressed_index: g.index,
            next_value: value,
            behavior,
        })?;
        if !s.scale.valid_distance(&result.value) {
            return Ok(false);
        }
        let change = SliderChange {
            value: result.value,
            reason,
            active_thumb_index: result.thumb_index,
        };
        let applied = self.propose(&change)?;
        if applied
            && self.0.epoch.get() == epoch
            && let Some(gesture) = self.0.gesture.borrow_mut().as_mut()
        {
            gesture.current = change.value.values(s.scale)?;
            if result.did_swap {
                gesture.index = result.thumb_index;
            }
            gesture.last = Some(change);
        }
        Ok(applied)
    }
    pub fn active_index(&self) -> Option<usize> {
        self.0.gesture.borrow().as_ref().map(|g| g.index)
    }
    pub fn release(&self, cancelled: bool) -> anyhow::Result<()> {
        let last = self.0.gesture.borrow_mut().take().and_then(|g| g.last);
        self.stop();
        if !cancelled && let Some(change) = last {
            self.commit(&change)?;
        }
        Ok(())
    }
    pub(super) fn stop(&self) {
        self.0.gesture.borrow_mut().take();
        self.0.epoch.set(self.0.epoch.get().wrapping_add(1));
        self.0.dragging.set(false);
        self.0.captured.set_if_changed(false);
        self.invalidate();
    }
}
