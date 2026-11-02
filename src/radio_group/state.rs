//! Typed selection and the same cancelable change boundary for every activation route.
use crate::checkable::ChangeDecision;
use gfx_ui::{
    interaction::component_event::Activated,
    scene::event_ctx::EventCtx,
    var::{State, StateCell},
};
use std::rc::Rc;

#[derive(Clone)]
pub struct RadioGroupState<T: Clone + PartialEq + 'static = String> {
    pub value: State<Option<T>>,
    pub disabled: StateCell<bool>,
    pub read_only: StateCell<bool>,
    pub required: StateCell<bool>,
    pub invalid: StateCell<bool>,
    /// Explicit context override; None inherits the nearest DirectionProvider.
    pub direction: Option<StateCell<crate::direction::Direction>>,
    pub(super) controlled: bool,
}
impl<T: Clone + PartialEq + 'static> Default for RadioGroupState<T> {
    fn default() -> Self {
        Self {
            value: State::default(),
            disabled: StateCell::default(),
            read_only: StateCell::default(),
            required: StateCell::default(),
            invalid: StateCell::default(),
            direction: None,
            controlled: false,
        }
    }
}
impl<T: Clone + PartialEq + 'static> RadioGroupState<T> {
    pub(super) fn right_to_left(&self) -> bool {
        self.direction
            .as_ref()
            .is_some_and(|d| d.get_val() == crate::direction::Direction::Rtl)
    }

    pub fn new(value: Option<T>) -> Self {
        Self {
            value: State::new(value),
            ..Self::default()
        }
    }
    /// Proposals notify the callback; only the caller may publish the controlled value.
    pub fn controlled(value: State<Option<T>>) -> Self {
        Self {
            value,
            controlled: true,
            ..Self::default()
        }
    }
}
#[derive(Clone, Default)]
pub struct RadioGroupItemState {
    pub disabled: StateCell<bool>,
    pub read_only: StateCell<bool>,
    pub required: StateCell<bool>,
    pub invalid: StateCell<bool>,
}
pub type RadioGroupHandler<T> =
    Rc<dyn Fn(&T, &mut EventCtx<Activated>) -> anyhow::Result<ChangeDecision>>;
pub struct RadioGroupEvents<T: Clone + PartialEq + 'static = String> {
    pub on_value_change: Option<RadioGroupHandler<T>>,
}
impl<T: Clone + PartialEq + 'static> Clone for RadioGroupEvents<T> {
    fn clone(&self) -> Self {
        Self {
            on_value_change: self.on_value_change.clone(),
        }
    }
}
impl<T: Clone + PartialEq + 'static> Default for RadioGroupEvents<T> {
    fn default() -> Self {
        Self {
            on_value_change: None,
        }
    }
}
impl<T: Clone + PartialEq + 'static> RadioGroupEvents<T> {
    pub fn new(
        f: impl Fn(&T, &mut EventCtx<Activated>) -> anyhow::Result<ChangeDecision> + 'static,
    ) -> Self {
        Self {
            on_value_change: Some(Rc::new(f)),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct RadioGroupSubmission<T> {
    pub name: String,
    pub form: Option<String>,
    pub value: T,
}

pub(super) fn propose<T: Clone + PartialEq + 'static>(
    state: &RadioGroupState<T>,
    next: &T,
    valid: impl Fn() -> bool,
    accept: impl FnOnce(&T) -> anyhow::Result<ChangeDecision>,
) -> anyhow::Result<bool> {
    if !valid() || state.value.get_ref().as_ref() == Some(next) {
        return Ok(false);
    }
    let revision = state.value.revision();
    if accept(next)? != ChangeDecision::Accept || !valid() {
        return Ok(false);
    }
    // An explicit publication, including a round trip back to the original value, owns the result.
    if !state.controlled && state.value.revision() == revision {
        state.value.set_if_changed(Some(next.clone()));
    }
    Ok(true)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn typed_proposals_preserve_cancel_errors_reentrant_publications_and_controlled_values() {
        #[derive(Clone, PartialEq, Debug)]
        enum Account {
            Cash,
            Margin,
        }
        let s = RadioGroupState::new(Some(Account::Cash));
        assert!(
            !propose(
                &s,
                &Account::Cash,
                || true,
                |_| panic!("duplicate callback")
            )
            .unwrap()
        );
        assert!(
            !propose(
                &s,
                &Account::Margin,
                || true,
                |_| Ok(ChangeDecision::Cancel)
            )
            .unwrap()
        );
        assert!(propose(&s, &Account::Margin, || true, |_| anyhow::bail!("veto")).is_err());
        assert!(!propose(&s, &Account::Margin, || false, |_| panic!("retired owner")).unwrap());
        assert!(
            propose(
                &s,
                &Account::Margin,
                || true,
                |_| {
                    s.value.set(Some(Account::Margin));
                    s.value.set(Some(Account::Cash));
                    Ok(ChangeDecision::Accept)
                }
            )
            .unwrap()
        );
        assert_eq!(*s.value.get_ref(), Some(Account::Cash));
        assert!(
            propose(
                &s,
                &Account::Margin,
                || true,
                |_| Ok(ChangeDecision::Accept)
            )
            .unwrap()
        );
        assert_eq!(*s.value.get_ref(), Some(Account::Margin));
        let c = RadioGroupState::controlled(State::new(Some(Account::Cash)));
        assert!(
            propose(
                &c,
                &Account::Margin,
                || true,
                |_| Ok(ChangeDecision::Accept)
            )
            .unwrap()
        );
        assert_eq!(*c.value.get_ref(), Some(Account::Cash));
        let live = std::cell::Cell::new(true);
        assert!(
            !propose(
                &c,
                &Account::Margin,
                || live.get(),
                |_| {
                    live.set(false);
                    Ok(ChangeDecision::Accept)
                }
            )
            .unwrap()
        );
    }
}
