use crate::scroll_area::fling::VelocitySamples;
use gfx_ui::{interaction::TouchPoint, lib::peniko::kurbo::Vec2};
use smallvec::SmallVec;
use std::time::Duration;

#[derive(Default)]
pub(super) struct ContactVelocity(SmallVec<[(u32, VelocitySamples); 2]>);

impl ContactVelocity {
    pub(super) fn record(
        &mut self,
        time: Option<Duration>,
        points: impl IntoIterator<Item = TouchPoint>,
    ) {
        for point in points {
            let index = self.0.iter().position(|(id, _)| *id == point.id);
            let samples = if let Some(index) = index {
                &mut self.0[index].1
            } else {
                self.0.push((point.id, VelocitySamples::default()));
                &mut self.0.last_mut().unwrap().1
            };
            samples.record(
                time,
                Vec2::new(f64::from(point.position.0), f64::from(point.position.1)),
            );
        }
    }

    pub(super) fn change_contacts(
        &mut self,
        time: Option<Duration>,
        previous: &[TouchPoint],
        points: &[TouchPoint],
        reported_id: Option<u32>,
        released: &[u32],
    ) {
        let first_move = points.iter().find(|point| {
            Some(point.id) == reported_id && point.position != point.previous_position
        });
        if !released.is_empty()
            && let Some(first_move) = first_move
        {
            // Its move was delivered ahead of the release. A surviving finger's later
            // update must not participate in the released finger's opposition check.
            self.record(
                time,
                previous.iter().map(|point| {
                    if point.id == first_move.id {
                        *first_move
                    } else {
                        *point
                    }
                }),
            );
        }
        if self.opposed(time, released) {
            self.0.clear();
        }
        self.0
            .retain(|(id, _)| points.iter().any(|point| point.id == *id));
        let joined = points
            .iter()
            .any(|point| previous.iter().all(|old| old.id != point.id));
        let later_move = points.iter().any(|point| {
            Some(point.id) != reported_id && point.position != point.previous_position
        });
        if joined || later_move {
            self.record(time, points.iter().copied());
        }
    }

    pub(super) fn release(&self, time: Option<Duration>, released: &[u32]) -> Option<Vec2> {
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
