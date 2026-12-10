//! Source-equivalent inline references for Preview Card's placement middleware.
use super::{AnchorClipping, AnchorRect, Side};
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct InlineLines(Rc<[AnchorRect]>);

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct InlinePoint {
    position: (f64, f64),
    line: Option<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct InlineAnchor {
    pub lines: InlineLines,
    pub point: Option<InlinePoint>,
}

fn right(rect: AnchorRect) -> f64 {
    rect.x + rect.width
}

fn bottom(rect: AnchorRect) -> f64 {
    rect.y + rect.height
}

fn from_edges(left: f64, top: f64, right: f64, bottom: f64) -> AnchorRect {
    AnchorRect {
        x: left,
        y: top,
        width: right - left,
        height: bottom - top,
    }
}

impl InlineLines {
    pub fn new(mut fragments: Vec<AnchorRect>) -> Option<Self> {
        fragments.sort_by(|a, b| a.y.total_cmp(&b.y));
        let mut lines: Vec<AnchorRect> = Vec::new();
        let mut previous = None::<AnchorRect>;
        for rect in fragments {
            if let Some(line) = lines.last_mut()
                && previous.is_some_and(|prev| rect.y - prev.y <= prev.height / 2.0)
            {
                *line = from_edges(
                    line.x.min(rect.x),
                    line.y,
                    right(*line).max(right(rect)),
                    bottom(*line).max(bottom(rect)),
                );
            } else {
                lines.push(rect);
            }
            previous = Some(rect);
        }
        (lines.len() > 1).then(|| Self(lines.into()))
    }

    pub fn bounds(&self) -> AnchorRect {
        self.0
            .iter()
            .copied()
            .reduce(|a, b| {
                from_edges(
                    a.x.min(b.x),
                    a.y.min(b.y),
                    right(a).max(right(b)),
                    bottom(a).max(bottom(b)),
                )
            })
            .expect("multiline references contain at least two lines")
    }

    fn line_at(&self, (x, y): (f64, f64)) -> Option<usize> {
        self.0.iter().position(|&line| {
            x > line.x - 2.0 && x < right(line) + 2.0 && y > line.y - 2.0 && y < bottom(line) + 2.0
        })
    }

    pub fn sample(&self, (x, y): (f32, f32)) -> InlinePoint {
        let position = (f64::from(x), f64::from(y));
        InlinePoint {
            position,
            line: self.line_at(position),
        }
    }
}

impl InlineAnchor {
    pub fn rect(&self, side: Side) -> AnchorRect {
        self.fixed_rect().unwrap_or_else(|| self.side_rect(side))
    }

    pub fn clipping(&self, mut hidden: impl FnMut(AnchorRect) -> bool) -> AnchorClipping {
        if let Some(rect) = self.fixed_rect() {
            AnchorClipping::uniform(hidden(rect))
        } else {
            AnchorClipping::by_side(|side| hidden(self.side_rect(side)))
        }
    }

    fn fixed_rect(&self) -> Option<AnchorRect> {
        let lines = &self.lines;
        let point = self.point?;
        if let Some(line) = point
            .line
            .and_then(|index| lines.0.get(index))
            .or_else(|| lines.line_at(point.position).map(|index| &lines.0[index]))
        {
            return Some(*line);
        }
        (lines.0.len() == 2 && lines.0[0].x > right(lines.0[1])).then(|| lines.bounds())
    }

    fn side_rect(&self, side: Side) -> AnchorRect {
        let lines = &self.lines;
        let first = lines.0[0];
        let last = *lines.0.last().unwrap();
        match side {
            Side::Top | Side::Bottom => {
                let target = if side == Side::Top { first } else { last };
                from_edges(target.x, first.y, right(target), bottom(last))
            }
            Side::Left | Side::Right => {
                let mut left = first.x;
                let mut right_edge = right(first);
                let mut target = (first, first);
                let edge = if side == Side::Left {
                    |rect: AnchorRect| -rect.x
                } else {
                    right
                };
                for &rect in lines.0.iter().skip(1) {
                    left = left.min(rect.x);
                    right_edge = right_edge.max(right(rect));
                    let edge_order = edge(rect) - edge(target.0);
                    if edge_order > 0.0 {
                        target = (rect, rect);
                    } else if edge_order == 0.0 {
                        target.1 = rect;
                    }
                }
                from_edges(left, target.0.y, right_edge, bottom(target.1))
            }
            _ => unreachable!("inline references use physical placement sides"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_opening_sample_keeps_its_line_ordinal_until_it_disappears() {
        let first = from_edges(120.0, 100.0, 225.0, 117.0);
        let second = from_edges(40.0, 120.0, 85.0, 137.0);
        let third = from_edges(40.0, 140.0, 72.0, 157.0);
        let original = InlineLines::new(vec![first, second, third]).unwrap();
        let point = original.sample((68.0, 149.0));
        assert_eq!(
            (InlineAnchor {
                lines: original,
                point: Some(point),
            })
            .rect(Side::Top),
            third
        );
        let grown_second = from_edges(50.0, 124.0, 110.0, 153.0);
        let reflow = InlineAnchor {
            lines: InlineLines::new(vec![first, grown_second]).unwrap(),
            point: Some(point),
        };
        assert_eq!(reflow.rect(Side::Top), grown_second);

        let lines = InlineLines::new(vec![second, first]).unwrap();
        let gap = InlineAnchor {
            point: Some(lines.sample((100.0, 120.0))),
            lines: lines.clone(),
        };
        assert_eq!(gap.rect(Side::Bottom), lines.bounds());
        let gap = InlineAnchor { point: None, lines };
        assert_eq!(gap.rect(Side::Bottom), from_edges(40.0, 100.0, 85.0, 137.0));
    }

    #[test]
    fn groups_adjacent_fragments_before_choosing_the_outward_lines() {
        let first = from_edges(60.0, 100.0, 150.0, 118.0);
        let similar_baseline = from_edges(151.0, 103.0, 170.0, 121.0);
        let second = from_edges(40.0, 120.0, 150.0, 137.0);
        let third = from_edges(40.0, 140.0, 120.0, 157.0);
        let anchor = InlineAnchor {
            lines: InlineLines::new(vec![third, similar_baseline, second, first]).unwrap(),
            point: None,
        };
        assert_eq!(
            anchor.rect(Side::Top),
            from_edges(60.0, 100.0, 170.0, 157.0)
        );
        assert_eq!(
            anchor.rect(Side::Left),
            from_edges(40.0, 120.0, 170.0, 157.0)
        );
        assert_eq!(
            anchor.rect(Side::Right),
            from_edges(40.0, 100.0, 170.0, 121.0)
        );
        assert!(InlineLines::new(vec![first, similar_baseline]).is_none());
    }
}
