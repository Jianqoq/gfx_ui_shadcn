//! Convert committed direct-child boxes to explicit and implicit resize targets.
use super::ResizableOrientation;
use gfx_ui::{
    ids::ElementId,
    lib::peniko::kurbo::{Affine, Point, Rect},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Panel,
    Handle,
    Static,
}
#[derive(Clone, Copy)]
pub(super) struct ChildBox {
    pub id: ElementId,
    pub kind: Kind,
    pub rect: Rect,
}
#[derive(Clone, Copy, Debug)]
pub(super) struct Target {
    pub pivot: usize,
    pub handle: Option<ElementId>,
    rect: Rect,
}
#[derive(Default)]
pub(super) struct Geometry {
    pub(super) orientation: ResizableOrientation,
    pub inverse: Option<Affine>,
    pub extent: f64,
    pub targets: Vec<Target>,
}
impl Geometry {
    pub fn targets(&mut self, children: &[ChildBox], orientation: ResizableOrientation) {
        self.orientation = orientation;
        let vertical = orientation == ResizableOrientation::Vertical;
        self.targets.clear();
        let mut prior = None::<(usize, &ChildBox)>;
        let mut panel_count = 0;
        for (index, child) in children.iter().enumerate() {
            if child.kind != Kind::Panel {
                continue;
            }
            if let Some((previous, panel)) = prior {
                let between = &children[previous + 1..index];
                let pivot = panel_count - 1;
                let mut handles = between.iter().filter(|c| c.kind == Kind::Handle);
                let first = handles.next();
                let extra = handles.next();
                let static_content = between.iter().any(|c| c.kind == Kind::Static);
                let (a, b) = (panel.rect, child.rect);
                let edges = if vertical {
                    [
                        Rect::new(a.x0, a.y1, a.x1, a.y1),
                        Rect::new(b.x0, b.y0, b.x1, b.y0),
                    ]
                } else {
                    [
                        Rect::new(a.x1, a.y0, a.x1, a.y1),
                        Rect::new(b.x0, b.y0, b.x0, b.y1),
                    ]
                };
                for handle in first.into_iter().chain(extra).chain(handles) {
                    self.targets.push(Target {
                        pivot,
                        handle: Some(handle.id),
                        rect: handle.rect,
                    });
                }
                let mut add_edge = |rect| {
                    self.targets.push(Target {
                        pivot,
                        handle: None,
                        rect,
                    })
                };
                match (first, extra, static_content) {
                    (None, _, false) => add_edge(if vertical {
                        Rect::new(b.x0, a.y1, b.x1, b.y0)
                    } else {
                        Rect::new(a.x1, b.y0, b.x0, b.y1)
                    }),
                    (None, _, true) => edges.into_iter().for_each(add_edge),
                    (Some(handle), None, true) => {
                        let point = handle.rect.center();
                        let distance = |edge: Rect| {
                            let center = edge.center();
                            if vertical {
                                (point.y - center.y).abs()
                            } else {
                                (point.x - center.x).abs()
                            }
                        };
                        add_edge(if distance(edges[0]) <= distance(edges[1]) {
                            edges[1]
                        } else {
                            edges[0]
                        });
                    }
                    _ => {}
                }
            }
            prior = Some((index, child));
            panel_count += 1;
        }
    }

    pub fn hit(&self, (x, y): (f32, f32), size: f32) -> Option<Target> {
        let point = self.inverse? * Point::new(f64::from(x), f64::from(y));
        let min = f64::from(size);
        let horizontal = self.orientation == ResizableOrientation::Horizontal;
        // The source resolves equal distances in expanded axis bounds to the later
        // region. Measuring the painted 1px rules instead picks the wrong handle
        // when a collapsed pane places two expanded targets on top of each other.
        let (target, expanded) = self.targets.iter().rev().find_map(|target| {
            let rect = target.rect;
            let expanded = rect.inflate(
                (min - rect.width()).max(0.) * 0.5,
                (min - rect.height()).max(0.) * 0.5,
            );
            let inside_axis = if horizontal {
                (expanded.x0..=expanded.x1).contains(&point.x)
            } else {
                (expanded.y0..=expanded.y1).contains(&point.y)
            };
            inside_axis.then_some((target, expanded))
        })?;
        ((expanded.x0..=expanded.x1).contains(&point.x)
            && (expanded.y0..=expanded.y1).contains(&point.y))
        .then_some(*target)
    }
}
