use super::*;
impl<T: Clone + PartialEq + 'static> Model<T> {
    pub fn request_open(
        &self,
        next: bool,
        reason: SelectChangeReason,
        source: Option<ActivationSource>,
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
        let Some(value) = node.value() else {
            return Ok(false);
        };
        let next = state.choosing(value);
        let generation = self.0.generation.get();
        let multiple = state.value.get_ref().multiple();
        let callback = self
            .0
            .configuration
            .borrow()
            .as_ref()
            .and_then(|c| c.events.on_value_change.clone());
        let accepted = state.propose(
            next,
            || {
                self.0.alive.get()
                    && self.0.generation.get() == generation
                    && node.alive()
                    && !node.disabled()
            },
            |value| {
                let mut event = SelectChangeEvent::new(reason, source);
                if let Some(f) = callback {
                    f(value, &mut event)?;
                }
                Ok(!event.is_canceled())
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
