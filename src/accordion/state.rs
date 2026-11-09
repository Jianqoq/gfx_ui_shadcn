//! Accordion values follow the pinned Root's array semantics without normalization.
use crate::layout_direction::LayoutDirection;
use gfx_ui::{
    ids::ElementId,
    interaction::component_event::ActivationSource,
    var::{State, StateCell},
};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AccordionOrientation {
    #[default]
    Vertical,
    Horizontal,
}

#[derive(Clone, Default)]
pub struct AccordionState {
    pub value: State<Vec<String>>,
    pub disabled: StateCell<bool>,
    pub orientation: StateCell<AccordionOrientation>,
    /// Resolved HTML dir override; None uses Base DirectionProvider. This does not change
    /// the Base direction context or add arrow-key navigation.
    pub dir: StateCell<Option<LayoutDirection>>,
    pub multiple: StateCell<bool>,
    pub keep_mounted: StateCell<bool>,
    pub hidden_until_found: StateCell<bool>,
    pub(super) controlled: bool,
}
impl AccordionState {
    pub fn new(default_value: Vec<String>) -> Self {
        Self {
            value: State::new(default_value),
            ..Self::default()
        }
    }
    /// Proposals notify the application; only the application publishes controlled values.
    pub fn controlled(value: State<Vec<String>>) -> Self {
        Self {
            value,
            controlled: true,
            ..Self::default()
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AccordionChangeReason {
    TriggerPress,
    #[default]
    None,
}
pub struct AccordionChangeEvent {
    pub reason: AccordionChangeReason,
    pub trigger: Option<ElementId>,
    pub source: Option<ActivationSource>,
    canceled: bool,
}
impl AccordionChangeEvent {
    pub fn cancel(&mut self) {
        self.canceled = true;
    }
    pub fn is_canceled(&self) -> bool {
        self.canceled
    }
    pub(super) fn new(
        reason: AccordionChangeReason,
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
}
pub type AccordionChangeHandler =
    Rc<dyn Fn(&[String], &mut AccordionChangeEvent) -> anyhow::Result<()>>;
#[derive(Clone, Default)]
pub struct AccordionEvents {
    pub on_value_change: Option<AccordionChangeHandler>,
}
impl AccordionEvents {
    pub fn new(
        f: impl Fn(&[String], &mut AccordionChangeEvent) -> anyhow::Result<()> + 'static,
    ) -> Self {
        Self {
            on_value_change: Some(Rc::new(f)),
        }
    }
}
pub(super) fn next_value(
    current: &[String],
    multiple: bool,
    value: &str,
    open: bool,
) -> Vec<String> {
    if !multiple {
        if current.first().is_some_and(|v| v == value) {
            Vec::new()
        } else {
            vec![value.to_owned()]
        }
    } else if open {
        let mut next = current.to_vec();
        next.push(value.to_owned());
        next
    } else {
        current.iter().filter(|v| *v != value).cloned().collect()
    }
}
