//! Commit native selectedness before input/change and guarantee controlled restoration.
use super::*;
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum CommitSource {
    User,
    Space,
    Typeahead,
    Popup,
    Accessibility,
}
impl Model {
    pub(super) fn publish(&self, publish_value: bool) {
        if !self.0.alive.get() {
            return;
        }
        self.refresh_availability();
        let (parts, value, snapshot) = {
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
            (parts, value, snapshot)
        };
        self.publish_caption();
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
        self.commit(Some(id), toggle, extend, CommitSource::User)
    }
    pub fn choose_accessibility(&self, id: ElementId) -> anyhow::Result<()> {
        self.commit(Some(id), true, false, CommitSource::Accessibility)
    }
    // Ctrl+A selects the entire available range before publishing one native input/change
    // transaction. Committing each row would restore controlled values between options.
    pub(super) fn select_all(&self) -> anyhow::Result<()> {
        let c = self.configuration()?;
        let generation = self.0.generation.get();
        self.remember_notification_selection();
        let Some(last) = self
            .0
            .listbox
            .select_all(&mut self.0.selection.borrow_mut())
        else {
            return Ok(());
        };
        self.request_reveal(Some(last));
        self.finish_commit(c, generation, CommitSource::User, false)
    }
    pub(super) fn commit(
        &self,
        id: Option<ElementId>,
        toggle: bool,
        extend: bool,
        source: CommitSource,
    ) -> anyhow::Result<()> {
        self.refresh_availability();
        // A copied input callback can arrive before the next collection/layout preparation.
        // Current live registration, not stale selectedness in that cache, authorizes a commit.
        if id.is_some_and(|id| {
            !self
                .0
                .nodes
                .borrow()
                .get(&id)
                .and_then(Weak::upgrade)
                .is_some_and(|n| n.alive.get())
        }) || id.is_none() && source != CommitSource::Popup
        {
            return Ok(());
        }
        self.0.initialized.set(true);
        if self.0.view.disabled.get_val() && source != CommitSource::Popup {
            return Ok(());
        }
        let c = self.configuration()?;
        let generation = self.0.generation.get();
        let index = self.0.selection.borrow().options.iter().position(|o| {
            Some(o.key) == id
                && match source {
                    CommitSource::Popup => true,
                    CommitSource::Typeahead => !o.disabled(),
                    // Blink permits removing a preselected disabled cursor with Ctrl+Space.
                    // It cannot select it again or toggle a hidden row.
                    CommitSource::Space => !o.hidden && (!o.disabled() || o.selected),
                    CommitSource::User | CommitSource::Accessibility => !o.hidden && !o.disabled(),
                }
        });
        if id.is_some() && index.is_none() {
            return Ok(());
        }
        if matches!(source, CommitSource::User | CommitSource::Space)
            && self.0.selection.borrow().multiple
        {
            self.remember_notification_selection();
        }
        let closing_popup = source != CommitSource::Accessibility
            && !self.0.view.multiple.get_val()
            && self.0.view.open.get_val();
        if closing_popup {
            self.discard_popup();
        }
        if (source == CommitSource::Popup || closing_popup)
            && self.0.selection.borrow().index() == index
        {
            return Ok(());
        }
        let changed = {
            let mut s = self.0.selection.borrow_mut();
            // Listboxes compare their notification history, single selects compare identity.
            let changed = !s.multiple && s.index() != index;
            let listbox = &self.0.listbox;
            if let Some(i) = index {
                if s.multiple && extend {
                    listbox.extend(&mut s, i);
                } else if s.multiple && toggle {
                    listbox.additive_range(&s, s.options[i].key);
                    let selected = s.options[i].selected;
                    s.set_selected(i, !selected);
                } else {
                    s.set_index(Some(i));
                    if s.multiple {
                        listbox.start_range(id);
                    }
                }
            } else {
                s.set_index(None);
            }
            if s.multiple {
                listbox.cursor.set(id);
            }
            changed
        };
        self.finish_commit(c, generation, source, changed)
    }
    fn finish_commit(
        &self,
        c: Configuration,
        generation: u64,
        source: CommitSource,
        single_changed: bool,
    ) -> anyhow::Result<()> {
        let (notify_input, notify_change) = self.notification_flags(single_changed);
        // HTML selection is committed before input/change; notifications cannot cancel it.
        // Controlled restoration is still guaranteed if a host notification returns an error.
        self.publish(true);
        let current = || self.0.alive.get() && self.0.generation.get() == generation;
        let result = (|| {
            if notify_change && current() {
                if notify_input && let Some(handler) = c.events.on_input {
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
        if current() && c.state.controlled {
            self.apply_property();
        }
        if current() && source == CommitSource::Accessibility {
            self.refresh_accessibility_popup_focus();
        }
        result
    }
}
