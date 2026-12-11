//! Touch panning and momentum share the retained popup scroll state.
use super::Scroll;
use crate::{bindings::Bindings, scroll_geometry::fling::VelocitySamples};
use gfx_ui::{
    build::BuildContext, ids::ElementId, interaction::TouchPhase, lib::peniko::kurbo::Vec2,
    var::StateCell,
};
use std::{cell::RefCell, rc::Rc, time::Duration};

const PAN_SLOP: f32 = 8.;

pub(super) fn bind(
    ctx: &mut BuildContext,
    popup: ElementId,
    available: &StateCell<bool>,
    bindings: &Bindings,
    scroll: &Scroll,
    window: &StateCell<(f32, f32)>,
) -> anyhow::Result<()> {
    let pan = Rc::new(RefCell::<Option<Pan>>::new(None));
    let input = pan.clone();
    let scroller = scroll.clone();
    let window = window.clone();
    let observer = ctx.touch_observer(popup, move |event| {
        let time = event.sample_time();
        match event.phase {
            TouchPhase::Started => {
                if scroller.stop_fling() {
                    // Chromium consumes the contact that interrupts momentum.
                    event.contact().claim();
                }
                input.replace(
                    event
                        .origin_path()
                        .any(|id| id == popup)
                        .then(|| Pan::new(event.position, time)),
                );
            }
            TouchPhase::Moved => {
                let movement = input
                    .borrow_mut()
                    .as_mut()
                    .and_then(|pan| pan.update(event.position, time));
                if let Some((delta, claim)) = movement {
                    if claim {
                        // A drag at the end of the range still cannot click an option.
                        event.contact().claim();
                    }
                    if delta != 0. {
                        scroller.move_by(f64::from(delta))?;
                    }
                }
            }
            TouchPhase::Ended => {
                let velocity = input.take().and_then(|pan| pan.release(time));
                if let Some(velocity) = velocity {
                    scroller.start_fling(velocity, window.get_val())?;
                }
            }
            TouchPhase::Cancelled => {
                input.take();
            }
        }
        Ok(())
    })?;
    let scroller = scroll.clone();
    bindings.watch(available, move |available| {
        if !available {
            pan.take();
            scroller.stop_fling();
        }
        observer.set_enabled(available);
    });
    let scroller = scroll.clone();
    bindings.on_retire(move || {
        scroller.stop_fling();
    });
    Ok(())
}

struct Pan {
    origin: (f32, f32),
    last_y: f32,
    dragging: bool,
    samples: VelocitySamples,
}

impl Pan {
    fn new(origin: (f32, f32), time: Option<Duration>) -> Self {
        let mut samples = VelocitySamples::default();
        samples.record(time, Vec2::new(0., f64::from(origin.1)));
        Self {
            origin,
            last_y: origin.1,
            dragging: false,
            samples,
        }
    }

    fn update(&mut self, position: (f32, f32), time: Option<Duration>) -> Option<(f32, bool)> {
        let (x, y) = position;
        if !x.is_finite() || !y.is_finite() {
            return None;
        }
        let delta = self.last_y - y;
        if delta != 0. {
            self.samples.record(time, Vec2::new(0., f64::from(y)));
            self.last_y = y;
        }
        if self.dragging {
            return Some((delta, false));
        }
        let dx = x - self.origin.0;
        let dy = y - self.origin.1;
        if dx * dx + dy * dy <= PAN_SLOP * PAN_SLOP {
            return None;
        }
        // Apply the displacement beyond the tap tolerance once, then track every sample.
        self.dragging = true;
        Some((-dy.signum() * (dy.abs() - PAN_SLOP).max(0.), true))
    }

    fn release(self, time: Option<Duration>) -> Option<f64> {
        if !self.dragging {
            return None;
        }
        self.samples.release(time).map(|velocity| -velocity.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tap_slop_is_consumed_once_and_a_horizontal_drag_still_cancels_click() {
        let mut pan = Pan::new((10., 75.), None);
        assert_eq!(pan.update((10., 68.), None), None);
        assert_eq!(pan.update((10., 67.), None), None);
        assert_eq!(pan.update((10., 60.), None), Some((7., true)));
        assert_eq!(pan.update((10., 55.), None), Some((5., false)));
        assert_eq!(pan.update((10., f32::NAN), None), None);
        assert_eq!(pan.update((10., 58.), None), Some((-3., false)));

        let mut horizontal = Pan::new((10., 75.), None);
        assert_eq!(horizontal.update((30., 75.), None), Some((0., true)));
    }

    #[test]
    fn short_pause_stops_velocity_and_horizontal_jitter_does_not_change_vertical_rate() {
        let ms = |ms| Some(Duration::from_millis(ms));
        let pan = || {
            let mut pan = Pan::new((10., 75.), ms(0));
            pan.update((12., 60.), ms(10));
            pan.update((6., 45.), ms(20));
            pan.update((9., 45.), ms(80));
            pan
        };
        assert!((pan().release(ms(31)).unwrap() - 1500.).abs() < 0.0001);
        assert!(pan().release(ms(100)).is_none());
        assert!(Pan::new((10., 75.), ms(0)).release(ms(20)).is_none());
    }
}
