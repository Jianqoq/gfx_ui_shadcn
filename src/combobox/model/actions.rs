//! Each outer command owns a token; callbacks may replace/retire the session without stale writes.
use super::*;
use gfx_ui::interaction::component_event::ActivationSource;
impl<T: Clone + PartialEq + 'static> Model<T> {
    pub(super) fn begin(&self) -> (u64, u64) {
        let command = self.0.command.get().wrapping_add(1);
        self.0.command.set(command);
        (self.generation(), command)
    }
    pub(super) fn current(&self, token: (u64, u64)) -> bool {
        self.valid(token.0) && self.0.command.get() == token.1
    }
    fn query(
        &self,
        next: String,
        reason: ComboboxChangeReason,
        source: Option<ActivationSource>,
        token: (u64, u64),
    ) -> anyhow::Result<bool> {
        let c = self.config()?;
        let revision = c.state.input_value.revision();
        if !propose(
            &next,
            reason,
            source,
            c.events.on_input_value_change.as_ref(),
        )? || !self.current(token)
        {
            return Ok(false);
        }
        if c.state.input_value.revision() != revision && *c.state.input_value.get_ref() != next {
            return Ok(false);
        }
        if !c.state.controlled_query && c.state.input_value.revision() == revision {
            c.state.input_value.set_if_changed(next);
        }
        self.invalidate();
        Ok(true)
    }
    pub(super) fn value(
        &self,
        next: ComboboxSelection<T>,
        reason: ComboboxChangeReason,
        source: Option<ActivationSource>,
        token: (u64, u64),
    ) -> anyhow::Result<bool> {
        let c = self.config()?;
        let revision = c.state.value.revision();
        let label = match &next {
            ComboboxSelection::Single(Some(v)) => (c.state.label)(v),
            _ => String::new(),
        };
        // An enabled rendered editor may clear selection under a disabled Root. Choosing an
        // option still requires Root availability; Source onChange owns this input-clear path.
        if !self.current(token)
            || !propose(&next, reason, source, c.events.on_value_change.as_ref())?
            || !self.current(token)
            || (!c.state.available() && reason != ComboboxChangeReason::InputClear)
        {
            return Ok(false);
        }
        if c.state.value.revision() != revision && *c.state.value.get_ref() != next {
            return Ok(false);
        }
        if !c.state.controlled_value && c.state.value.revision() == revision {
            c.state.value.set_if_changed(next.clone());
        }
        if !next.multiple() && !self.0.input_inside_popup.get_val() {
            self.query(label, reason, source, token)?;
        }
        self.invalidate();
        Ok(self.current(token))
    }
    fn open(
        &self,
        next: bool,
        reason: ComboboxChangeReason,
        source: Option<ActivationSource>,
        token: (u64, u64),
    ) -> anyhow::Result<bool> {
        let c = self.config()?;
        if c.state.open.get_val() == next {
            return Ok(true);
        }
        if next && !c.state.available() {
            return Ok(false);
        }
        let revision = c.state.open.revision();
        if !propose(&next, reason, source, c.events.on_open_change.as_ref())?
            || !self.current(token)
            || (next && !c.state.available())
        {
            return Ok(false);
        }
        if c.state.open.revision() != revision && c.state.open.get_val() != next {
            return Ok(false);
        }
        if !next
            && c.state.multiple()
            && !c.state.input_value.get_ref().is_empty()
            && (!self.0.input_inside_popup.get_val() || c.state.inline.get_val())
        {
            self.query(
                String::new(),
                ComboboxChangeReason::InputClear,
                source,
                token,
            )?;
        }
        if !self.current(token) {
            return Ok(false);
        }
        if !c.state.controlled_open && c.state.open.revision() == revision {
            c.state.open.set(next);
        }
        if next {
            self.0.opening.set(true);
        } else {
            self.set_active(None, ComboboxChangeReason::None, source)?;
            if self.current(token)
                && self.0.input_inside_popup.get_val()
                && !matches!(
                    reason,
                    ComboboxChangeReason::OutsidePress | ComboboxChangeReason::FocusOut
                )
            {
                self.queue_focus(
                    false,
                    self.0.input.get(),
                    !matches!(source, Some(ActivationSource::Pointer { .. })),
                );
            }
        }
        self.invalidate();
        Ok(self.current(token))
    }
    pub(super) fn sync_selection_query(&self, next: String) -> anyhow::Result<bool> {
        self.query(next, ComboboxChangeReason::None, None, self.begin())
    }
    pub fn request_open(
        &self,
        next: bool,
        reason: ComboboxChangeReason,
        source: Option<ActivationSource>,
    ) -> anyhow::Result<bool> {
        self.open(next, reason, source, self.begin())
    }
    pub fn editor_input(&self, next: &str) -> anyhow::Result<bool> {
        let c = self.config()?;
        // The native render owns physical editing availability. Source onChange accepts
        // its query even when Root is disabled; Root policy still prevents opening/choosing.
        let token = self.begin();
        let revision = c.state.input_value.revision();
        if !propose(
            &next.to_owned(),
            ComboboxChangeReason::InputChange,
            None,
            c.events.on_input_value_change.as_ref(),
        )? || !self.current(token)
        {
            return Ok(false);
        }
        // The editor must publish its own accepted transaction. Publishing here looked like an
        // external replacement and erased native undo/redo history on every keystroke.
        if c.state.input_value.revision() != revision {
            if *c.state.input_value.get_ref() == next {
                self.after_editor_input()?;
            }
            return Ok(false);
        }
        if c.state.controlled_query {
            self.input_policy(next, token)?;
            return Ok(false);
        }
        self.0.pending_editor.set(true);
        Ok(true)
    }
    pub fn after_editor_input(&self) -> anyhow::Result<()> {
        let query = self.config()?.state.input_value.get_ref().clone();
        let token = self.begin();
        self.input_policy(&query, token)?;
        Ok(())
    }
    fn input_policy(&self, next: &str, token: (u64, u64)) -> anyhow::Result<bool> {
        let c = self.config()?;
        // A newer edit supersedes a key intent waiting on rows from the previous query.
        self.0.pending_navigation.set(None);
        self.0.pending_enter.set(None);
        let has_query = !search_text(next).is_empty();
        self.0.query_changed.set(has_query);
        if has_query {
            self.0.query_changed_after_open.set(true);
        }
        if next.is_empty() && !c.state.multiple() && !c.state.value.get_ref().is_empty() {
            self.value(
                ComboboxSelection::Single(None),
                ComboboxChangeReason::InputClear,
                None,
                token,
            )?;
        }
        if !self.current(token) {
            return Ok(false);
        }
        if c.state.auto_highlight.get_val() == AutoHighlight::Never {
            self.set_active(None, ComboboxChangeReason::Keyboard, None)?;
        }
        if has_query {
            self.open(true, ComboboxChangeReason::InputChange, None, token)?;
        }
        Ok(self.current(token))
    }
    pub fn typeahead_choose(&self, value: T) -> anyhow::Result<bool> {
        let state = self.config()?.state;
        if !state.available() || state.multiple() || state.open.get_val() {
            return Ok(false);
        }
        self.value(
            ComboboxSelection::Single(Some(value)),
            ComboboxChangeReason::None,
            None,
            self.begin(),
        )
    }
    pub fn choose(
        &self,
        ctx: &BuildContext,
        item: T,
        source: Option<ActivationSource>,
    ) -> anyhow::Result<bool> {
        self.validate(ctx)?;
        let state = self.config()?.state;
        if !state.available() {
            return Ok(false);
        }
        self.0.form_focus.set(None);
        let generation = self.generation();
        let requests_submit = state.submit_on_item_click.get_val();
        let selected = self.select_item(&state, item, source)?;
        // Source requests submission after the selection event, even when the value
        // was vetoed. The form then validates and serializes the currently published value.
        if requests_submit
            && self.valid(generation)
            && self.config()?.state.submit_on_item_click.get_val()
            && let Some(target) = self.0.form_owner.request_submit(ctx)?
            && self.valid(generation)
        {
            self.0.form_focus.set(Some(target));
            self.0.redraw.set(true);
        }
        Ok(selected)
    }

    fn select_item(
        &self,
        state: &ComboboxState<T>,
        item: T,
        source: Option<ActivationSource>,
    ) -> anyhow::Result<bool> {
        let token = self.begin();
        let was_filtering = !search_text(&state.input_value.get_ref()).is_empty();
        let multiple = state.multiple();
        let next = state.next_selection(item);
        if !self.current(token)
            || !self.value(next, ComboboxChangeReason::ItemPress, source, token)?
        {
            return Ok(false);
        }
        if multiple {
            if was_filtering {
                if self.0.input_inside_popup.get_val() {
                    self.query(
                        String::new(),
                        ComboboxChangeReason::InputClear,
                        source,
                        token,
                    )?;
                } else {
                    self.open(false, ComboboxChangeReason::ItemPress, source, token)?;
                }
            }
        } else {
            self.open(false, ComboboxChangeReason::ItemPress, source, token)?;
        }
        Ok(self.current(token))
    }
    pub fn clear(
        &self,
        reason: ComboboxChangeReason,
        source: Option<ActivationSource>,
    ) -> anyhow::Result<bool> {
        let c = self.config()?;
        if !c.state.available() {
            return Ok(false);
        }
        let token = self.begin();
        let empty = if c.state.multiple() {
            ComboboxSelection::Multiple(Vec::new())
        } else {
            ComboboxSelection::Single(None)
        };
        if !self.query(String::new(), reason, source, token)? {
            return Ok(false);
        }
        self.set_active(None, ComboboxChangeReason::None, source)?;
        self.value(empty, reason, source, token)
    }
    pub fn remove_at(
        &self,
        index: usize,
        reason: ComboboxChangeReason,
        source: Option<ActivationSource>,
    ) -> anyhow::Result<bool> {
        let c = self.config()?;
        if !c.state.available() {
            return Ok(false);
        }
        let token = self.begin();
        let revision = c.state.value.revision();
        let snapshot = c.state.value.get_ref().clone();
        let ComboboxSelection::Multiple(mut values) = snapshot else {
            return Ok(false);
        };
        if index >= values.len() {
            return Ok(false);
        }
        let removed = values.remove(index);
        // Source ChipRemove preserves an unrelated option highlight. Keyboard deletion
        // deliberately clears it; sharing unconditional clearing lost that distinction.
        let clear_active = reason != ComboboxChangeReason::ChipRemove
            || self
                .active_node()
                .and_then(|node| node.value())
                .is_some_and(|value| (c.state.equal)(&value, &removed));
        // User equality/highlight callbacks may publish a new selection without starting
        // another command. Hold the snapshot revision across both callback boundaries.
        let current = || self.current(token) && c.state.value.revision() == revision;
        if !current() {
            return Ok(false);
        }
        if clear_active {
            self.set_active(None, ComboboxChangeReason::None, source)?;
        }
        if !current() {
            return Ok(false);
        }
        self.value(ComboboxSelection::Multiple(values), reason, source, token)
    }
    pub fn complete_close(&self) -> anyhow::Result<()> {
        let c = self.config()?;
        if c.state.open.get_val() {
            return Ok(());
        }
        if self.0.query_changed_after_open.replace(false) {
            self.invalidate();
        }
        let token = self.begin();
        let text = if c.state.multiple() || self.0.input_inside_popup.get_val() {
            String::new()
        } else {
            c.state.display_value()
        };
        if !self.current(token) {
            return Ok(());
        }
        if *c.state.input_value.get_ref() != text {
            let reason = if text.is_empty() {
                ComboboxChangeReason::InputClear
            } else {
                ComboboxChangeReason::None
            };
            self.query(text, reason, None, token)?;
        }
        Ok(())
    }
}
