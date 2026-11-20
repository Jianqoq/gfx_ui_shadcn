//! Closed orthogonal contours become the rounded paths used by a native auto outline.
use super::CORNER_RADIUS;
use gfx_ui::{
    elements::{IconPath, IconPathCommand as Cmd},
    lib::peniko::kurbo::{Point, Rect},
};
pub(super) fn rounded(contours: &[Vec<Point>]) -> IconPath {
    if contours.len() == 1 && contours[0].len() == 4 {
        let p = &contours[0];
        let bounds = p
            .iter()
            .fold(Rect::new(p[0].x, p[0].y, p[0].x, p[0].y), |r, p| {
                r.union_pt(*p)
            });
        return rectangle(bounds);
    }
    let mut commands = Vec::new();
    for contour in contours {
        let count = contour.len();
        let steps: Vec<_> = (0..count)
            .map(|i| {
                let delta = contour[(i + 1) % count] - contour[i];
                let length = delta.hypot();
                delta * (CORNER_RADIUS.min(length * 0.5) / length)
            })
            .collect();
        let start = contour[0] + steps[0];
        commands.push(Cmd::MoveTo {
            x: start.x,
            y: start.y,
        });
        for i in 0..count {
            let next = (i + 1) % count;
            let end = contour[next] - steps[i];
            commands.push(Cmd::LineTo { x: end.x, y: end.y });
            let after = contour[next] + steps[next];
            commands.push(Cmd::QuadTo {
                cx: contour[next].x,
                cy: contour[next].y,
                x: after.x,
                y: after.y,
            });
        }
        commands.push(Cmd::Close);
    }
    IconPath::new(commands)
}
fn rectangle(r: Rect) -> IconPath {
    let radius = CORNER_RADIUS.min(r.width() * 0.5).min(r.height() * 0.5);
    let k = radius * (4. * (2_f64.sqrt() - 1.) / 3.);
    IconPath::new(vec![
        Cmd::MoveTo {
            x: r.x0 + radius,
            y: r.y0,
        },
        Cmd::LineTo {
            x: r.x1 - radius,
            y: r.y0,
        },
        Cmd::CubicTo {
            cx1: r.x1 - radius + k,
            cy1: r.y0,
            cx2: r.x1,
            cy2: r.y0 + radius - k,
            x: r.x1,
            y: r.y0 + radius,
        },
        Cmd::LineTo {
            x: r.x1,
            y: r.y1 - radius,
        },
        Cmd::CubicTo {
            cx1: r.x1,
            cy1: r.y1 - radius + k,
            cx2: r.x1 - radius + k,
            cy2: r.y1,
            x: r.x1 - radius,
            y: r.y1,
        },
        Cmd::LineTo {
            x: r.x0 + radius,
            y: r.y1,
        },
        Cmd::CubicTo {
            cx1: r.x0 + radius - k,
            cy1: r.y1,
            cx2: r.x0,
            cy2: r.y1 - radius + k,
            x: r.x0,
            y: r.y1 - radius,
        },
        Cmd::LineTo {
            x: r.x0,
            y: r.y0 + radius,
        },
        Cmd::CubicTo {
            cx1: r.x0,
            cy1: r.y0 + radius - k,
            cx2: r.x0 + radius - k,
            cy2: r.y0,
            x: r.x0 + radius,
            y: r.y0,
        },
        Cmd::Close,
    ])
}
