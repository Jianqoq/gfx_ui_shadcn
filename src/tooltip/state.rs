//! Independent public Tooltip state and live root options.
use crate::dialog::DialogState;
use gfx_ui::{
    ids::ElementId,
    var::{State, StateCell},
};
#[derive(Clone)]
pub struct TooltipState<P: Clone + 'static = ()> {
    pub open: StateCell<bool>,
    pub trigger: StateCell<Option<ElementId>>,
    pub payload: State<Option<P>>,
    pub disabled: StateCell<bool>,
    controlled: bool,
    controlled_trigger: bool,
}
impl<P: Clone + 'static> Default for TooltipState<P> {
    fn default() -> Self {
        Self {
            open: StateCell::new(false),
            trigger: StateCell::new(None),
            payload: State::new(None),
            disabled: StateCell::new(false),
            controlled: false,
            controlled_trigger: false,
        }
    }
}
impl<P: Clone + 'static> TooltipState<P> {
    pub fn new(default_open: bool) -> Self {
        Self {
            open: StateCell::new(default_open),
            ..Default::default()
        }
    }
    pub fn controlled(open: StateCell<bool>) -> Self {
        Self {
            open,
            controlled: true,
            ..Default::default()
        }
    }
    pub fn with_controlled_trigger(mut self, trigger: StateCell<Option<ElementId>>) -> Self {
        self.trigger = trigger;
        self.controlled_trigger = true;
        self
    }
    pub(super) fn dialog(&self) -> DialogState<P> {
        DialogState::from_open_sources(
            self.open.clone(),
            self.trigger.clone(),
            self.payload.clone(),
            self.controlled,
            self.controlled_trigger,
        )
    }
}
/// Which viewport pointer coordinates replace the trigger's positioning reference.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TooltipCursorAxis {
    #[default]
    None,
    X,
    Y,
    Both,
}
#[derive(Clone, Copy)]
pub struct TooltipProps<'a> {
    pub track_cursor_axis: TooltipCursorAxis,
    pub track_cursor_axis_source: Option<&'a StateCell<TooltipCursorAxis>>,
    pub position: super::Position,
    pub position_source: Option<&'a StateCell<super::Position>>,
    pub offsets: Option<&'a State<super::PositionOffsets>>,
    pub viewport: Option<&'a StateCell<(f32, f32)>>,
    pub layout_direction: Option<&'a StateCell<crate::direction::Direction>>,
    pub disable_hoverable_popup: bool,
    pub disable_hoverable_popup_source: Option<&'a StateCell<bool>>,
}
impl Default for TooltipProps<'_> {
    fn default() -> Self {
        Self {
            track_cursor_axis: TooltipCursorAxis::None,
            track_cursor_axis_source: None,
            position: super::Position {
                side: super::Side::Top,
                ..Default::default()
            },
            position_source: None,
            offsets: None,
            viewport: None,
            layout_direction: None,
            disable_hoverable_popup: false,
            disable_hoverable_popup_source: None,
        }
    }
}
