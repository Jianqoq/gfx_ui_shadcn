use crate::chart::ChartCurve;
use gfx_ui::lib::peniko::kurbo::{Arc, BezPath, Point, Vec2};

pub(super) fn curve(path: &mut BezPath, points: &[Point], kind: ChartCurve, connect: bool) {
    let Some(first) = points.first() else {
        return;
    };
    if connect {
        path.line_to(*first);
    } else {
        path.move_to(*first);
    }
    if kind == ChartCurve::Linear || points.len() < 3 || points[0].x == points[1].x {
        for &point in &points[1..] {
            path.line_to(point);
        }
        return;
    }
    let slope = |a: Point, b: Point| (b.y - a.y) / (b.x - a.x);
    let tangent = |a: Point, b: Point, c: Point| {
        let h0 = b.x - a.x;
        let h1 = c.x - b.x;
        let s0 = slope(a, b);
        let s1 = slope(b, c);
        let p = (s0 * h1 + s1 * h0) / (h0 + h1);
        (s0.signum() + s1.signum()) * s0.abs().min(s1.abs()).min(0.5 * p.abs())
    };
    let mut previous = tangent(points[0], points[1], points[2]);
    let mut incoming = (3.0 * slope(points[0], points[1]) - previous) / 2.0;
    for (index, pair) in points.windows(2).enumerate() {
        let [from, to] = [pair[0], pair[1]];
        let outgoing = if index == 0 {
            previous
        } else if let Some(&next) = points.get(index + 2) {
            tangent(from, to, next)
        } else {
            (3.0 * slope(from, to) - incoming) / 2.0
        };
        let dx = (to.x - from.x) / 3.0;
        path.curve_to(
            Point::new(from.x + dx, from.y + dx * incoming),
            Point::new(to.x - dx, to.y - dx * outgoing),
            to,
        );
        previous = outgoing;
        incoming = previous;
    }
}

pub(super) fn polar(center: Point, radius: f64, degrees: f64) -> Point {
    let (sin, cos) = degrees.to_radians().sin_cos();
    center + Vec2::new(radius * cos, -radius * sin)
}

pub(super) fn sector(center: Point, inner: f64, outer: f64, start: f64, sweep: f64) -> BezPath {
    let mut path = BezPath::new();
    path.move_to(polar(center, outer, start));
    append_arc(&mut path, center, outer, start, sweep);
    if inner > 0.0 {
        path.line_to(polar(center, inner, start + sweep));
        append_arc(&mut path, center, inner, start + sweep, -sweep);
    } else {
        path.line_to(center);
    }
    path.close_path();
    path
}

fn append_arc(path: &mut BezPath, center: Point, radius: f64, start: f64, sweep: f64) {
    let arc = Arc::new(
        center,
        Vec2::new(radius, radius),
        -start.to_radians(),
        -sweep.to_radians(),
        0.0,
    );
    path.extend(arc.append_iter(0.002));
}
