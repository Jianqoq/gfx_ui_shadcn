//! Shared native ToggleGroup selection sources and cancelable change callback.
use super::Orientation;
use crate::checkable::ChangeDecision;
use gfx_ui::{
    interaction::component_event::Activated,
    scene::event_ctx::EventCtx,
    var::{State, StateCell},
};
use std::rc::Rc;
#[derive(Clone)]
pub struct ToggleGroupState {
    /// Current selected values, including any generated item values published by this group.
    pub value: State<Vec<String>>,
    pub disabled: StateCell<bool>,
    pub multiple: StateCell<bool>,
    /// Source styling orientation; this wrapper does not forward it to Base's keyboard controller.
    pub orientation: StateCell<Orientation>,
    pub loop_focus: StateCell<bool>,
    /// Explicit context override; None inherits the nearest DirectionProvider.
    pub direction: Option<StateCell<crate::direction::Direction>>,
    /// Visual direction fallback when no layout-direction scope declares one.
    /// Base UI navigation uses the independent `direction` source.
    pub layout_direction: StateCell<crate::direction::Direction>,
}
impl Default for ToggleGroupState {
    fn default() -> Self {
        Self {
            value: State::default(),
            disabled: StateCell::default(),
            multiple: StateCell::default(),
            orientation: StateCell::default(),
            loop_focus: StateCell::new(true),
            direction: None,
            layout_direction: StateCell::default(),
        }
    }
}
impl ToggleGroupState {
    pub(super) fn right_to_left(&self) -> bool {
        self.direction
            .as_ref()
            .is_some_and(|d| d.get_val() == crate::direction::Direction::Rtl)
    }
}
pub type ToggleGroupHandler =
    Rc<dyn Fn(&[String], &mut EventCtx<Activated>) -> anyhow::Result<ChangeDecision>>;
#[derive(Clone, Default)]
pub struct ToggleGroupEvents {
    pub on_value_change: Option<ToggleGroupHandler>,
}
impl ToggleGroupEvents {
    pub fn new(
        f: impl Fn(&[String], &mut EventCtx<Activated>) -> anyhow::Result<ChangeDecision> + 'static,
    ) -> Self {
        Self {
            on_value_change: Some(Rc::new(f)),
        }
    }
}
