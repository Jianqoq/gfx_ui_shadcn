//! Two-way native checkbox/switch state and cancelable change transactions.
mod skin;
use crate::{bindings::Bindings, interaction::Control};
use gfx_ui::{
    build::{BuildContext, Widget},
    interaction::component_event::Activated,
    scene::event_ctx::EventCtx,
    var::StateCell,
};
pub(crate) use skin::colors;
use std::rc::Rc;

#[derive(Clone, Default)]
pub struct CheckableState {
    pub checked: StateCell<bool>,
    pub disabled: StateCell<bool>,
    pub read_only: StateCell<bool>,
    pub invalid: StateCell<bool>,
}
impl CheckableState {
    pub fn new(checked: bool) -> Self {
        Self {
            checked: StateCell::new(checked),
            ..Default::default()
        }
    }
    fn can_change(&self) -> bool {
        !self.disabled.get_val() && !self.read_only.get_val()
    }
    /// Check availability before and after the callback; a callback may itself disable the control.
    fn request(
        &self,
        accept: impl FnOnce(bool) -> anyhow::Result<ChangeDecision>,
    ) -> anyhow::Result<bool> {
        if !self.can_change() {
            return Ok(false);
        }
        let next = !self.checked.get_val();
        if accept(next)? == ChangeDecision::Accept && self.can_change() {
            self.checked.set_if_changed(next);
            return Ok(true);
        }
        Ok(false)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeDecision {
    Accept,
    Cancel,
}
pub type CheckableHandler =
    Rc<dyn Fn(bool, &mut EventCtx<Activated>) -> anyhow::Result<ChangeDecision>>;
#[derive(Default)]
pub struct CheckableEvents {
    /// Runs before state is changed. Cancel or an error prevents the component from committing the proposed value.
    pub on_checked_change: Option<CheckableHandler>,
}
impl CheckableEvents {
    pub fn new(
        f: impl Fn(bool, &mut EventCtx<Activated>) -> anyhow::Result<ChangeDecision> + 'static,
    ) -> Self {
        Self {
            on_checked_change: Some(Rc::new(f)),
        }
    }
}

pub(crate) fn install<W: Widget>(
    widget: &mut W,
    ctx: &mut BuildContext,
    bindings: &Bindings,
    control: &Control,
    state: &CheckableState,
    name: &str,
    events: CheckableEvents,
) {
    control.install(widget, ctx, bindings, &state.disabled);
    widget
        .accessible_name(name)
        .semantic_checked(&state.checked)
        .semantic_invalid(&state.invalid)
        .semantic_read_only(&state.read_only);
    let state = state.clone();
    widget.on_activated(ctx, move |e| {
        state.request(|next| match &events.on_checked_change {
            Some(callback) => callback(next, e),
            None => Ok(ChangeDecision::Accept),
        })?;
        Ok(())
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transactions_veto_errors_readonly_and_disabled_never_commit() {
        let state = CheckableState::default();
        assert!(!state.request(|_| Ok(ChangeDecision::Cancel)).unwrap());
        assert!(!state.checked.get_val());
        assert!(state.request(|_| anyhow::bail!("rejected")).is_err());
        assert!(!state.checked.get_val());
        for (disabled, read_only) in [(true, false), (false, true), (true, true)] {
            state.disabled.set(disabled);
            state.read_only.set(read_only);
            assert!(
                !state
                    .request(|_| panic!("unavailable control invoked callback"))
                    .unwrap()
            );
            assert!(!state.checked.get_val());
        }
        state.disabled.set(false);
        state.read_only.set(false);
        assert!(
            state
                .request(|next| {
                    assert!(next);
                    Ok(ChangeDecision::Accept)
                })
                .unwrap()
        );
        assert!(state.checked.get_val());
        assert!(
            !state
                .request(|_| {
                    state.disabled.set(true);
                    Ok(ChangeDecision::Accept)
                })
                .unwrap()
        );
        assert!(state.checked.get_val());
    }
}
