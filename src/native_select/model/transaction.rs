//! Commit native selectedness before input/change and guarantee controlled restoration.
use super::*;
impl Model {
    pub(super) fn publish(&self, publish_value: bool) {
        if !self.0.alive.get() {
            return;
        }
        self.refresh_availability();
        let (parts, text, value, snapshot) = {
            let s = self.0.selection.borrow();
            let nodes = self.0.nodes.borrow();
            // Only cheap flags are copied before notifying clients. Registry lookups are O(1),
            // no option text is cloned or reshaped on a selection/palette-only publication.
            let parts: Vec<_> = s
                .options
                .iter()
                .filter_map(|o| {
                    nodes.get(&o.key).and_then(Weak::upgrade).map(|n| {
                        (
                            n,
                            o.selected,
                            o.default_selected,
                            o.dirty,
                            o.grouped,
                            o.group_disabled,
                            o.disabled,
                        )
                    })
                })
                .collect();
            let selected = s.values();
            let snapshot = NativeSelectEvent {
                value: s.value().to_owned(),
                selected_index: s.index(),
                selected_values: selected.clone(),
            };
            let value = if s.multiple {
                NativeSelectValue::Multiple(selected)
            } else {
                NativeSelectValue::Single(s.index().map(|i| s.options[i].value.clone()))
            };
            (
                parts,
                s.index()
                    .map_or_else(String::new, |i| s.options[i].display()),
                value,
                snapshot,
            )
        };
        self.0.view.text.set_if_changed(text);
        for (node, selected, default_selected, dirty, grouped, group_disabled, disabled) in parts {
            {
                let mut data = node.data.borrow_mut();
                data.selected = selected;
                data.default_selected = default_selected;
                data.dirty = dirty;
                data.grouped = grouped;
                data.group_disabled = group_disabled;
            }
            node.selected.set_if_changed(selected);
            node.effective_disabled
                .set_if_changed(disabled || group_disabled);
        }
        self.0.view.selection.set_if_changed(snapshot);
        if let Ok(c) = self.configuration()
            && publish_value
            && !c.state.controlled
        {
            // Record the imminent own publication before observers run; duplicate-value identity
            // must never be collapsed by reapplying our serialized selection as an external value.
            if *c.state.value.get_ref() != value {
                self.0
                    .published
                    .set(c.state.value.revision().wrapping_add(1));
                c.state.value.set_if_changed(value);
                self.0.published.set(c.state.value.revision());
            }
        }
        self.0.redraw.set(true);
    }
    pub fn choose(&self, id: ElementId, toggle: bool, extend: bool) -> anyhow::Result<()> {
        self.commit(id, toggle, extend, false)
    }
    pub(super) fn commit(
        &self,
        id: ElementId,
        toggle: bool,
        extend: bool,
        allow_hidden: bool,
    ) -> anyhow::Result<()> {
        self.refresh_availability();
        // A copied input callback can arrive before the next collection/layout preparation.
        // Current live registration, not stale selectedness in that cache, authorizes a commit.
        if !self
            .0
            .nodes
            .borrow()
            .get(&id)
            .and_then(Weak::upgrade)
            .is_some_and(|n| n.alive.get())
        {
            return Ok(());
        }
        self.0.initialized.set(true);
        if self.0.view.disabled.get_val() {
            return Ok(());
        }
        let c = self.configuration()?;
        let generation = self.0.generation.get();
        let before = {
            let s = self.0.selection.borrow();
            s.options
                .iter()
                .filter(|o| o.selected)
                .map(|o| o.key)
                .collect::<Vec<_>>()
        };
        {
            let mut s = self.0.selection.borrow_mut();
            let Some(i) = s
                .options
                .iter()
                .position(|o| o.key == id && !o.disabled() && (allow_hidden || !o.hidden))
            else {
                return Ok(());
            };
            if s.multiple && extend {
                let anchor = self
                    .0
                    .anchor
                    .get()
                    .and_then(|id| s.options.iter().position(|o| o.key == id))
                    .unwrap_or(i);
                for (n, o) in s.options.iter_mut().enumerate() {
                    if !o.disabled() && !o.hidden {
                        o.selected = (anchor.min(i)..=anchor.max(i)).contains(&n);
                        o.dirty = true;
                    }
                }
            } else if s.multiple && toggle {
                let selected = s.options[i].selected;
                s.set_selected(i, !selected);
                self.0.anchor.set(Some(id));
            } else {
                s.set_index(Some(i));
                self.0.anchor.set(Some(id));
            }
        }
        self.0.cursor.set(Some(id));
        let after = {
            let s = self.0.selection.borrow();
            s.options
                .iter()
                .filter(|o| o.selected)
                .map(|o| o.key)
                .collect::<Vec<_>>()
        };
        // HTML selection is committed before input/change; notifications cannot cancel it.
        // Controlled restoration is still guaranteed if a host notification returns an error.
        self.publish(true);
        let current = || self.0.alive.get() && self.0.generation.get() == generation;
        let result = (|| {
            if before != after && current() {
                if let Some(handler) = c.events.on_input {
                    handler(&self.snapshot())?;
                }
                if current()
                    && let Some(handler) = c.events.on_change
                {
                    handler(&self.snapshot())?;
                }
            }
            Ok(())
        })();
        if current() {
            if c.state.controlled {
                self.apply_property();
            }
            if !self.0.view.multiple.get_val() {
                self.0.view.open.set_if_changed(false);
            }
        }
        result
    }
}
