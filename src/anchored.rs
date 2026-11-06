//! Native geometry from the pinned Base/Floating UI positioning pipeline, without a DOM runtime.
mod placement;
#[cfg(test)]
mod tests;
use crate::direction::Direction;
pub(crate) use placement::{Collision, resolve_arrow, resolve_dropdown};
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AnchorRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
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
        if matches!(requested, Side::InlineStart | Side::InlineEnd) && !self.side.vertical() {
            if self.side == Side::InlineStart.physical(direction) {
                Side::InlineStart
            } else {
                Side::InlineEnd
            }
        } else {
            self.side
        }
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
    pub offset: f64,
}
