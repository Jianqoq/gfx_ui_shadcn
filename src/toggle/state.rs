use crate::{bindings::Bindings, checkable::ChangeDecision};
use gfx_ui::{
    build::{BuildContext, Widget},
    interaction::component_event::Activated,
    scene::event_ctx::EventCtx,
    var::StateCell,
};
use std::{cell::Cell, rc::Rc};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum PressedOwner {
    Toggle,
    Application,
}
#[derive(Clone, Default)]
pub struct ToggleState {
    pub pressed: StateCell<bool>,
    pub disabled: StateCell<bool>,
    pub invalid: StateCell<bool>,
}
impl ToggleState {
    pub fn new(pressed: bool) -> Self {
        Self {
            pressed: StateCell::new(pressed),
            ..Default::default()
        }
    }
    fn request(
        &self,
        pressed_owner: PressedOwner,
        owner: impl Fn() -> bool,
        accept: impl FnOnce(bool) -> anyhow::Result<ChangeDecision>,
    ) -> anyhow::Result<bool> {
        if !owner() || self.disabled.get_val() {
            return Ok(false);
        }
        let revision = self.pressed.revision();
        let next = !self.pressed.get_val();
        // Disability gates dispatch. Changing it inside an accepted callback cannot cancel
        // the already-dispatched source click; only cancellation or owner retirement can.
        if accept(next)? != ChangeDecision::Accept || !owner() {
            return Ok(false);
        }
        // A controlled press only proposes a value. An application may also publish inside an
        // uncontrolled callback; its newer revision still supersedes the pending local commit.
        if pressed_owner == PressedOwner::Toggle && self.pressed.revision() == revision {
            self.pressed.set_if_changed(next);
        }
        Ok(true)
    }
}
pub type ToggleHandler =
    Rc<dyn Fn(bool, &mut EventCtx<Activated>) -> anyhow::Result<ChangeDecision>>;
#[derive(Default)]
pub struct ToggleEvents {
    pub on_pressed_change: Option<ToggleHandler>,
}
impl ToggleEvents {
    pub fn new(
        f: impl Fn(bool, &mut EventCtx<Activated>) -> anyhow::Result<ChangeDecision> + 'static,
    ) -> Self {
        Self {
            on_pressed_change: Some(Rc::new(f)),
        }
    }
}
pub(super) fn install<W: Widget>(
    widget: &mut W,
    ctx: &mut BuildContext,
    scope: &Bindings,
    pressed_owner: PressedOwner,
    state: &ToggleState,
    group: Option<crate::toggle_group::Member>,
    events: ToggleEvents,
) {
    widget
        .semantic_pressed(&state.pressed)
        .semantic_invalid(&state.invalid);
    let active = Rc::new(Cell::new(true));
    let owner = active.clone();
    scope.on_retire(move || owner.set(false));
    let state = state.clone();
    widget.on_activated(ctx, move |event| {
        if let Some(group) = &group {
            group.request(&state, || active.get(), &events, event)?;
            return Ok(());
        }
        state.request(
            pressed_owner,
            || active.get(),
            |next| match &events.on_pressed_change {
                Some(callback) => callback(next, event),
                None => Ok(ChangeDecision::Accept),
            },
        )?;
        Ok(())
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn controlled_requests_leave_the_pressed_value_to_the_application() {
        let state = ToggleState::default();
        for current in [false, true] {
            state.pressed.set(current);
            let revision = state.pressed.revision();
            for _ in 0..2 {
                assert!(
                    state
                        .request(
                            PressedOwner::Application,
                            || true,
                            |next| {
                                assert_eq!(next, !current);
                                Ok(ChangeDecision::Accept)
                            }
                        )
                        .unwrap()
                );
                assert_eq!(state.pressed.get_val(), current);
                assert_eq!(state.pressed.revision(), revision);
            }
        }
    }

    #[test]
    fn accepts_or_cancels_before_committing_and_keeps_errors_uncommitted() {
        let state = ToggleState::default();
        assert!(
            state
                .request(
                    PressedOwner::Toggle,
                    || true,
                    |next| {
                        assert!(next);
                        Ok(ChangeDecision::Accept)
                    }
                )
                .unwrap()
        );
        assert!(state.pressed.get_val());
        assert!(
            !state
                .request(
                    PressedOwner::Toggle,
                    || true,
                    |next| {
                        assert!(!next);
                        Ok(ChangeDecision::Cancel)
                    }
                )
                .unwrap()
        );
        assert!(state.pressed.get_val());
        assert!(
            state
                .request(
                    PressedOwner::Toggle,
                    || true,
                    |_| Err(anyhow::anyhow!("rejected"))
                )
                .is_err()
        );
        assert!(state.pressed.get_val());
        state.disabled.set(true);
        assert!(
            !state
                .request(
                    PressedOwner::Toggle,
                    || true,
                    |_| panic!("disabled callback")
                )
                .unwrap()
        );
    }
    #[test]
    fn retiring_inside_callback_cancels_the_pending_proposal() {
        let state = ToggleState::default();
        let active = Cell::new(true);
        assert!(
            !state
                .request(
                    PressedOwner::Toggle,
                    || active.get(),
                    |_| {
                        active.set(false);
                        Ok(ChangeDecision::Accept)
                    }
                )
                .unwrap()
        );
        assert!(!state.pressed.get_val());
    }
    #[test]
    fn accepted_callback_disability_does_not_retroactively_cancel_the_click() {
        // Base checks disabled before dispatch, then commits an accepted onPressedChange.
        let state = ToggleState::default();
        assert!(
            state
                .request(
                    PressedOwner::Toggle,
                    || true,
                    |_| {
                        state.disabled.set(true);
                        Ok(ChangeDecision::Accept)
                    }
                )
                .unwrap()
        );
        assert!(state.disabled.get_val() && state.pressed.get_val());
    }
    #[test]
    fn callback_source_publications_supersede_an_inflight_proposal() {
        let state = ToggleState::default();
        assert!(
            state
                .request(
                    PressedOwner::Toggle,
                    || true,
                    |_| {
                        state.pressed.set(false);
                        Ok(ChangeDecision::Accept)
                    }
                )
                .unwrap()
        );
        assert!(!state.pressed.get_val());
        let before = state.pressed.revision();
        assert!(
            state
                .request(
                    PressedOwner::Toggle,
                    || true,
                    |next| {
                        state.pressed.set(next);
                        Ok(ChangeDecision::Accept)
                    }
                )
                .unwrap()
        );
        assert_eq!(state.pressed.revision(), before + 1);
    }
}
