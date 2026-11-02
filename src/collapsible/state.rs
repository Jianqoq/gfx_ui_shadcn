use gfx_ui::{ids::ElementId, interaction::component_event::ActivationSource, var::StateCell};
use std::rc::Rc;
#[derive(Clone, Default)]
pub struct CollapsibleState {
    pub open: StateCell<bool>,
    pub disabled: StateCell<bool>,
    pub(super) controlled: bool,
}
impl CollapsibleState {
    pub fn new(default_open: bool) -> Self {
        Self {
            open: StateCell::new(default_open),
            ..Default::default()
        }
    }
    /// Proposals notify the owner; only that owner publishes a controlled open value.
    pub fn controlled(open: StateCell<bool>) -> Self {
        Self {
            open,
            controlled: true,
            ..Default::default()
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CollapsibleSnapshot {
    pub open: bool,
    pub disabled: bool,
    pub panel: Option<ElementId>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CollapsibleChangeReason {
    TriggerPress,
    #[default]
    None,
}
pub struct CollapsibleChangeEvent {
    pub reason: CollapsibleChangeReason,
    pub trigger: Option<ElementId>,
    pub source: Option<ActivationSource>,
    canceled: bool,
}
impl CollapsibleChangeEvent {
    pub fn cancel(&mut self) {
        self.canceled = true;
    }
    pub fn is_canceled(&self) -> bool {
        self.canceled
    }
    pub(super) fn new(
        reason: CollapsibleChangeReason,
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
pub type CollapsibleChangeHandler =
    Rc<dyn Fn(bool, &mut CollapsibleChangeEvent) -> anyhow::Result<()>>;
#[derive(Clone, Default)]
pub struct CollapsibleEvents {
    pub on_open_change: Option<CollapsibleChangeHandler>,
}
impl CollapsibleEvents {
    pub fn new(
        handler: impl Fn(bool, &mut CollapsibleChangeEvent) -> anyhow::Result<()> + 'static,
    ) -> Self {
        Self {
            on_open_change: Some(Rc::new(handler)),
        }
    }
}
