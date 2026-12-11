use crate::scroll_geometry::fling::VelocitySamples;
use gfx_ui::{interaction::TouchPoint, lib::peniko::kurbo::Vec2};
use smallvec::SmallVec;
use std::time::Duration;

#[derive(Default)]
pub(crate) struct ContactVelocity(SmallVec<[(u32, VelocitySamples); 2]>);

impl ContactVelocity {
    pub(crate) fn record(
        &mut self,
        time: Option<Duration>,
        points: impl IntoIterator<Item = TouchPoint>,
    ) {
        for point in points {
            self.samples(point.id)
                .record(time, position(point.position));
        }
    }

    pub(crate) fn record_moves(
        &mut self,
        time: Option<Duration>,
        points: &[TouchPoint],
        reported_id: Option<u32>,
    ) {
        let notifications = points
            .iter()
            .filter(|point| point.position != point.previous_position)
            .count();
        if notifications == 0 {
            return;
        }
        if notifications == 1 {
            self.record(time, points.iter().copied());
            return;
        }

        // A move samples every active pointer. A pointer keeps its previous
        // position until its own notification reaches the tracker.
        let mut preceding = 0;
        for point in notification_order(points, reported_id) {
            let moved = point.position != point.previous_position;
            let earlier = if moved { preceding } else { 0 };
            let samples = self.samples(point.id);
            let previous = position(point.previous_position);
            let current = position(point.position);
            for _ in 0..earlier {
                samples.record(time, previous);
            }
            for _ in earlier..notifications {
                samples.record(time, current);
            }
            preceding += usize::from(moved);
        }
    }

    pub(crate) fn record_arrivals(
        &mut self,
        time: Option<Duration>,
        previous: &[TouchPoint],
        points: &[TouchPoint],
        reported_id: Option<u32>,
        moves_before_change: bool,
    ) {
        let was_active = |point: &TouchPoint| previous.iter().any(|old| old.id == point.id);
        let mut arrivals = notification_order(points, reported_id)
            .filter(|point| !was_active(point))
            .peekable();
        if arrivals.peek().is_none() {
            return;
        }
        let mut active: SmallVec<[TouchPoint; 2]> = points
            .iter()
            .filter(|point| was_active(point))
            .map(|point| TouchPoint {
                position: if moves_before_change {
                    point.position
                } else {
                    point.previous_position
                },
                ..*point
            })
            .collect();
        for point in arrivals {
            active.push(*point);
            self.record(time, active.iter().copied());
        }
    }

    pub(crate) fn change_contacts(
        &mut self,
        time: Option<Duration>,
        previous: &[TouchPoint],
        points: &[TouchPoint],
        reported_id: Option<u32>,
        moves_before_change: bool,
        released: &[u32],
    ) {
        if moves_before_change {
            // Include every preceding move in the opposition check. An up event
            // itself has no movement sample for the contact that left.
            let contacts: SmallVec<[TouchPoint; 2]> = previous
                .iter()
                .map(|old| {
                    points
                        .binary_search_by_key(&old.id, |point| point.id)
                        .map_or(
                            TouchPoint {
                                previous_position: old.position,
                                ..*old
                            },
                            |index| points[index],
                        )
                })
                .collect();
            self.record_moves(time, &contacts, reported_id);
        }
        if self.opposed(time, released) {
            self.0.clear();
        }
        self.0
            .retain(|(id, _)| points.iter().any(|point| point.id == *id));
        self.record_arrivals(time, previous, points, reported_id, moves_before_change);
        if !moves_before_change {
            self.record_moves(time, points, reported_id);
        }
    }

    fn samples(&mut self, id: u32) -> &mut VelocitySamples {
        let index = self.0.iter().position(|(active, _)| *active == id);
        if let Some(index) = index {
            return &mut self.0[index].1;
        }
        self.0.push((id, VelocitySamples::default()));
        &mut self.0.last_mut().unwrap().1
    }

    pub(crate) fn release(&self, time: Option<Duration>, released: &[u32]) -> Option<Vec2> {
        let last = *released.last()?;
        if self.opposed(time, released) {
            return None;
        }
        self.0.iter().find(|(id, _)| *id == last)?.1.release(time)
    }

    fn opposed(&self, time: Option<Duration>, released: &[u32]) -> bool {
        if released.is_empty() || self.0.len() < 2 {
            return false;
        }
        let velocities: SmallVec<[(u32, Vec2); 2]> = self
            .0
            .iter()
            .filter_map(|(id, samples)| Some((*id, samples.release(time)?)))
            .collect();
        // Chromium clears all velocity estimates when a lifting contact disagrees
        // with any contact that was still down when it lifted.
        released.iter().any(|id| {
            let Some((_, velocity)) = velocities.iter().find(|(contact, _)| contact == id) else {
                return false;
            };
            velocities
                .iter()
                .any(|(other, other_velocity)| other != id && velocity.dot(*other_velocity) < 0.)
        })
    }
}

fn position((x, y): (f32, f32)) -> Vec2 {
    Vec2::new(f64::from(x), f64::from(y))
}

fn notification_order(
    points: &[TouchPoint],
    reported_id: Option<u32>,
) -> impl Iterator<Item = &TouchPoint> {
    let first = points.iter().find(|point| Some(point.id) == reported_id);
    first.into_iter().chain(
        points
            .iter()
            .filter(move |point| Some(point.id) != reported_id),
    )
}
