//! Open-state proposals are separate from mounting/painting and preserve explicit publications.
use gfx_ui::{
    ids::ElementId,
    interaction::component_event::ActivationSource,
    var::{State, StateCell, batch},
};
use std::{cell::Cell, rc::Rc};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DialogModal {
    #[default]
    Modal,
    TrapFocus,
    NonModal,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DialogChangeReason {
    TriggerPress,
    TriggerHover,
    ListNavigation,
    SiblingOpen,
    CancelOpen,
    ItemPress,
    TriggerFocus,
    Disabled,
    OutsidePress,
    EscapeKey,
    ClosePress,
    Swipe,
    FocusOut,
    ImperativeAction,
    #[default]
    None,
}
#[derive(Clone)]
pub struct DialogState<P: Clone + 'static = ()> {
    pub open: StateCell<bool>,
    pub trigger: StateCell<Option<ElementId>>,
    pub payload: State<Option<P>>,
    pub modal: StateCell<DialogModal>,
    pub disable_pointer_dismissal: StateCell<bool>,
    pub(super) controlled: bool,
    pub(super) controlled_trigger: bool,
}
impl<P: Clone + 'static> Default for DialogState<P> {
    fn default() -> Self {
        Self {
            open: StateCell::new(false),
            trigger: StateCell::new(None),
            payload: State::new(None),
            modal: StateCell::new(DialogModal::Modal),
            disable_pointer_dismissal: StateCell::new(false),
            controlled: false,
            controlled_trigger: false,
        }
    }
}
impl<P: Clone + 'static> DialogState<P> {
    pub(crate) fn from_open_sources(
        open: StateCell<bool>,
        trigger: StateCell<Option<ElementId>>,
        payload: State<Option<P>>,
        controlled: bool,
        controlled_trigger: bool,
    ) -> Self {
        Self {
            open,
            trigger,
            payload,
            controlled,
            controlled_trigger,
            modal: StateCell::new(DialogModal::NonModal),
            disable_pointer_dismissal: StateCell::new(false),
        }
    }
    pub fn new(default_open: bool) -> Self {
        Self {
            open: StateCell::new(default_open),
            ..Self::default()
        }
    }
    /// Only the application publishes a controlled open value. Proposals still notify its handler.
    pub fn controlled(open: StateCell<bool>) -> Self {
        Self {
            open,
            controlled: true,
            ..Self::default()
        }
    }
    pub fn with_controlled_trigger(mut self, trigger: StateCell<Option<ElementId>>) -> Self {
        self.trigger = trigger;
        self.controlled_trigger = true;
        self
    }
}

pub struct DialogChangeEvent<P: Clone + 'static = ()> {
    pub reason: DialogChangeReason,
    pub trigger: Option<ElementId>,
    pub payload: Option<P>,
    pub source: Option<ActivationSource>,
    canceled: bool,
    pub(super) keep_mounted: Rc<Cell<bool>>,
}
impl<P: Clone + 'static> DialogChangeEvent<P> {
    pub fn cancel(&mut self) {
        self.canceled = true;
    }
    pub fn is_canceled(&self) -> bool {
        self.canceled
    }
    /// The owner must later call unmount after its externally controlled closing animation.
    pub fn prevent_unmount_on_close(&mut self) {
        self.keep_mounted.set(true);
    }
    pub(super) fn new(
        reason: DialogChangeReason,
        trigger: Option<ElementId>,
        payload: Option<P>,
        source: Option<ActivationSource>,
        keep_mounted: Rc<Cell<bool>>,
    ) -> Self {
        Self {
            reason,
            trigger,
            payload,
            source,
            canceled: false,
            keep_mounted,
        }
    }
}
pub type DialogChangeHandler<P> = Rc<dyn Fn(bool, &mut DialogChangeEvent<P>) -> anyhow::Result<()>>;
pub type DialogCompleteHandler = Rc<dyn Fn(bool) -> anyhow::Result<()>>;
#[derive(Clone)]
pub struct DialogEvents<P: Clone + 'static = ()> {
    pub on_open_change: Option<DialogChangeHandler<P>>,
    pub on_open_change_complete: Option<DialogCompleteHandler>,
}
impl<P: Clone + 'static> Default for DialogEvents<P> {
    fn default() -> Self {
        Self {
            on_open_change: None,
            on_open_change_complete: None,
        }
    }
}
impl<P: Clone + 'static> DialogEvents<P> {
    pub fn new(
        f: impl Fn(bool, &mut DialogChangeEvent<P>) -> anyhow::Result<()> + 'static,
    ) -> Self {
        Self {
            on_open_change: Some(Rc::new(f)),
            ..Self::default()
        }
    }
}

pub(super) fn propose<P: Clone + 'static>(
    state: &DialogState<P>,
    next: bool,
    details: &mut DialogChangeEvent<P>,
    valid: impl Fn() -> bool,
    notify: impl FnOnce(bool, &mut DialogChangeEvent<P>) -> anyhow::Result<()>,
) -> anyhow::Result<bool> {
    if !valid() {
        return Ok(false);
    }
    let open_revision = state.open.revision();
    let trigger_revision = state.trigger.revision();
    let payload_revision = state.payload.revision();
    notify(next, details)?;
    if details.canceled || !valid() {
        return Ok(false);
    }
    batch(|| {
        // Even a same-value explicit publication supersedes the older proposal. Do not compare
        // values here: a callback may make a complete round trip or accept a reentrant close.
        if !state.controlled && state.open.revision() == open_revision {
            state.open.set(next);
        }
        if next {
            if !state.controlled_trigger && state.trigger.revision() == trigger_revision {
                state.trigger.set(details.trigger);
            }
            if state.payload.revision() == payload_revision {
                state.payload.set(details.payload.clone());
            }
        }
    });
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn event() -> DialogChangeEvent<String> {
        DialogChangeEvent::new(
            DialogChangeReason::ImperativeAction,
            None,
            Some("new".to_owned()),
            None,
            Rc::new(Cell::new(false)),
        )
    }
    #[test]
    fn proposals_preserve_cancel_errors_retirement_and_controlled_ownership() {
        let state = DialogState::new(false);
        assert!(
            !propose(
                &state,
                true,
                &mut event(),
                || true,
                |_, e| {
                    e.cancel();
                    Ok(())
                }
            )
            .unwrap()
        );
        assert!(!state.open.get_val());
        assert!(state.payload.get_ref().is_none());
        assert!(
            propose(
                &state,
                true,
                &mut event(),
                || true,
                |_, _| anyhow::bail!("rejected")
            )
            .is_err()
        );
        assert!(!state.open.get_val());
        assert!(
            !propose(
                &state,
                true,
                &mut event(),
                || false,
                |_, _| panic!("retired")
            )
            .unwrap()
        );
        let controlled = DialogState::controlled(StateCell::new(false));
        assert!(
            propose(
                &controlled,
                true,
                &mut event(),
                || true,
                |next, _| {
                    assert!(next);
                    Ok(())
                }
            )
            .unwrap()
        );
        assert!(!controlled.open.get_val());
        assert!(propose(&state, true, &mut event(), || true, |_, _| Ok(())).unwrap());
        assert!(state.open.get_val());
        assert_eq!(state.payload.get_ref().as_deref(), Some("new"));
    }
    #[test]
    fn explicit_round_trips_and_same_value_reentrant_closes_supersede_an_older_open() {
        let state = DialogState::new(false);
        propose(
            &state,
            true,
            &mut event(),
            || true,
            |_, _| {
                state.open.set(true);
                state.open.set(false);
                Ok(())
            },
        )
        .unwrap();
        assert!(!state.open.get_val());
        propose(
            &state,
            true,
            &mut event(),
            || true,
            |_, _| {
                propose(&state, false, &mut event(), || true, |_, _| Ok(()))?;
                Ok(())
            },
        )
        .unwrap();
        assert!(!state.open.get_val());
    }
    #[test]
    fn callback_state_replacement_and_deferred_unmount_have_separate_ownership() {
        let state = DialogState::new(false);
        let alive = Cell::new(true);
        assert!(
            !propose(
                &state,
                true,
                &mut event(),
                || alive.get(),
                |_, _| {
                    alive.set(false);
                    Ok(())
                }
            )
            .unwrap()
        );
        assert!(!state.open.get_val());
        let mut details = event();
        assert!(
            !propose(
                &state,
                false,
                &mut details,
                || true,
                |_, e| {
                    e.prevent_unmount_on_close();
                    e.cancel();
                    Ok(())
                }
            )
            .unwrap()
        );
        assert!(
            details.keep_mounted.get(),
            "the source's imperative deferral takes effect before cancellation"
        );
    }
}
