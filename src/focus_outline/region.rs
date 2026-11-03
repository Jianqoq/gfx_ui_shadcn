//! Axis-aligned region union by y-sweep. Coordinate compression avoids a quadratic pixel grid.
use gfx_ui::lib::peniko::kurbo::{Point, Rect};
use std::collections::BTreeMap;
type Vertex = (usize, usize);
type Interval = (usize, usize);
struct Edge {
    from: Vertex,
    to: Vertex,
    used: bool,
}
fn canonical(v: f64) -> f64 {
    if v == 0. { 0. } else { v }
}
pub(super) fn contours(rects: &[Rect]) -> anyhow::Result<Vec<Vec<Point>>> {
    anyhow::ensure!(
        rects
            .iter()
            .all(|r| [r.x0, r.y0, r.x1, r.y1].into_iter().all(f64::is_finite)
                && r.x0 <= r.x1
                && r.y0 <= r.y1),
        "Outline fragments must be finite ordered rectangles"
    );
    let rects: Vec<_> = rects
        .iter()
        .filter(|r| r.width() > 0. && r.height() > 0.)
        .collect();
    if rects.is_empty() {
        return Ok(Vec::new());
    }
    let mut xs: Vec<_> = rects
        .iter()
        .flat_map(|r| [canonical(r.x0), canonical(r.x1)])
        .collect();
    let mut ys: Vec<_> = rects
        .iter()
        .flat_map(|r| [canonical(r.y0), canonical(r.y1)])
        .collect();
    xs.sort_by(f64::total_cmp);
    xs.dedup();
    ys.sort_by(f64::total_cmp);
    ys.dedup();
    let index = |axis: &[f64], value: f64| {
        axis.binary_search_by(|x| x.total_cmp(&canonical(value)))
            .expect("region coordinate belongs to its axis")
    };
    let mut events: BTreeMap<usize, Vec<(Interval, i32)>> = BTreeMap::new();
    for r in rects {
        let span = (index(&xs, r.x0), index(&xs, r.x1));
        events.entry(index(&ys, r.y0)).or_default().push((span, 1));
        events.entry(index(&ys, r.y1)).or_default().push((span, -1));
    }
    let mut active: BTreeMap<Interval, usize> = BTreeMap::new();
    let mut previous = Vec::new();
    let mut previous_y = 0;
    let mut edges = Vec::new();
    let mut edge = |from: Vertex, to: Vertex| {
        if from != to {
            edges.push(Edge {
                from,
                to,
                used: false,
            });
        }
    };
    for (y, changes) in events {
        for &(left, right) in &previous {
            edge((left, y), (left, previous_y));
            edge((right, previous_y), (right, y));
        }
        for (span, delta) in changes {
            if delta > 0 {
                *active.entry(span).or_default() += 1;
            } else {
                let count = active.get_mut(&span).expect("ending rectangle is active");
                *count -= 1;
                if *count == 0 {
                    active.remove(&span);
                }
            }
        }
        let mut current: Vec<Interval> = Vec::new();
        for &(left, right) in active.keys() {
            if let Some(last) = current.last_mut()
                && left <= last.1
            {
                last.1 = last.1.max(right);
            } else {
                current.push((left, right));
            }
        }
        for (left, right) in subtract(&current, &previous) {
            edge((left, y), (right, y));
        }
        for (left, right) in subtract(&previous, &current) {
            edge((right, y), (left, y));
        }
        previous = current;
        previous_y = y;
    }
    let mut outgoing: BTreeMap<Vertex, Vec<usize>> = BTreeMap::new();
    for (i, e) in edges.iter().enumerate() {
        outgoing.entry(e.from).or_default().push(i);
    }
    let mut result = Vec::new();
    for start in 0..edges.len() {
        if edges[start].used {
            continue;
        }
        let first = edges[start].from;
        let mut vertices = vec![first];
        let mut cursor = start;
        loop {
            edges[cursor].used = true;
            let end = edges[cursor].to;
            if end == first {
                break;
            }
            vertices.push(end);
            let incoming = direction(edges[cursor].from, end);
            cursor = outgoing
                .get(&end)
                .and_then(|candidates| {
                    candidates
                        .iter()
                        .copied()
                        .filter(|i| !edges[*i].used)
                        .min_by_key(|i| {
                            // Interior stays on the right. At a diagonal contact each region closes
                            // around itself instead of manufacturing a figure-eight boundary.
                            [1, 0, 3, 2][((direction(edges[*i].from, edges[*i].to) + 4 - incoming)
                                % 4) as usize]
                        })
                })
                .ok_or_else(|| anyhow::anyhow!("Outline region boundary is not closed"))?;
        }
        let count = vertices.len();
        let corners: Vec<_> = vertices
            .iter()
            .enumerate()
            .filter_map(|(i, &v)| {
                let a = vertices[(i + count - 1) % count];
                let b = vertices[(i + 1) % count];
                (!(a.0 == v.0 && v.0 == b.0 || a.1 == v.1 && v.1 == b.1))
                    .then_some(Point::new(xs[v.0], ys[v.1]))
            })
            .collect();
        anyhow::ensure!(
            corners.len() >= 4,
            "Outline region contains a degenerate contour"
        );
        result.push(corners);
    }
    Ok(result)
}
fn subtract(source: &[Interval], mask: &[Interval]) -> Vec<Interval> {
    let mut result = Vec::new();
    let mut first = 0;
    for &(left, right) in source {
        while first < mask.len() && mask[first].1 <= left {
            first += 1;
        }
        let mut cursor = left;
        for &(start, end) in &mask[first..] {
            if start >= right || cursor >= right {
                break;
            }
            if start > cursor {
                result.push((cursor, start.min(right)));
            }
            cursor = cursor.max(end).min(right);
        }
        if cursor < right {
            result.push((cursor, right));
        }
    }
    result
}
fn direction(a: Vertex, b: Vertex) -> u8 {
    if b.0 > a.0 {
        0
    } else if b.1 > a.1 {
        1
    } else if b.0 < a.0 {
        2
    } else {
        3
    }
}
