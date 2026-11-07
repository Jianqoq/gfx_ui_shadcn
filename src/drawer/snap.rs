//! Resolve typed CSS lengths against the measured viewport and choose a release target.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DrawerSnapPoint {
    Fraction(f32),
    Pixels(f32),
    Rem(f32),
}
impl DrawerSnapPoint {
    /// Base accepts numeric values up to one as fractions, and larger numbers as pixels.
    pub fn number(value: f32) -> Self {
        if value <= 1.0 {
            Self::Fraction(value)
        } else {
            Self::Pixels(value)
        }
    }
    fn height(self, viewport: f32, popup: f32) -> Option<f32> {
        let height = match self {
            Self::Fraction(value) if value.is_finite() => value.clamp(0.0, 1.0) * viewport,
            Self::Fraction(_) => return None,
            Self::Pixels(value) => value,
            Self::Rem(value) => value * 16.0,
        };
        height
            .is_finite()
            .then(|| height.clamp(0.0, viewport.min(popup)))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum DrawerInitialSnap {
    #[default]
    First,
    Full,
    Point(DrawerSnapPoint),
}
impl DrawerInitialSnap {
    pub(super) fn resolve(self, points: &[DrawerSnapPoint]) -> Option<DrawerSnapPoint> {
        match self {
            Self::First => points.first().copied(),
            Self::Full => None,
            Self::Point(point) => Some(point),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Point {
    value: DrawerSnapPoint,
    offset: f32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Stops {
    points: Vec<Point>,
    ordered: Vec<Point>,
    viewport: f32,
    popup: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Release {
    Return,
    Snap(DrawerSnapPoint),
    Close,
}
impl Stops {
    pub fn new(points: &[DrawerSnapPoint], viewport: f32, popup: f32) -> Self {
        if viewport <= 0.0 || popup <= 0.0 || points.is_empty() {
            return Self::default();
        }
        let mut resolved: Vec<Point> = Vec::new();
        for &value in points.iter().rev() {
            if let Some(height) = value.height(viewport, popup) {
                let offset = popup - height;
                if !resolved.iter().any(|p| (p.offset - offset).abs() <= 1.0) {
                    resolved.push(Point { value, offset });
                }
            }
        }
        resolved.reverse();
        let mut ordered = resolved.clone();
        ordered.sort_by(|a, b| a.offset.total_cmp(&b.offset));
        Self {
            points: resolved,
            ordered,
            viewport,
            popup,
        }
    }
    pub fn available(&self) -> bool {
        !self.points.is_empty()
    }
    pub fn offset(&self, active: Option<DrawerSnapPoint>) -> f32 {
        let Some(active) = active else { return 0.0 };
        self.points
            .iter()
            .find(|p| p.value == active)
            .or_else(|| {
                closest(
                    &self.points,
                    self.popup - active.height(self.viewport, self.popup)?,
                )
            })
            .map_or(0.0, |point| point.offset)
    }
    pub fn progress(&self, offset: f32, movement: f32) -> f32 {
        let Some((first, last)) = self.ordered.first().zip(self.ordered.last()) else {
            return 0.0;
        };
        let range = last.offset - first.offset;
        if range > 0.0 {
            ((offset - first.offset) / range).clamp(0.0, 1.0)
        } else {
            (movement / self.popup).clamp(0.0, 1.0)
        }
    }
    pub fn release(&self, current: f32, delta: f32, velocity: f32, sequential: bool) -> Release {
        let direction = if delta > 0.0 {
            1
        } else if delta < 0.0 {
            -1
        } else {
            0
        };
        let fast = velocity.abs() >= 0.5;
        let drag_target = (current + delta).clamp(0.0, self.popup);
        let (target, point) = if sequential {
            let Some(index) = closest_index(&self.ordered, current) else {
                return Release::Return;
            };
            let mut target = drag_target;
            if fast && direction as f32 * velocity > 0.0 {
                match index
                    .checked_add_signed(direction)
                    .and_then(|i| self.ordered.get(i))
                {
                    Some(adjacent) if (adjacent.offset - target) * direction as f32 > 0.0 => {
                        target = adjacent.offset;
                    }
                    None if direction > 0 => return Release::Close,
                    _ => {}
                }
            }
            (target, closest(&self.ordered, target))
        } else {
            if velocity >= 0.5 && delta > 0.0 {
                return Release::Close;
            }
            let projection = if fast {
                velocity.clamp(-4.0, 4.0) * 300.0
            } else {
                0.0
            };
            let target = (drag_target + projection).clamp(0.0, self.popup);
            (target, closest(&self.points, target))
        };
        point.map_or(Release::Return, |point| {
            if self.popup - target < (point.offset - target).abs() {
                Release::Close
            } else {
                Release::Snap(point.value)
            }
        })
    }
}

fn closest_index(points: &[Point], offset: f32) -> Option<usize> {
    // min_by keeps the first tie, preserving authored order or sorted sequence as appropriate.
    points
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            (a.offset - offset)
                .abs()
                .total_cmp(&(b.offset - offset).abs())
        })
        .map(|(index, _)| index)
}
fn closest(points: &[Point], offset: f32) -> Option<&Point> {
    closest_index(points, offset).map(|index| &points[index])
}

pub(super) fn dismiss_without_stop(
    extent: f32,
    delta: f32,
    velocity: f32,
    configured_stops: bool,
) -> bool {
    // Base delegates to the distance threshold when an authored list has no applicable stops.
    delta > 0.0 && (delta > (extent * 0.5).max(10.0) || (!configured_stops && velocity >= 0.5))
}

pub(super) fn dismiss_duration(remaining: f32, velocity: f32) -> u16 {
    if remaining <= 0.0 || velocity <= 0.2 {
        return 400;
    }
    let duration = (remaining / velocity.clamp(0.2, 4.0)).clamp(80.0, 360.0);
    (400.0 * (0.1 + (duration - 80.0) / 280.0 * 0.9)).round() as u16
}

#[cfg(test)]
mod tests {
    use super::*;
    use DrawerSnapPoint::{Fraction, Pixels, Rem};

    #[test]
    fn caps_in_viewport_units_and_deduplicates_last_occurrence() {
        let stops = Stops::new(
            &[
                Pixels(200.0),
                Fraction(0.9),
                Pixels(201.0),
                Rem(40.0),
                Pixels(f32::NAN),
            ],
            620.0,
            524.0,
        );
        assert_eq!(
            stops.points.iter().map(|p| p.value).collect::<Vec<_>>(),
            [Pixels(201.0), Rem(40.0)]
        );
        assert_eq!(stops.offset(Some(Pixels(200.0))), 323.0);
        assert_eq!(stops.offset(Some(Fraction(0.9))), 0.0);
        assert_eq!(stops.offset(None), 0.0);
        assert_eq!(DrawerSnapPoint::number(1.0), Fraction(1.0));
        assert_eq!(DrawerSnapPoint::number(2.0), Pixels(2.0));
        assert!(!Stops::new(&[Pixels(10.0)], 620.0, 0.0).available());
    }

    #[test]
    fn a_configured_list_without_applicable_stops_uses_the_distance_threshold() {
        assert!(dismiss_without_stop(384.0, 30.0, 0.5, false));
        assert!(!dismiss_without_stop(384.0, 30.0, 0.5, true));
        assert!(!dismiss_without_stop(384.0, 192.0, 2.0, true));
        assert!(dismiss_without_stop(384.0, 193.0, 0.0, true));
        assert!(!dismiss_without_stop(30.0, -3.0, 4.0, false));
    }

    #[test]
    fn distinguishes_distance_projection_sequential_advance_and_dismissal() {
        let points = [Pixels(160.0), Pixels(340.0), Fraction(1.0)];
        let stops = Stops::new(&points, 620.0, 524.0);
        assert_eq!(
            stops.release(364.0, -110.0, 0.0, false),
            Release::Snap(points[1])
        );
        assert_eq!(
            stops.release(364.0, -25.0, -1.5, false),
            Release::Snap(points[2])
        );
        assert_eq!(
            stops.release(364.0, -25.0, -1.5, true),
            Release::Snap(points[1])
        );
        assert_eq!(
            stops.release(184.0, 25.0, 1.5, true),
            Release::Snap(points[0])
        );
        assert_eq!(stops.release(184.0, 25.0, 1.5, false), Release::Close);
        assert_eq!(stops.release(364.0, 25.0, 1.5, true), Release::Close);
        assert_eq!(
            stops.release(364.0, 80.0, 0.0, false),
            Release::Snap(points[0])
        );
        assert_eq!(stops.release(364.0, 81.0, 0.0, false), Release::Close);
        assert_eq!(dismiss_duration(100.0, 0.1), 400);
        assert_eq!(dismiss_duration(100.0, 10.0), 40);
    }
}
