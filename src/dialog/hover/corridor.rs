//! Direct geometry translation of the pinned Base UI safePolygon (MIT), without DOM objects.
use crate::anchored::{AnchorRect, Side};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Outcome {
    Keep,
    Wait,
    Close,
}
#[derive(Clone, Copy)]
pub(super) struct Sample {
    pub point: (f64, f64),
    pub time: f64,
    pub leave: bool,
    pub over_reference: bool,
    pub over_popup: bool,
    pub related_popup: bool,
}
pub(super) struct Corridor {
    origin: (f64, f64),
    side: Side,
    landed: bool,
    last: Option<(f64, f64, f64)>,
}
impl Corridor {
    pub fn new(origin: (f64, f64), side: Side) -> Self {
        Self {
            origin,
            side,
            landed: false,
            last: None,
        }
    }
    pub fn sample(&mut self, a: AnchorRect, b: AnchorRect, s: Sample) -> Outcome {
        use Outcome::*;
        if s.over_popup {
            self.landed = true;
            if !s.leave {
                return Keep;
            }
        }
        if s.over_reference {
            self.landed = false;
            if !s.leave {
                self.landed = true;
                return Keep;
            }
        }
        if s.leave && s.related_popup {
            return Keep;
        }
        let (x, y) = self.origin;
        let (px, py) = s.point;
        let right = b.x + b.width;
        let bottom = b.y + b.height;
        let ar = a.x + a.width;
        let ab = a.y + a.height;
        let from_right = x > b.x + b.width / 2.0;
        let from_bottom = y > b.y + b.height / 2.0;
        let wider = b.width > a.width;
        let taller = b.height > a.height;
        if match self.side {
            Side::Top => y >= ab - 1.0,
            Side::Bottom => y <= a.y + 1.0,
            Side::Left => x >= ar - 1.0,
            Side::Right => x <= a.x + 1.0,
            _ => false,
        } {
            return Close;
        }
        let left = if wider { a.x } else { b.x };
        let right_common = if wider { ar } else { right };
        let top = if taller { a.y } else { b.y };
        let bottom_common = if taller { ab } else { bottom };
        let trough = match self.side {
            Side::Top => rect(s.point, (left, a.y + 1.0), (right_common, bottom - 1.0)),
            Side::Bottom => rect(s.point, (left, b.y + 1.0), (right_common, ab - 1.0)),
            Side::Left => rect(s.point, (right - 1.0, bottom_common), (a.x + 1.0, top)),
            Side::Right => rect(s.point, (ar - 1.0, bottom_common), (b.x + 1.0, top)),
            _ => false,
        };
        if trough {
            return Keep;
        }
        if self.landed && !rect(s.point, (a.x, a.y), (ar, ab)) {
            return Close;
        }
        if !s.leave {
            let slow = self.last.is_some_and(|(lx, ly, lt)| {
                let dt = s.time - lt;
                dt != 0.0 && (px - lx).powi(2) + (py - ly).powi(2) < dt * dt * 0.01
            });
            self.last = Some((px, py, s.time));
            if slow {
                return Close;
            }
        }
        let polygon = match self.side {
            Side::Top | Side::Bottom => {
                let offset = if wider { 0.25 } else { 2.0 };
                let one = if wider || from_right {
                    x + offset
                } else {
                    x - offset
                };
                let two = if wider { x - offset } else { one };
                let cy = if self.side == Side::Top {
                    y + 1.5
                } else {
                    y - 0.5
                };
                let near = if self.side == Side::Top {
                    bottom - 0.5
                } else {
                    b.y + 0.5
                };
                let far = if self.side == Side::Top { b.y } else { bottom };
                [
                    (one, cy),
                    (two, cy),
                    (b.x, if from_right || wider { near } else { far }),
                    (right, if !from_right || wider { near } else { far }),
                ]
            }
            Side::Left | Side::Right => {
                let offset = if taller { 0.25 } else { 2.0 };
                let one = if taller || from_bottom {
                    y + offset
                } else {
                    y - offset
                };
                let two = if taller { y - offset } else { one };
                let cx = if self.side == Side::Left {
                    x + 1.5
                } else {
                    x - 0.5
                };
                let near = if self.side == Side::Left {
                    right - 0.5
                } else {
                    b.x + 0.5
                };
                let far = if self.side == Side::Left { b.x } else { right };
                let ct = if from_bottom || taller { near } else { far };
                let cb = if !from_bottom || taller { near } else { far };
                if self.side == Side::Left {
                    [(ct, b.y), (cb, bottom), (cx, one), (cx, two)]
                } else {
                    [(cx, one), (cx, two), (ct, b.y), (cb, bottom)]
                }
            }
            _ => return Close,
        };
        if !quad(s.point, polygon) {
            Close
        } else if !self.landed {
            Wait
        } else {
            Keep
        }
    }
}
fn rect(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> bool {
    p.0 >= a.0.min(b.0) && p.0 <= a.0.max(b.0) && p.1 >= a.1.min(b.1) && p.1 <= a.1.max(b.1)
}
fn quad(p: (f64, f64), v: [(f64, f64); 4]) -> bool {
    let mut inside = false;
    for i in 0..4 {
        let a = v[i];
        let b = v[(i + 1) % 4];
        if (a.1 >= p.1) != (b.1 >= p.1) && p.0 <= (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0 {
            inside = !inside;
        }
    }
    inside
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matches_all_pinned_safe_polygon_paths_and_cursor_speed_decisions() {
        let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!(
            "../../../tests/fixtures/hover-corridor-cases.json"
        ))
        .unwrap();
        assert_eq!(cases.len(), 2520);
        let read = |v: &serde_json::Value| AnchorRect {
            x: v["x"].as_f64().unwrap(),
            y: v["y"].as_f64().unwrap(),
            width: v["width"].as_f64().unwrap(),
            height: v["height"].as_f64().unwrap(),
        };
        for (i, c) in cases.iter().enumerate() {
            let side = match c["side"].as_str().unwrap() {
                "top" => Side::Top,
                "right" => Side::Right,
                "bottom" => Side::Bottom,
                _ => Side::Left,
            };
            let mut corridor = Corridor::new(
                (
                    c["origin"][0].as_f64().unwrap(),
                    c["origin"][1].as_f64().unwrap(),
                ),
                side,
            );
            for (step, (s, e)) in c["steps"]
                .as_array()
                .unwrap()
                .iter()
                .zip(c["expected"].as_array().unwrap())
                .enumerate()
            {
                let actual = corridor.sample(
                    read(&c["anchor"]),
                    read(&c["popup"]),
                    Sample {
                        point: (
                            s["point"][0].as_f64().unwrap(),
                            s["point"][1].as_f64().unwrap(),
                        ),
                        time: s["time"].as_f64().unwrap(),
                        leave: s["leave"].as_bool().unwrap(),
                        over_reference: s["over"] == "reference",
                        over_popup: s["over"] == "floating",
                        related_popup: s["relatedFloating"].as_bool().unwrap(),
                    },
                );
                let expected = if e["closed"] == true {
                    Outcome::Close
                } else if e["wait"] == true {
                    Outcome::Wait
                } else {
                    Outcome::Keep
                };
                assert_eq!(actual, expected, "path {i} step {step}: {c}");
            }
        }
    }
}
