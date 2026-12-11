//! Drag the popup's scroller using the touch contact that landed inside it.
use super::Scroll;
use crate::bindings::Bindings;
use gfx_ui::{build::BuildContext, ids::ElementId, interaction::TouchPhase, var::StateCell};
use std::{cell::Cell, rc::Rc};

const PAN_SLOP: f32 = 8.;

pub(super) fn bind(
    ctx: &mut BuildContext,
    popup: ElementId,
    available: &StateCell<bool>,
    bindings: &Bindings,
    scroll: &Scroll,
) -> anyhow::Result<()> {
    let pan = Rc::new(Cell::<Option<Pan>>::new(None));
    let input = pan.clone();
    let scroll = scroll.clone();
    let observer = ctx.touch_observer(popup, move |event| {
        match event.phase {
            TouchPhase::Started => {
                input.set(event.origin_path().any(|id| id == popup).then_some(Pan {
                    origin: event.position,
                    previous_y: None,
                }));
            }
            TouchPhase::Moved => {
                if let Some(mut pan) = input.get() {
                    let was_dragging = pan.previous_y.is_some();
                    let delta = pan.update(event.position);
                    input.set(Some(pan));
                    if let Some(delta) = delta {
                        if !was_dragging {
                            // A drag at the end of the range still cannot click an option.
                            event.contact().claim();
                        }
                        if delta != 0. {
                            scroll.move_by(f64::from(delta))?;
                        }
                    }
                }
            }
            TouchPhase::Ended | TouchPhase::Cancelled => input.set(None),
        }
        Ok(())
    })?;
    bindings.watch(available, move |available| {
        if !available {
            pan.set(None);
        }
        observer.set_enabled(available);
    });
    Ok(())
}

#[derive(Clone, Copy)]
struct Pan {
    origin: (f32, f32),
    previous_y: Option<f32>,
}

impl Pan {
    fn update(&mut self, position: (f32, f32)) -> Option<f32> {
        let (x, y) = position;
        if !x.is_finite() || !y.is_finite() {
            return None;
        }
        if let Some(previous) = self.previous_y {
            self.previous_y = Some(y);
            return Some(previous - y);
        }
        let dx = x - self.origin.0;
        let dy = y - self.origin.1;
        if dx * dx + dy * dy <= PAN_SLOP * PAN_SLOP {
            return None;
        }
        // Apply the displacement beyond the tap tolerance once, then track every sample.
        self.previous_y = Some(y);
        Some(-dy.signum() * (dy.abs() - PAN_SLOP).max(0.))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tap_slop_is_consumed_once_and_a_horizontal_drag_still_cancels_click() {
        let mut pan = Pan {
            origin: (10., 75.),
            previous_y: None,
        };
        assert_eq!(pan.update((10., 68.)), None);
        assert_eq!(pan.update((10., 67.)), None);
        assert_eq!(pan.update((10., 60.)), Some(7.));
        assert_eq!(pan.update((10., 55.)), Some(5.));
        assert_eq!(pan.update((10., f32::NAN)), None);
        assert_eq!(pan.update((10., 58.)), Some(-3.));

        let mut horizontal = Pan {
            origin: (10., 75.),
            previous_y: None,
        };
        assert_eq!(horizontal.update((30., 75.)), Some(0.));
    }
}
