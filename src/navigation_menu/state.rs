//! Value ownership and requests for a single shared navigation popup.
use crate::separator::Orientation;
use gfx_ui::{
    ids::ElementId,
    interaction::component_event::ActivationSource,
    var::{State, StateCell},
};
use std::rc::Rc;

#[derive(Clone)]
pub struct NavigationMenuState<T: Clone + PartialEq + 'static = usize> {
    pub value: State<Option<T>>,
    pub orientation: StateCell<Orientation>,
    pub(super) controlled: bool,
}

impl<T: Clone + PartialEq + 'static> NavigationMenuState<T> {
    pub fn new(default_value: Option<T>) -> Self {
        Self {
            value: State::new(default_value),
            orientation: StateCell::new(Orientation::Horizontal),
            controlled: false,
        }
    }

    pub fn controlled(value: State<Option<T>>) -> Self {
        Self {
            value,
            controlled: true,
            ..Self::default()
        }
    }
}

impl<T: Clone + PartialEq + 'static> Default for NavigationMenuState<T> {
    fn default() -> Self {
        Self::new(None)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavigationMenuChangeReason {
    Programmatic,
    TriggerHover,
    TriggerPress,
    ListNavigation,
    EscapeKey,
    FocusOut,
    OutsidePress,
    LinkPress,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NavigationMenuActivationDirection {
    #[default]
    None,
    Left,
    Right,
    Up,
    Down,
}

pub struct NavigationMenuChangeEvent {
    pub reason: NavigationMenuChangeReason,
    pub trigger: Option<ElementId>,
    pub source: Option<ActivationSource>,
    canceled: bool,
}

impl NavigationMenuChangeEvent {
    pub(super) fn new(
        reason: NavigationMenuChangeReason,
        trigger: Option<ElementId>,
        source: Option<ActivationSource>,
    ) -> Self {
        Self {
            reason,
            trigger,
            source,
            canceled: false,
        }
    }

    pub fn cancel(&mut self) {
        self.canceled = true;
    }

    pub fn is_canceled(&self) -> bool {
        self.canceled
    }
}

pub type NavigationMenuChangeHandler<T> =
    Rc<dyn Fn(Option<&T>, &mut NavigationMenuChangeEvent) -> anyhow::Result<()>>;

#[derive(Clone)]
pub struct NavigationMenuEvents<T: Clone + PartialEq + 'static = usize> {
    pub on_value_change: Option<NavigationMenuChangeHandler<T>>,
    pub on_open_change_complete: Option<Rc<dyn Fn(bool) -> anyhow::Result<()>>>,
}

impl<T: Clone + PartialEq + 'static> Default for NavigationMenuEvents<T> {
    fn default() -> Self {
        Self {
            on_value_change: None,
            on_open_change_complete: None,
        }
    }
}

impl<T: Clone + PartialEq + 'static> NavigationMenuEvents<T> {
    pub fn new(
        on_value_change: impl Fn(Option<&T>, &mut NavigationMenuChangeEvent) -> anyhow::Result<()>
        + 'static,
    ) -> Self {
        Self {
            on_value_change: Some(Rc::new(on_value_change)),
            ..Self::default()
        }
    }
}
