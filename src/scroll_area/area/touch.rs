//! Direct panning uses the contact's original physical scroll route.
use crate::{
    direction::Direction,
    scroll_area::{
        ScrollAreaContext, ScrollAreaSnapshot,
        geometry::round_scroll_offset,
        nesting::{ScrollViewports, TouchViewport},
    },
};
use gfx_ui::{
    build::BuildContext,
    ids::ElementId,
    interaction::{TouchObserver, TouchPhase, TouchPoint, WindowTouch},
    lib::peniko::kurbo::Vec2,
};
use smallvec::SmallVec;
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
    time::Duration,
};

mod velocity;
use velocity::ContactVelocity;

const TOUCH_SLOP: f64 = 15.;
const RAIL_RATIO: f64 = 1.25;
const RAIL_CHANNEL: f64 = TOUCH_SLOP * 1.5 * 3.;

pub(super) struct TouchPan {
    observer: TouchObserver,
    registry: Weak<ScrollViewports>,
    owner: ElementId,
    window: Rc<Cell<Option<(f32, f32)>>>,
    gesture: Rc<RefCell<Option<Pan>>>,
}

impl TouchPan {
    pub fn install(ctx: &mut BuildContext, owner: ElementId) -> gfx_ui::errors::Result<Self> {
        let scroll_viewports = ScrollViewports::window(ctx);
        let registry = scroll_viewports.clone();
        let gesture = Rc::new(RefCell::<Option<Pan>>::new(None));
        let input = gesture.clone();
        let window: Rc<Cell<Option<(f32, f32)>>> = Rc::default();
        let window_size = window.clone();
        let observer = ctx.touch_sequence_observer(owner, move |event| {
            let position = touch_position(event);
            let time = event.sample_time();
            match event.phase {
                TouchPhase::Started => {
                    let route = registry.upgrade().and_then(|registry| {
                        if registry.interrupt_touch_fling() {
                            // Chromium consumes the touch used to stop a running fling. The
                            // next contact can activate normally or start a new pan.
                            event.contact().claim();
                        }
                        registry.touch_route(owner, event.origin_path())
                    });
                    input.replace(route.map(|route| {
                        Pan::new(position, route, time, event.points(), event.reported_id())
                    }));
                }
                TouchPhase::Moved => {
                    // Release the gesture borrow before scroll observers can change visibility.
                    let movement = {
                        let mut input = input.borrow_mut();
                        let Some(pan) = input.as_mut() else {
                            return Ok(());
                        };
                        // Win32 delivers the primary contact before the sequence frame. A Drawer
                        // that took the contact at its dismissal edge owns the rest of this pan.
                        if let Some(registry) = registry.upgrade()
                            && registry.drawer_owns_touch()
                        {
                            input.take();
                            registry.end_touch_pan(owner);
                            return Ok(());
                        }
                        if event.contacts_changed() {
                            let pending_lift = pan.pending_contact_lifted(event.points());
                            let movement = pan.change_contacts(
                                position,
                                time,
                                event.points(),
                                event.reported_id(),
                                event.released_ids(),
                                pending_lift,
                            );
                            if pending_lift && movement.is_none() {
                                input.take();
                            }
                            movement
                        } else {
                            pan.update(position, time, event.points(), event.reported_id())
                        }
                    };
                    if let Some(movement) = movement {
                        if movement.claim {
                            event.contact().claim();
                            if let Some(registry) = registry.upgrade() {
                                registry.begin_touch_pan(owner);
                            }
                        }
                        if let Some((context, offset)) = movement.scroll {
                            context.viewport_motion().cancel();
                            context.0.activity.input()?;
                            context.scroll_to(offset.0, offset.1)?;
                        }
                    }
                }
                TouchPhase::Ended => {
                    let pan = input.take();
                    if let Some(registry) = registry.upgrade() {
                        registry.end_touch_pan(owner);
                        if let Some(Release {
                            context,
                            origin,
                            velocity,
                        }) = pan.and_then(|pan| pan.release(time, event.released_ids()))
                        {
                            registry.start_touch_fling(
                                &context,
                                origin,
                                velocity,
                                window_size.get(),
                            )?;
                        }
                    }
                }
                TouchPhase::Cancelled => {
                    input.replace(None);
                    if let Some(registry) = registry.upgrade() {
                        registry.end_touch_pan(owner);
                    }
                }
            }
            Ok(())
        })?;
        Ok(Self {
            observer,
            registry: scroll_viewports,
            owner,
            gesture,
            window,
        })
    }

    pub fn prepare(&self, enabled: bool, window: Option<(f32, f32)>) {
        self.window.set(window);
        if !enabled
            && self.gesture.take().is_some()
            && let Some(registry) = self.registry.upgrade()
        {
            registry.end_touch_pan(self.owner);
        }
        self.observer.set_enabled(enabled);
    }
}

fn touch_position(event: WindowTouch<'_>) -> Vec2 {
    Vec2::new(f64::from(event.position.0), f64::from(event.position.1))
}

#[derive(Clone, Copy, Default)]
enum Rail {
    #[default]
    Pending,
    Free,
    Horizontal(Vec2),
    Vertical(Vec2),
}

impl Rail {
    fn observe(&mut self, total: Vec2) {
        let (x, y) = (total.x.abs(), total.y.abs());
        if matches!(self, Self::Pending) && total.hypot2() > TOUCH_SLOP * TOUCH_SLOP {
            if x > y * RAIL_RATIO && y < 2. * TOUCH_SLOP {
                *self = Self::Horizontal(Vec2::ZERO);
            } else if y > x * RAIL_RATIO && x < 2. * TOUCH_SLOP {
                *self = Self::Vertical(Vec2::ZERO);
            } else if x > 2. * TOUCH_SLOP && y > 2. * TOUCH_SLOP {
                *self = Self::Free;
            }
        }
    }

    fn constrain(&mut self, delta: Vec2) -> Vec2 {
        let (accumulated, horizontal) = match self {
            Self::Horizontal(distances) => (distances, true),
            Self::Vertical(distances) => (distances, false),
            _ => return delta,
        };
        *accumulated += Vec2::new(delta.x.abs(), delta.y.abs());
        let (main, cross) = if horizontal {
            (accumulated.x, accumulated.y)
        } else {
            (accumulated.y, accumulated.x)
        };
        if cross > RAIL_CHANNEL {
            *self = Self::Free;
            return delta;
        }
        if main > RAIL_CHANNEL {
            *accumulated = Vec2::ZERO;
        }
        if horizontal {
            Vec2::new(delta.x, 0.)
        } else {
            Vec2::new(0., delta.y)
        }
    }
}

#[derive(Clone, Copy)]
struct DirectionContact {
    id: u32,
    down: (f32, f32),
}

struct Pan {
    direction_contact: Option<DirectionContact>,
    previous: Vec2,
    recognized: bool,
    rail: Rail,
    route: Vec<TouchViewport>,
    target: Option<usize>,
    drag_position: Option<DragPosition>,
    velocity: ContactVelocity,
    contacts: SmallVec<[TouchPoint; 2]>,
}

struct Movement {
    claim: bool,
    scroll: Option<(ScrollAreaContext, (f32, f32))>,
}

struct Release {
    context: ScrollAreaContext,
    origin: [f64; 2],
    velocity: [f64; 2],
}

impl Pan {
    fn new(
        origin: Vec2,
        route: Vec<TouchViewport>,
        time: Option<Duration>,
        points: &[TouchPoint],
        first_notification: Option<u32>,
    ) -> Self {
        let mut velocity = ContactVelocity::default();
        velocity.record_arrivals(time, &[], points, first_notification, false);
        let direction_contact = points
            .iter()
            .find(|point| Some(point.id) == first_notification)
            .or_else(|| points.first())
            .map(|point| DirectionContact {
                id: point.id,
                down: point.origin,
            });
        Self {
            direction_contact,
            previous: origin,
            recognized: false,
            rail: Rail::Pending,
            route,
            target: None,
            drag_position: None,
            velocity,
            contacts: SmallVec::from_slice(points),
        }
    }

    fn pending_contact_lifted(&self, points: &[TouchPoint]) -> bool {
        !self.recognized
            && self.contacts.iter().any(|contact| {
                points
                    .binary_search_by_key(&contact.id, |point| point.id)
                    .is_err()
            })
    }

    fn change_contacts(
        &mut self,
        position: Vec2,
        time: Option<Duration>,
        points: &[TouchPoint],
        reported_id: Option<u32>,
        released: &[u32],
        pending_lift: bool,
    ) -> Option<Movement> {
        let was_down = |id| {
            self.contacts
                .binary_search_by_key(&id, |contact| contact.id)
                .is_ok()
        };
        // The first native notification identifies whether the existing contacts moved
        // before or after the membership change. Chromium keeps that group together.
        let moves_before_change = reported_id.is_some_and(|id| {
            was_down(id) && points.binary_search_by_key(&id, |point| point.id).is_ok()
        });
        let mut before = Vec2::ZERO;
        let mut remaining = Vec2::ZERO;
        if (self.recognized || pending_lift) && !self.contacts.is_empty() && !points.is_empty() {
            for point in points.iter().filter(|point| was_down(point.id)) {
                let delta = point_delta(point.previous_position, point.position);
                if Some(point.id) == reported_id {
                    before += delta;
                } else {
                    remaining += delta;
                }
            }
            let remaining_count = if moves_before_change {
                self.contacts.len()
            } else {
                points.len()
            };
            before /= self.contacts.len() as f64;
            remaining /= remaining_count as f64;
        }
        let first_delta = if pending_lift {
            if before == Vec2::ZERO {
                return None;
            }
            // The browser retires an unrecognized pan at pointer-up. Check whether
            // the preceding move already started it with the old contact set.
            let moved = points.iter().find(|point| Some(point.id) == reported_id)?;
            let corrected = if self.contacts.len() < 3 {
                self.contacts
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
                    / self.contacts.len() as f64
            } else {
                before
            };
            if corrected == Vec2::ZERO {
                return None;
            }
            corrected
        } else {
            before
        };
        self.velocity.change_contacts(
            time,
            &self.contacts,
            points,
            reported_id,
            moves_before_change,
            released,
        );
        let mut frame_delta = Vec2::ZERO;
        if first_delta != Vec2::ZERO {
            self.observe_direction(points, reported_id, true);
            frame_delta += self.rail.constrain(first_delta);
        }
        if pending_lift {
            self.start_scrolling(frame_delta);
        }

        if remaining != Vec2::ZERO {
            self.observe_direction(points, None, moves_before_change);
            frame_delta += self.rail.constrain(remaining);
        }
        self.set_contacts(points);
        self.previous = position;
        if frame_delta == Vec2::ZERO && !pending_lift {
            return None;
        }
        Some(Movement {
            claim: pending_lift,
            scroll: self.scroll_by(frame_delta),
        })
    }

    fn set_contacts(&mut self, points: &[TouchPoint]) {
        self.contacts.clear();
        self.contacts.extend_from_slice(points);
    }

    fn observe_direction(
        &mut self,
        points: &[TouchPoint],
        first_notification: Option<u32>,
        before_change: bool,
    ) {
        if !matches!(self.rail, Rail::Pending) {
            return;
        }
        // Chromium snaps from the leading pointer's displacement from the original down.
        // The centroid and each contact's slop still determine the scroll displacement.
        if let Some(contact) = self.direction_contact {
            if let Some(point) = points.iter().find(|point| point.id == contact.id) {
                let position = if first_notification.is_some_and(|id| id != contact.id) {
                    point.previous_position
                } else {
                    point.position
                };
                self.rail.observe(point_delta(contact.down, position));
                return;
            }
            if before_change
                && let Some(point) = self.contacts.iter().find(|point| point.id == contact.id)
            {
                self.rail.observe(point_delta(contact.down, point.position));
                return;
            }
        }
        if let Some(point) = points.first() {
            let down = self
                .direction_contact
                .map_or(point.origin, |contact| contact.down);
            self.direction_contact = Some(DirectionContact { id: point.id, down });
            self.rail.observe(point_delta(down, point.position));
        }
    }

    fn update(
        &mut self,
        position: Vec2,
        time: Option<Duration>,
        points: &[TouchPoint],
        reported_id: Option<u32>,
    ) -> Option<Movement> {
        self.velocity.record_moves(time, points, reported_id);
        self.set_contacts(points);
        let raw = std::mem::replace(&mut self.previous, position) - position;
        let claim = !self.recognized;
        let (delta, first_position) = if claim {
            let Some(first) = initial_scroll(points, reported_id, position, raw) else {
                self.observe_direction(points, None, false);
                return None;
            };
            first
        } else {
            (raw, position)
        };
        let split = first_position != position;
        self.observe_direction(points, if split { reported_id } else { None }, false);
        let delta = self.rail.constrain(delta);
        // Chromium applies the scroll updates sharing a frame together. Its first
        // update still decides which viewport owns the gesture.
        let frame_delta = if split {
            self.observe_direction(points, None, false);
            delta + self.rail.constrain(first_position - position)
        } else {
            delta
        };
        if claim {
            self.start_scrolling(delta);
        }
        Some(Movement {
            claim,
            scroll: self.scroll_by(frame_delta),
        })
    }

    fn start_scrolling(&mut self, delta: Vec2) {
        self.recognized = true;
        // A nested viewport that is already at its boundary can yield to its parent.
        // Once this gesture selects a viewport, reaching another boundary keeps that owner.
        self.target = self.route.iter().position(|viewport| {
            viewport
                .context()
                .and_then(|context| context.snapshot().ok())
                .is_some_and(|snapshot| {
                    let [x, y] = DragPosition::after(snapshot, None, delta).raw;
                    let (offset_x, offset_y) = snapshot.offset;
                    x != f64::from(offset_x) || y != f64::from(offset_y)
                })
        });
    }

    fn scroll_by(&mut self, delta: Vec2) -> Option<(ScrollAreaContext, (f32, f32))> {
        let context = self.route[self.target?].context()?;
        let snapshot = context.snapshot().ok()?;
        let position = DragPosition::after(snapshot, self.drag_position, delta);
        self.drag_position = Some(position);
        Some((context, position.presented))
    }

    fn release(self, time: Option<Duration>, released: &[u32]) -> Option<Release> {
        let context = self.route[self.target?].context()?;
        let mut velocity = -self.velocity.release(time, released)?;
        match self.rail {
            Rail::Horizontal(_) => velocity.y = 0.,
            Rail::Vertical(_) => velocity.x = 0.,
            Rail::Pending | Rail::Free => {}
        }
        let snapshot = context.snapshot().ok()?;
        if snapshot.direction == Direction::Rtl {
            velocity.x = -velocity.x;
        }
        Some(Release {
            context,
            origin: DragPosition::origin(snapshot, self.drag_position),
            velocity: [velocity.x, velocity.y],
        })
    }
}

fn initial_scroll(
    points: &[TouchPoint],
    reported_id: Option<u32>,
    position: Vec2,
    raw: Vec2,
) -> Option<(Vec2, Vec2)> {
    if let [a, b] = points {
        let ordered = match reported_id {
            Some(id) if id == a.id => Some((a, b)),
            Some(id) if id == b.id => Some((b, a)),
            _ => None,
        };
        if let Some((first, other)) = ordered
            && first.position != first.previous_position
            && other.position != other.previous_position
        {
            // Chromium can start on the first pointer notification while the other
            // contact is still at its preceding position. Its move then scrolls normally.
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

fn point_delta(from: (f32, f32), to: (f32, f32)) -> Vec2 {
    Vec2::new(
        f64::from(from.0) - f64::from(to.0),
        f64::from(from.1) - f64::from(to.1),
    )
}

#[derive(Clone, Copy)]
struct DragPosition {
    raw: [f64; 2],
    presented: (f32, f32),
    direction: Direction,
}

impl DragPosition {
    fn origin(snapshot: ScrollAreaSnapshot, previous: Option<Self>) -> [f64; 2] {
        let (x, y) = snapshot.offset;
        let mut origin = [f64::from(x), f64::from(y)];
        if let Some(previous) = previous {
            // Keep the fractional position for the fling as well as later drag moves.
            // A scroll that has since moved an axis takes precedence on that axis.
            if x == previous.presented.0 && snapshot.direction == previous.direction {
                origin[0] = previous.raw[0];
            }
            if y == previous.presented.1 {
                origin[1] = previous.raw[1];
            }
        }
        origin
    }

    fn after(snapshot: ScrollAreaSnapshot, previous: Option<Self>, delta: Vec2) -> Self {
        let [x, y] = Self::origin(snapshot, previous);
        let (max_x, max_y) = snapshot.maximum();
        let (offset_x, offset_y) = snapshot.offset;
        let sign = if snapshot.direction == Direction::Rtl {
            -1.
        } else {
            1.
        };
        let apply = |origin: f64, offset: f32, max: f32, delta: f64, sign: f64| {
            let max = f64::from(max);
            let raw = (origin + delta * sign).clamp(0., max);
            let presented = if delta == 0. {
                offset
            } else {
                (round_scroll_offset(raw * sign) * sign).clamp(0., max) as f32
            };
            (raw, presented)
        };
        let (x, presented_x) = apply(x, offset_x, max_x, delta.x, sign);
        let (y, presented_y) = apply(y, offset_y, max_y, delta.y, 1.);
        Self {
            raw: [x, y],
            presented: (presented_x, presented_y),
            direction: snapshot.direction,
        }
    }
}

#[cfg(test)]
mod tests;
