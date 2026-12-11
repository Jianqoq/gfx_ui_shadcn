//! Touch offsets follow movement samples, independent of changes to the set of fingers.
mod velocity;

use gfx_ui::{interaction::TouchPoint, lib::peniko::kurbo::Vec2};
pub(crate) use velocity::ContactVelocity;

pub(crate) const TOUCH_SLOP: f64 = 15.;

pub(crate) struct MembershipChange {
    pub before: Vec2,
    pub remaining: Vec2,
    pub moves_before_change: bool,
}

pub(crate) fn membership_change(
    previous: &[TouchPoint],
    points: &[TouchPoint],
    reported: Option<u32>,
) -> MembershipChange {
    let was_down = |id| previous.binary_search_by_key(&id, |point| point.id).is_ok();
    // The first Win32 notification identifies which contact set owns the moves in this frame.
    let moves_before_change = reported.is_some_and(|id| {
        was_down(id) && points.binary_search_by_key(&id, |point| point.id).is_ok()
    });
    let mut before = Vec2::ZERO;
    let mut remaining = Vec2::ZERO;
    if !previous.is_empty() && !points.is_empty() {
        for point in points.iter().filter(|point| was_down(point.id)) {
            let delta = point_delta(point.previous_position, point.position);
            if Some(point.id) == reported {
                before += delta;
            } else {
                remaining += delta;
            }
        }
        let remaining_count = if moves_before_change {
            previous.len()
        } else {
            points.len()
        };
        before /= previous.len() as f64;
        remaining /= remaining_count as f64;
    }
    MembershipChange {
        before,
        remaining,
        moves_before_change,
    }
}

/// If a move was reported before an up, it can recognize a pending pan using the old contacts.
pub(crate) fn scroll_before_lift(
    previous: &[TouchPoint],
    points: &[TouchPoint],
    reported: Option<u32>,
    before: Vec2,
) -> Option<Vec2> {
    if before == Vec2::ZERO {
        return None;
    }
    let moved = points.iter().find(|point| Some(point.id) == reported)?;
    let corrected = if previous.len() < 3 {
        previous
            .iter()
            .map(|point| {
                let position = if point.id == moved.id {
                    moved.position
                } else {
                    point.position
                };
                past_slop(point.origin, position)
            })
            .sum::<Vec2>()
            / previous.len() as f64
    } else {
        before
    };
    (corrected != Vec2::ZERO).then_some(corrected)
}

pub(crate) fn initial_scroll(
    points: &[TouchPoint],
    reported: Option<u32>,
    position: Vec2,
    raw: Vec2,
) -> Option<(Vec2, Vec2)> {
    if let [a, b] = points {
        let ordered = match reported {
            Some(id) if id == a.id => Some((a, b)),
            Some(id) if id == b.id => Some((b, a)),
            _ => None,
        };
        if let Some((first, other)) = ordered
            && first.position != first.previous_position
            && other.position != other.previous_position
        {
            // Chromium can recognize on the first move while the other contact is still at its
            // preceding position. The second move then scrolls at its full share of the delta.
            let delta = (past_slop(first.origin, first.position)
                + past_slop(other.origin, other.previous_position))
                * 0.5;
            if delta != Vec2::ZERO {
                let remaining = point_delta(other.previous_position, other.position) * 0.5;
                return Some((delta, position + remaining));
            }
        }
    }
    // Remove slop per finger before averaging. Three or more contacts already rule out a tap.
    let delta = if points.len() < 3 {
        points
            .iter()
            .map(|point| past_slop(point.origin, point.position))
            .sum::<Vec2>()
            / points.len().max(1) as f64
    } else {
        raw
    };
    (delta != Vec2::ZERO).then_some((delta, position))
}

fn past_slop(origin: (f32, f32), position: (f32, f32)) -> Vec2 {
    let offset = point_delta(origin, position);
    let distance = offset.hypot();
    if distance > TOUCH_SLOP {
        offset * ((distance - TOUCH_SLOP) / distance)
    } else {
        Vec2::ZERO
    }
}

pub(crate) fn point_delta(from: (f32, f32), to: (f32, f32)) -> Vec2 {
    Vec2::new(
        f64::from(from.0) - f64::from(to.0),
        f64::from(from.1) - f64::from(to.1),
    )
}
