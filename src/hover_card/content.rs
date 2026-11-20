use crate::{anchored::Position, anchored_view::AnchoredContentProps};
use gfx_ui::var::{State, StateCell};
#[derive(Clone, Copy)]
pub struct HoverCardContentProps<'a> {
    pub anchor: &'a StateCell<Option<crate::anchored::AnchorRect>>,
    pub position: Position,
    pub position_source: Option<&'a StateCell<Position>>,
    pub offsets: Option<&'a State<super::PositionOffsets>>,
    pub progress: Option<&'a StateCell<f32>>,
    pub viewport: Option<&'a StateCell<(f32, f32)>>,
    pub layout_direction: Option<&'a StateCell<crate::direction::Direction>>,
}
impl<'a> HoverCardContentProps<'a> {
    pub fn new(anchor: &'a StateCell<Option<crate::anchored::AnchorRect>>) -> Self {
        Self {
            anchor,
            position: Position {
                align_offset: 4.0,
                ..Default::default()
            },
            position_source: None,
            offsets: None,
            progress: None,
            viewport: None,
            layout_direction: None,
        }
    }
    pub(crate) fn anchored(self) -> AnchoredContentProps<'a> {
        AnchoredContentProps {
            anchor: self.anchor,
            position: self.position,
            position_source: self.position_source,
            offsets: self.offsets,
            progress: self.progress,
            viewport: self.viewport,
            layout_direction: self.layout_direction,
        }
    }
}
pub type HoverCardContent<W = gfx_ui::elements::DynChildren> =
    crate::anchored_panel::AnchoredPanel<W, crate::anchored_panel::HoverCardRecipe>;
