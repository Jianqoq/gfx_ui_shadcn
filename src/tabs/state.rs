//! Typed values distinguish explicit null/default ownership from implicit automatic selection.
use gfx_ui::{
    ids::ElementId,
    interaction::component_event::ActivationSource,
    var::{State, StateCell},
};
use std::rc::Rc;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabsOrientation {
    #[default]
    Horizontal,
    Vertical,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabsVariant {
    #[default]
    Default,
    Line,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabsActivationDirection {
    #[default]
    None,
    Left,
    Right,
    Up,
    Down,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabsChangeReason {
    #[default]
    None,
    Initial,
    Disabled,
    Missing,
}
#[derive(Clone)]
pub struct TabsState<T: Clone + PartialEq + 'static = usize> {
    pub value: State<Option<T>>,
    pub orientation: StateCell<TabsOrientation>,
    pub(super) controlled: bool,
    pub(super) implicit: bool,
    pub(super) initial: Option<T>,
}
impl<T: Clone + PartialEq + 'static> TabsState<T> {
    pub fn new(default_value: Option<T>) -> Self {
        Self {
            value: State::new(default_value.clone()),
            orientation: StateCell::default(),
            controlled: false,
            implicit: false,
            initial: default_value,
        }
    }
    pub fn controlled(value: State<Option<T>>) -> Self {
        Self {
            value,
            orientation: StateCell::default(),
            controlled: true,
            implicit: false,
            initial: None,
        }
    }
    /// Automatically choose the first enabled typed value, notifying with Initial. Unlike an
    /// explicit null default this owns fallback. Numeric source defaults use TabsState::default().
    pub fn automatic() -> Self {
        Self {
            implicit: true,
            ..Self::new(None)
        }
    }
}
impl Default for TabsState<usize> {
    fn default() -> Self {
        Self {
            implicit: true,
            ..Self::new(Some(0))
        }
    }
}
pub struct TabsChangeEvent {
    pub reason: TabsChangeReason,
    pub activation_direction: TabsActivationDirection,
    pub trigger: Option<ElementId>,
    pub source: Option<ActivationSource>,
    canceled: bool,
}
impl TabsChangeEvent {
    pub fn cancel(&mut self) {
        self.canceled = true;
    }
    pub fn is_canceled(&self) -> bool {
        self.canceled
    }
    pub(super) fn new(
        reason: TabsChangeReason,
        direction: TabsActivationDirection,
        trigger: Option<ElementId>,
        source: Option<ActivationSource>,
    ) -> Self {
        Self {
            reason,
            activation_direction: direction,
            trigger,
            source,
            canceled: false,
        }
    }
}
pub type TabsChangeHandler<T> = Rc<dyn Fn(Option<&T>, &mut TabsChangeEvent) -> anyhow::Result<()>>;
pub struct TabsEvents<T: Clone + PartialEq + 'static = usize> {
    pub on_value_change: Option<TabsChangeHandler<T>>,
}
impl<T: Clone + PartialEq + 'static> Clone for TabsEvents<T> {
    fn clone(&self) -> Self {
        Self {
            on_value_change: self.on_value_change.clone(),
        }
    }
}
impl<T: Clone + PartialEq + 'static> Default for TabsEvents<T> {
    fn default() -> Self {
        Self {
            on_value_change: None,
        }
    }
}
impl<T: Clone + PartialEq + 'static> TabsEvents<T> {
    pub fn new(
        f: impl Fn(Option<&T>, &mut TabsChangeEvent) -> anyhow::Result<()> + 'static,
    ) -> Self {
        Self {
            on_value_change: Some(Rc::new(f)),
        }
    }
}
#[derive(Clone)]
pub struct TabsListState {
    pub activate_on_focus: StateCell<bool>,
    pub loop_focus: StateCell<bool>,
    pub variant: StateCell<TabsVariant>,
    pub direction: Option<StateCell<crate::direction::Direction>>,
}
impl Default for TabsListState {
    fn default() -> Self {
        Self {
            activate_on_focus: StateCell::default(),
            loop_focus: StateCell::new(true),
            variant: StateCell::default(),
            direction: None,
        }
    }
}
