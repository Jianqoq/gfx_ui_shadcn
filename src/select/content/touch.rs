//! Touch panning and momentum share the retained popup scroll state.
use super::Scroll;
use crate::{
    bindings::Bindings,
    scroll_geometry::touch::{
        ContactVelocity, initial_scroll, membership_change, point_delta, scroll_before_lift,
    },
};
use gfx_ui::{
    build::BuildContext,
    ids::ElementId,
    interaction::{TouchPhase, TouchPoint},
    lib::peniko::kurbo::Vec2,
    var::StateCell,
};
use smallvec::SmallVec;
use std::{cell::RefCell, rc::Rc, time::Duration};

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
    let observer = ctx.touch_sequence_observer(popup, move |event| {
        let time = event.sample_time();
        let points = event.points();
        let reported = event.reported_id();
        match event.phase {
            TouchPhase::Started => {
                let in_popup = event.origin_path().any(|id| id == popup);
                if scroller.stop_fling() || in_popup && points.len() > 1 {
                    // A braking contact or a multi-contact start cannot activate an option.
                    event.contact().claim();
                }
                input.replace(in_popup.then(|| Pan::new(points, reported, time)));
            }
            TouchPhase::Moved => {
                let movement = {
                    let mut input = input.borrow_mut();
                    let Some(pan) = input.as_mut() else {
                        return Ok(());
                    };
                    if event.contacts_changed() {
                        if points.len() > 1 {
                            event.contact().claim();
                        }
                        let released = event.released_ids();
                        let pending_lift = !pan.dragging && !released.is_empty();
                        let movement =
                            pan.change_contacts(points, reported, time, released, pending_lift);
                        if pending_lift && movement.is_none() {
                            input.take();
                        }
                        movement
                    } else {
                        let position =
                            Vec2::new(f64::from(event.position.0), f64::from(event.position.1));
                        pan.update(points, reported, time, position)
                    }
                };
                if let Some((delta, claim)) = movement {
                    if claim {
                        // A drag at the end of the range still cannot click an option.
                        event.contact().claim();
                    }
                    if delta != 0. {
                        scroller.move_by(delta)?;
                    }
                }
            }
            TouchPhase::Ended => {
                let velocity = input
                    .take()
                    .and_then(|pan| pan.release(time, event.released_ids()));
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
    dragging: bool,
    contacts: SmallVec<[TouchPoint; 2]>,
    velocity: ContactVelocity,
}

impl Pan {
    fn new(points: &[TouchPoint], reported: Option<u32>, time: Option<Duration>) -> Self {
        let mut velocity = ContactVelocity::default();
        velocity.record_arrivals(time, &[], points, reported, false);
        Self {
            dragging: false,
            contacts: SmallVec::from_slice(points),
            velocity,
        }
    }

    fn update(
        &mut self,
        points: &[TouchPoint],
        reported: Option<u32>,
        time: Option<Duration>,
        position: Vec2,
    ) -> Option<(f64, bool)> {
        self.velocity.record_moves(time, points, reported);
        self.set_contacts(points);
        let raw = points
            .iter()
            .map(|point| point_delta(point.previous_position, point.position))
            .sum::<Vec2>()
            / points.len().max(1) as f64;
        if self.dragging {
            return Some((raw.y, false));
        }
        let (first, first_position) = initial_scroll(points, reported, position, raw)?;
        self.dragging = true;
        Some(((first + (first_position - position)).y, true))
    }

    fn change_contacts(
        &mut self,
        points: &[TouchPoint],
        reported: Option<u32>,
        time: Option<Duration>,
        released: &[u32],
        pending_lift: bool,
    ) -> Option<(f64, bool)> {
        let change = membership_change(&self.contacts, points, reported);
        let before = if pending_lift {
            scroll_before_lift(&self.contacts, points, reported, change.before)?
        } else {
            change.before
        };
        self.velocity.change_contacts(
            time,
            &self.contacts,
            points,
            reported,
            change.moves_before_change,
            released,
        );
        self.set_contacts(points);
        self.dragging |= pending_lift;
        self.dragging
            .then_some(((before + change.remaining).y, pending_lift))
    }

    fn set_contacts(&mut self, points: &[TouchPoint]) {
        self.contacts.clear();
        self.contacts.extend_from_slice(points);
    }

    fn release(self, time: Option<Duration>, released: &[u32]) -> Option<f64> {
        if !self.dragging {
            return None;
        }
        self.velocity
            .release(time, released)
            .map(|velocity| -velocity.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point(
        id: u32,
        origin: (f32, f32),
        previous_position: (f32, f32),
        position: (f32, f32),
    ) -> TouchPoint {
        TouchPoint {
            id,
            origin,
            previous_position,
            position,
        }
    }

    fn y(id: u32, origin: f32, previous: f32, position: f32) -> TouchPoint {
        point(id, (0., origin), (0., previous), (0., position))
    }

    fn ms(milliseconds: u64) -> Option<Duration> {
        Some(Duration::from_millis(milliseconds))
    }

    #[test]
    fn tap_slop_is_consumed_once_and_a_horizontal_drag_still_cancels_click() {
        let origin = y(0, 75., 75., 75.);
        let mut pan = Pan::new(&[origin], Some(0), None);
        assert_eq!(
            pan.update(&[y(0, 75., 75., 60.)], Some(0), None, Vec2::new(0., 60.)),
            None
        );
        assert_eq!(
            pan.update(&[y(0, 75., 60., 55.)], Some(0), None, Vec2::new(0., 55.)),
            Some((5., true))
        );
        assert_eq!(
            pan.update(&[y(0, 75., 55., 58.)], Some(0), None, Vec2::new(0., 58.)),
            Some((-3., false))
        );

        let mut pan = Pan::new(&[origin], Some(0), None);
        let horizontal = point(0, origin.origin, origin.position, (20., 75.));
        assert_eq!(
            pan.update(&[horizontal], Some(0), None, Vec2::new(20., 75.)),
            Some((0., true))
        );
    }

    #[test]
    fn release_after_a_pause_discards_the_last_move_velocity() {
        let pan = || {
            let mut pan = Pan::new(&[y(0, 75., 75., 75.)], Some(0), ms(0));
            pan.update(&[y(0, 75., 75., 60.)], Some(0), ms(10), Vec2::new(0., 60.));
            pan.update(&[y(0, 75., 60., 45.)], Some(0), ms(20), Vec2::new(0., 45.));
            pan.update(&[y(0, 75., 45., 45.)], Some(0), ms(80), Vec2::new(0., 45.));
            pan
        };
        assert!((pan().release(ms(31), &[0]).unwrap() - 1500.).abs() < 0.0001);
        assert!(pan().release(ms(100), &[0]).is_none());
    }

    #[test]
    fn lifting_one_finger_rebases_the_scroll_and_the_final_finger_owns_velocity() {
        let mut pan = Pan::new(&[y(0, 0., 0., 0.)], Some(0), ms(0));
        assert_eq!(
            pan.update(&[y(0, 0., 0., -30.)], Some(0), ms(20), Vec2::new(0., -30.)),
            Some((15., true))
        );
        let join = [y(0, 0., -30., -30.), y(1, 20., 20., 20.)];
        assert_eq!(
            pan.change_contacts(&join, Some(1), ms(25), &[], false),
            Some((0., false))
        );
        let both = [y(0, 0., -30., -30.), y(1, 20., 20., 0.)];
        assert_eq!(
            pan.update(&both, Some(1), ms(40), Vec2::new(0., -15.)),
            Some((10., false))
        );
        assert_eq!(
            pan.change_contacts(&[y(1, 20., 0., 0.)], Some(0), ms(45), &[0], false),
            Some((0., false))
        );
        assert_eq!(
            pan.update(&[y(1, 20., 0., -20.)], Some(1), ms(55), Vec2::new(0., -20.)),
            Some((20., false))
        );
        // The lift cleared opposing velocity histories. Two new moves are needed to start a fling.
        assert!(pan.velocity.release(ms(60), &[1]).is_none());
        assert_eq!(
            pan.update(
                &[y(1, 20., -20., -40.)],
                Some(1),
                ms(70),
                Vec2::new(0., -40.)
            ),
            Some((20., false))
        );
        assert!((pan.release(ms(75), &[1]).unwrap() - 20. / 0.015).abs() < 0.0001);
    }
}
