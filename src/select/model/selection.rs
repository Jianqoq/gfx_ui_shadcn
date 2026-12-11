use super::*;
use crate::select::state::Proposal;
impl<T: Clone + PartialEq + 'static> Model<T> {
    pub fn toggle_trigger(&self, source: Option<ActivationSource>) -> anyhow::Result<bool> {
        self.toggle_trigger_for_device(source, false)
    }
    pub fn toggle_touch_trigger(&self, source: ActivationSource) -> anyhow::Result<bool> {
        self.toggle_trigger_for_device(Some(source), true)
    }
    fn toggle_trigger_for_device(
        &self,
        source: Option<ActivationSource>,
        touch: bool,
    ) -> anyhow::Result<bool> {
        let state = self.state()?;
        // Disabled/read-only blocks Trigger input in both directions. Dismiss/Escape and an
        // application-owned open publication still have their independent close policies.
        if !state.available() {
            return Ok(false);
        }
        self.request_open_for_device(
            !state.open.get_val(),
            SelectChangeReason::TriggerPress,
            source,
            touch,
        )
    }
    pub fn request_open(
        &self,
        next: bool,
        reason: SelectChangeReason,
        source: Option<ActivationSource>,
    ) -> anyhow::Result<bool> {
        self.request_open_for_device(next, reason, source, false)
    }
    fn request_open_for_device(
        &self,
        next: bool,
        reason: SelectChangeReason,
        source: Option<ActivationSource>,
        touch: bool,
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
        let mut event = SelectChangeEvent::new(reason, source);
        if let Some(f) = callback {
            f(next, &mut event)?;
        }
        if event.is_canceled()
            || !self.0.alive.get()
            || self.0.generation.get() != generation
            || self.0.command.get() != command
            || (next && !state.available())
        {
            return Ok(false);
        }
        self.0.command.set(command.wrapping_add(1));
        if next {
            // Positioning belongs to the accepted opening, including delayed controlled opens.
            self.0.opened_by_touch.set(touch);
        }
        if !state.controlled_open && state.open.revision() == revision {
            state.open.set(next);
        }
        if next {
            self.0.opening_last.set(false);
            self.force_mount();
        }
        self.invalidate();
        Ok(true)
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
    pub fn complete(&self, open: bool) -> anyhow::Result<()> {
        if !self.0.alive.get() || self.state()?.open.get_val() != open {
            return Ok(());
        }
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
