use super::*;
use crate::select::{SelectFocusInteraction, state::Proposal};
use gfx_ui::interaction::PointerDevice;
impl<T: Clone + PartialEq + 'static> Model<T> {
    pub fn toggle_trigger(&self, source: Option<ActivationSource>) -> anyhow::Result<bool> {
        let interaction = matches!(source, Some(ActivationSource::Keyboard))
            .then_some(SelectFocusInteraction::Keyboard);
        self.toggle_trigger_with_input(source, interaction)
    }
    pub fn toggle_touch_trigger(&self, source: ActivationSource) -> anyhow::Result<bool> {
        self.toggle_pointer_trigger(source, PointerDevice::Touch)
    }
    pub fn toggle_pointer_trigger(
        &self,
        source: ActivationSource,
        device: PointerDevice,
    ) -> anyhow::Result<bool> {
        self.toggle_trigger_with_input(Some(source), Some(SelectFocusInteraction::Pointer(device)))
    }
    fn toggle_trigger_with_input(
        &self,
        source: Option<ActivationSource>,
        interaction: Option<SelectFocusInteraction>,
    ) -> anyhow::Result<bool> {
        let state = self.state()?;
        // Disabled/read-only blocks Trigger input in both directions. Dismiss/Escape and an
        // application-owned open publication still have their independent close policies.
        if !state.available() {
            return Ok(false);
        }
        self.request_open_with_focus(
            !state.open.get_val(),
            SelectChangeReason::TriggerPress,
            source,
            Some(CloseFocus::new(interaction)),
        )
    }
    pub fn request_open(
        &self,
        next: bool,
        reason: SelectChangeReason,
        source: Option<ActivationSource>,
    ) -> anyhow::Result<bool> {
        self.request_open_with_focus(next, reason, source, None)
    }
    pub(in crate::select) fn request_open_with_focus(
        &self,
        next: bool,
        reason: SelectChangeReason,
        source: Option<ActivationSource>,
        floating_focus: Option<CloseFocus>,
    ) -> anyhow::Result<bool> {
        let state = self.state()?;
        if !self.0.alive.get() || (next && !state.available()) {
            return Ok(false);
        }
        let generation = self.0.generation.get();
        let command = self.0.command.get();
        let revision = state.open.revision();
        let callback = self
            .0
            .configuration
            .borrow()
            .as_ref()
            .and_then(|c| c.events.on_open_change.clone());
        // The floating manager receives dismiss/navigation events even when the app
        // vetoes them. Selection and direct programmatic requests bypass that emitter.
        if !next
            && state.open.get_val()
            && let Some(focus) = floating_focus
        {
            self.0.close_focus.set(focus);
        }
        let mut event = SelectChangeEvent::new(reason, source);
        let (callback_result, release_requested) = if let Some(callback) = callback {
            let previous = self.0.close_callback_release.replace(
                if !next && state.manual_unmount && state.open.get_val() {
                    CloseCallbackRelease::AwaitingRequest
                } else {
                    CloseCallbackRelease::Inactive
                },
            );
            let result = callback(next, &mut event);
            let release = self.0.close_callback_release.replace(previous);
            (result, release == CloseCallbackRelease::Requested)
        } else {
            (Ok(()), false)
        };
        let accepted = callback_result.is_ok()
            && !event.is_canceled()
            && self.0.alive.get()
            && self.generation() == generation
            && self.0.command.get() == command
            && (!next || state.available());
        if accepted {
            self.0.command.set(command.wrapping_add(1));
            if next {
                // Positioning belongs to the accepted opening, including delayed controlled opens.
                self.0.opening_pointer.set(
                    match floating_focus.and_then(|focus| focus.interaction) {
                        Some(SelectFocusInteraction::Pointer(device)) => Some(device),
                        _ => None,
                    },
                );
            }
            if !state.controlled_open && state.open.revision() == revision {
                state.open.set(next);
            }
            if next {
                self.0.opening_last.set(false);
                if !state.manual_unmount {
                    self.force_mount();
                }
            }
        }
        // A release inside onOpenChange can precede the open-state publication. It belongs
        // to this dispatch only, and only the same root's committed close can consume it.
        let release = release_requested
            && self.0.alive.get()
            && self.generation() == generation
            && !state.open.get_val();
        if release {
            self.release_closed_popup();
        }
        if accepted || release {
            self.invalidate();
        }
        callback_result.map(|()| accepted)
    }
    pub(super) fn propose_value(
        &self,
        state: &SelectState<T>,
        next: SelectSelection<T>,
        cause: Proposal,
        event: &mut SelectChangeEvent,
        valid: impl Fn() -> bool,
    ) -> anyhow::Result<bool> {
        let callback = self
            .0
            .configuration
            .borrow()
            .as_ref()
            .and_then(|configuration| configuration.events.on_value_change.clone());
        state.propose(next, cause, valid, |value| {
            if let Some(callback) = callback {
                callback(value, event)?;
            }
            Ok(!event.is_canceled())
        })
    }
    pub fn choose(
        &self,
        node: &Node<T>,
        reason: SelectChangeReason,
        source: Option<ActivationSource>,
    ) -> anyhow::Result<bool> {
        if !node.alive() || node.disabled() {
            return Ok(false);
        }
        let state = self.state()?;
        // A forced-open unavailable Root rejects the whole activation, including single-value close.
        if !state.available() {
            return Ok(false);
        }
        let Some(value) = node.value() else {
            return Ok(false);
        };
        let generation = self.0.generation.get();
        let next = state.choosing(value);
        let multiple = state.value.get_ref().multiple();
        let accepted = self.propose_value(
            &state,
            next,
            Proposal::Input,
            &mut SelectChangeEvent::new(reason, source),
            || {
                self.0.alive.get()
                    && self.0.generation.get() == generation
                    && node.alive()
                    && !node.disabled()
            },
        )?;
        // Base closes a single-select after an item press even when its value proposal is vetoed
        // or controlled. Closed-trigger typeahead changes only value; a retired/replaced root wins.
        if !multiple
            && reason == SelectChangeReason::ItemPress
            && self.0.alive.get()
            && self.0.generation.get() == generation
            && node.alive()
        {
            self.request_open(false, reason, source)?;
        }
        self.invalidate();
        Ok(accepted)
    }
}

impl<T: Clone + PartialEq + 'static> Model<T> {
    pub(super) fn unmount_popup(&self) -> anyhow::Result<()> {
        self.state()?;
        if !self.0.view.open.get_val() {
            self.release_closed_popup();
        } else if self.0.close_callback_release.get() == CloseCallbackRelease::AwaitingRequest {
            self.0
                .close_callback_release
                .set(CloseCallbackRelease::Requested);
        }
        self.0.opening_pointer.set(None);
        self.0.reveal.set(None);
        self.0.focus_request.set(None);
        self.clear_highlight();
        self.invalidate();
        self.notify_completion(false)
    }

    fn release_closed_popup(&self) {
        if !self.0.force_mount.get_val()
            && self.0.popup_release.get().is_none()
            && let Some(popup) = self.0.popup.get()
        {
            self.0
                .popup_release
                .set(Some(PopupRelease::ReturnFocus(popup)));
        }
        self.0.transition.finish_exit();
    }

    pub fn complete(&self, open: bool) -> anyhow::Result<()> {
        if !self.0.alive.get() || self.state()?.open.get_val() != open {
            return Ok(());
        }
        self.notify_completion(open)
    }

    fn notify_completion(&self, open: bool) -> anyhow::Result<()> {
        let callback = self
            .0
            .configuration
            .borrow()
            .as_ref()
            .and_then(|c| c.events.on_open_change_complete.clone());
        if let Some(f) = callback {
            f(open)?;
        }
        Ok(())
    }
}
