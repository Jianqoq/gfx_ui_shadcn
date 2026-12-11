use crate::{
    anchored::{
        AnchorRect, ArrowGeometry, Collision, FlipTrace, Placement, Position, PositionOffsets,
        ResolveInput,
    },
    direction::Direction,
};
use gfx_ui::{
    build::Widget,
    ids::ElementId,
    layout::{LayoutNode, LayoutTree},
};

pub(super) fn popup_layout_origin(
    tree: &LayoutTree,
    popup: &impl Widget,
) -> anyhow::Result<(f64, f64)> {
    let parent = popup.get_base().get_parent_pos();
    let local = tree.layout(popup.id())?.location;
    Ok((f64::from(parent.0 + local.x), f64::from(parent.1 + local.y)))
}

pub(super) fn alignment_text(
    tree: &LayoutTree,
    body: &impl Widget,
    label: ElementId,
    painted: AnchorRect,
    popup_origin: (f64, f64),
    scroll: f64,
) -> Option<AnchorRect> {
    let label = tree.node(label).ok()?;
    if !label.ancestors().all(LayoutNode::is_visible) {
        // A connected boxless label measures as a zero viewport rectangle in Base.
        return Some(AnchorRect {
            x: -popup_origin.0,
            y: -popup_origin.1,
            ..AnchorRect::default()
        });
    }
    let origin = body.get_base().world_bounds();
    Some(AnchorRect {
        x: painted.x - origin.x0,
        y: painted.y - origin.y0 - scroll,
        ..painted
    })
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Inputs {
    pub anchor: AnchorRect,
    pub viewport: (f64, f64),
    pub width: f64,
    pub content_height: f64,
    pub authored_max_height: f64,
    pub position: Position,
    pub direction: Direction,
    pub flow: Direction,
    pub offset_revision: u64,
}

#[derive(Clone, Copy)]
pub(super) struct Geometry {
    pub placement: Placement,
    pub height: f64,
    pub max_height: f64,
}

impl Inputs {
    pub fn resolve(self, offsets: Option<&PositionOffsets>) -> anyhow::Result<Geometry> {
        let natural = self.content_height.min(self.authored_max_height);
        let mut height = natural;
        let mut flip = FlipTrace::default();
        // Size middleware can change the dimensions an offset callback reads. Resolve again
        // with the capped height, retaining the current Floating UI flip history. Bound this
        // work if an authored function oscillates instead of converging to a measured size.
        for _ in 0..=50 {
            let result = ResolveInput {
                anchor: self.anchor,
                inline: None,
                size: (self.width, height),
                viewport: self.viewport,
                position: self.position,
                direction: self.direction,
                flow: self.flow,
                arrow: ArrowGeometry {
                    size: (0., 0.),
                    client: (self.width.round(), height.round()),
                },
                collision: Collision::Dropdown,
                offsets,
                preferred_side: None,
            }
            .resolve_with_flip(&mut flip)?;
            let max_height = result.available_height.min(self.authored_max_height);
            // The native layout publishes its measured height as f32 logical pixels.
            let next = f64::from(natural.min(max_height) as f32);
            if height == next {
                return Ok(Geometry {
                    placement: result.placement,
                    height,
                    max_height,
                });
            }
            height = next;
        }
        anyhow::bail!("Select position offsets did not converge after sizing");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anchored::Side;
    use std::{cell::RefCell, rc::Rc};

    #[test]
    fn rtl_offsets_receive_the_logical_side_of_each_flip_candidate() {
        let sides = Rc::new(RefCell::new(Vec::new()));
        let observed = sides.clone();
        let offsets = PositionOffsets::default().with_side(move |candidate| {
            observed.borrow_mut().push(candidate.side);
            if candidate.side == Side::InlineStart {
                8.
            } else {
                11.
            }
        });
        let placement = Inputs {
            anchor: AnchorRect {
                x: 300.,
                y: 100.,
                width: 100.,
                height: 32.,
            },
            viewport: (500., 360.),
            width: 144.,
            content_height: 40.,
            authored_max_height: f64::INFINITY,
            position: Position {
                side: Side::InlineStart,
                ..Position::default()
            },
            direction: Direction::Rtl,
            flow: Direction::Ltr,
            offset_revision: 0,
        }
        .resolve(Some(&offsets))
        .unwrap()
        .placement;
        assert_eq!(*sides.borrow(), [Side::InlineStart, Side::InlineEnd]);
        assert_eq!(placement.side, Side::Left);
        assert_eq!(placement.x, 145.);
    }

    #[test]
    fn height_dependent_offsets_must_converge_and_be_finite() {
        let inputs = Inputs {
            anchor: AnchorRect {
                x: 100.,
                y: 210.,
                width: 220.,
                height: 32.,
            },
            viewport: (760., 360.),
            width: 220.,
            content_height: 600.,
            authored_max_height: f64::INFINITY,
            position: Position::default(),
            direction: Direction::Ltr,
            flow: Direction::Ltr,
            offset_revision: 0,
        };
        let oscillating = PositionOffsets::default().with_side(|candidate| {
            if candidate.positioner.height > 150. {
                100.
            } else {
                0.
            }
        });
        let error = inputs.resolve(Some(&oscillating)).err().unwrap();
        assert!(error.to_string().contains("did not converge"));

        let invalid = PositionOffsets::default().with_align(|_| f64::NAN);
        let error = inputs.resolve(Some(&invalid)).err().unwrap();
        assert!(error.to_string().contains("invalid anchored geometry"));
    }
}
