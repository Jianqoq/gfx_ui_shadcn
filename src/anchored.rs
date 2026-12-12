//! Native geometry from the pinned Base/Floating UI positioning pipeline, without a DOM runtime.
mod inline;
mod placement;
#[cfg(test)]
mod tests;
use crate::direction::Direction;
pub(crate) use inline::{InlineAnchor, InlineLines, InlinePoint};
#[cfg(test)]
pub(crate) use placement::resolve_arrow;
pub(crate) use placement::{Collision, FlipTrace, ResolveInput, resolve_dropdown};
use std::rc::Rc;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AnchorRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}
/// Base Menu and Select keep an opening release within two CSS pixels of the anchor.
pub(crate) fn near_trigger(bounds: Option<AnchorRect>, position: (f32, f32)) -> bool {
    bounds.is_some_and(|b| {
        let (x, y) = (f64::from(position.0), f64::from(position.1));
        x >= b.x - 2. && x <= b.x + b.width + 2. && y >= b.y - 2. && y <= b.y + b.height + 2.
    })
}

impl AnchorRect {
    /// Base's size middleware rounds both physical edges, not the width in isolation.
    pub(crate) fn device_size(self, scale: f32) -> (f64, f64) {
        let scale = f64::from(scale);
        let edge = |value: f64| (value * scale + 0.5).floor();
        (
            (edge(self.x + self.width) - edge(self.x)) / scale,
            (edge(self.y + self.height) - edge(self.y)) / scale,
        )
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Side {
    Top,
    Right,
    #[default]
    Bottom,
    Left,
    InlineStart,
    InlineEnd,
}
impl Side {
    pub(crate) fn physical(self, direction: Direction) -> Self {
        match (self, direction) {
            (Self::InlineStart, Direction::Ltr) | (Self::InlineEnd, Direction::Rtl) => Self::Left,
            (Self::InlineEnd, Direction::Ltr) | (Self::InlineStart, Direction::Rtl) => Self::Right,
            _ => self,
        }
    }
    fn logical_placement(self, physical: Self, direction: Direction) -> Self {
        if matches!(self, Self::InlineStart | Self::InlineEnd) && !physical.vertical() {
            if physical == Self::InlineStart.physical(direction) {
                Self::InlineStart
            } else {
                Self::InlineEnd
            }
        } else {
            physical
        }
    }

    pub(crate) fn vertical(self) -> bool {
        matches!(self, Self::Top | Self::Bottom)
    }
    pub(crate) fn opposite(self) -> Self {
        match self {
            Self::Top => Self::Bottom,
            Self::Bottom => Self::Top,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
            Self::InlineStart => Self::InlineEnd,
            Self::InlineEnd => Self::InlineStart,
        }
    }
}

/// Clipping is independent of collision geometry. A fragmented reference can be hidden on
/// one candidate side while another side's reference still intersects its ancestor clips.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum AnchorClipping {
    Sides([bool; 4]),
    Boundary(Option<AnchorRect>),
}

impl Default for AnchorClipping {
    fn default() -> Self {
        Self::uniform(false)
    }
}

impl AnchorClipping {
    pub fn uniform(hidden: bool) -> Self {
        Self::Sides([hidden; 4])
    }

    fn by_side(test: impl FnMut(Side) -> bool) -> Self {
        Self::Sides([Side::Top, Side::Right, Side::Bottom, Side::Left].map(test))
    }

    pub fn hidden(self, side: Side, reference: AnchorRect) -> bool {
        match self {
            Self::Sides(sides) => {
                sides[match side {
                    Side::Top => 0,
                    Side::Right => 1,
                    Side::Bottom => 2,
                    Side::Left => 3,
                    _ => unreachable!("placement clipping uses a physical side"),
                }]
            }
            // A cursor projection can have zero size on either axis. Touching the edge
            // hides the reference, while a zero-size reference inside remains visible.
            Self::Boundary(clip) => clip.is_none_or(|clip| {
                reference.x + reference.width <= clip.x
                    || reference.y + reference.height <= clip.y
                    || reference.x >= clip.x + clip.width
                    || reference.y >= clip.y + clip.height
            }),
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    Start,
    #[default]
    Center,
    End,
}
impl Align {
    fn opposite(self) -> Self {
        match self {
            Self::Start => Self::End,
            Self::End => Self::Start,
            _ => self,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Position {
    pub side: Side,
    pub align: Align,
    pub side_offset: f64,
    pub align_offset: f64,
}
impl Default for Position {
    fn default() -> Self {
        Self {
            side: Side::Bottom,
            align: Align::Center,
            side_offset: 4.0,
            align_offset: 0.0,
        }
    }
}
impl Position {
    pub fn validate(self) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.side_offset.is_finite() && self.align_offset.is_finite(),
            "anchored offsets must be finite"
        );
        Ok(())
    }
}
/// Measured size in logical pixels, as supplied to an offset callback.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OffsetSize {
    pub width: f64,
    pub height: f64,
}

impl From<(f64, f64)> for OffsetSize {
    fn from((width, height): (f64, f64)) -> Self {
        Self { width, height }
    }
}

/// The placement under consideration. Collision handling can try multiple sides and alignments.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OffsetContext {
    pub side: Side,
    pub align: Align,
    pub anchor: OffsetSize,
    pub positioner: OffsetSize,
}

/// Overrides either numeric offset in `Position` with a calculation based on measured geometry.
/// Callbacks must return finite values and may be evaluated for rejected placements.
#[derive(Clone, Default)]
pub struct PositionOffsets {
    side: Option<Rc<dyn Fn(OffsetContext) -> f64>>,
    align: Option<Rc<dyn Fn(OffsetContext) -> f64>>,
}

impl PositionOffsets {
    pub fn with_side(mut self, offset: impl Fn(OffsetContext) -> f64 + 'static) -> Self {
        self.side = Some(Rc::new(offset));
        self
    }

    pub fn with_align(mut self, offset: impl Fn(OffsetContext) -> f64 + 'static) -> Self {
        self.align = Some(Rc::new(offset));
        self
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.side.is_none() && self.align.is_none()
    }

    fn resolve(
        &self,
        mut position: Position,
        context: OffsetContext,
    ) -> Result<Position, GeometryError> {
        if let Some(offset) = &self.side {
            position.side_offset = offset(context);
        }
        if let Some(offset) = &self.align {
            position.align_offset = offset(context);
        }
        if !position.side_offset.is_finite() || !position.align_offset.is_finite() {
            return Err(GeometryError::InvalidInput);
        }
        Ok(position)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    pub x: f64,
    pub y: f64,
    pub side: Side,
    pub align: Align,
    pub origin: (f64, f64),
    pub anchor_hidden: bool,
}
impl Placement {
    pub(crate) fn rendered_side(self, requested: Side, direction: Direction) -> Side {
        requested.logical_placement(self.side, direction)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GeometryError {
    InvalidInput,
    Overflow,
}
impl std::fmt::Display for GeometryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::InvalidInput => "invalid anchored geometry",
            Self::Overflow => "anchored geometry overflow",
        })
    }
}
impl std::error::Error for GeometryError {}

#[derive(Clone, Copy, Debug)]
pub(crate) struct ArrowGeometry {
    pub size: (f64, f64),
    pub client: (f64, f64),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ArrowPlacement {
    pub placement: Placement,
    pub reference: AnchorRect,
    pub offset: f64,
    pub available_width: f64,
    pub available_height: f64,
}
