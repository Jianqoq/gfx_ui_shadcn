//! Tree order, derived filtering and virtual highlight settle independently of native editing.
use super::*;
impl<T: Clone + PartialEq + 'static> Model<T> {
    pub fn prepare(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        self.validate(ctx)?;
        self.0.fieldset.prepare(ctx)?;
        self.0.direction.prepare(ctx)?;
        for _ in 0..64 {
            let Ok(config) = self.config() else {
                return Ok(());
            };
            let generation = self.generation();
            let stamp = (
                ctx.tree.structure_generation(),
                self.0.membership.get(),
                self.0.epoch.get(),
            );
            if self.0.prepared.get() == Some(stamp) {
                return Ok(());
            }
            let mut order = Vec::new();
            let mut stack = vec![self.0.list.get().unwrap_or(self.0.owner)];
            while let Some(id) = stack.pop() {
                if self
                    .0
                    .nodes
                    .borrow()
                    .get(&id)
                    .and_then(Weak::upgrade)
                    .is_some_and(|n| n.alive.get())
                {
                    order.push(id);
                }
                stack.extend(ctx.tree.children(id)?.into_iter().rev());
            }
            self.0.order.replace(order);
            let nodes = self.registered_members();
            let state = &config.state;
            let selection_revision = state.value.revision();
            let selection = state.value.get_ref().clone();
            self.0
                .selected_values
                .set_if_changed(selection.values().to_vec());
            if !self.valid(generation) || self.0.epoch.get() != stamp.2 {
                continue;
            }
            let query = state.input_value.get_ref().clone();
            let previous = self.0.last_value.replace(Some(selection_revision));
            if previous != Some(selection_revision)
                && !selection.multiple()
                && !self.0.input_inside_popup.get_val()
            {
                let label = match &selection {
                    ComboboxSelection::Single(Some(value)) => (state.label)(value),
                    _ => String::new(),
                };
                if !self.valid(generation) || self.0.epoch.get() != stamp.2 {
                    continue;
                }
                if query != label {
                    self.sync_selection_query(label)?;
                    continue;
                }
            }
            let close_query = self.0.close_query.get_ref().clone();
            let inputs = FilterInputs {
                generation,
                value: selection_revision,
                query: if close_query.is_some() {
                    QueryRevision::Closing(self.0.close_query.revision())
                } else {
                    QueryRevision::Editor(state.input_value.revision())
                },
                items: config.items.as_ref().map(State::revision),
                membership: self.0.membership.get(),
                topology: ctx.tree.structure_generation(),
                limit: state.limit.revision(),
                query_changed_after_open: self.0.query_changed_after_open.get(),
            };
            // Search-session state affects Source's filter bypass; virtual highlight/paint do not.
            // Preserve the derived collection and labels until an actual input revision changes.
            if self.0.filtered_at.get() != Some(inputs) {
                let selected_text = selection
                    .values()
                    .iter()
                    .map(|v| (state.label)(v))
                    .collect::<Vec<_>>()
                    .join(", ");
                let catalog = config
                    .items
                    .as_ref()
                    .map(|items| items.get_ref().clone())
                    .unwrap_or_else(|| nodes.iter().filter_map(Node::value).collect());
                let selected_label = match &selection {
                    ComboboxSelection::Single(Some(value)) => (state.label)(value),
                    _ => String::new(),
                };
                let query = close_query
                    .as_deref()
                    .unwrap_or_else(|| search_text(&query));
                let show_all = !self.0.query_changed_after_open.get()
                    && !selection.multiple()
                    && !selected_label.is_empty()
                    && selected_label.encode_utf16().count() == query.encode_utf16().count()
                    && config.filter.contains(&selected_label, query);
                let filter_query = if show_all { "" } else { query };
                let filter = config.filter.prepare(filter_query);
                let filtered: Vec<_> = catalog
                    .into_iter()
                    .filter(|value| {
                        if let Some(custom) = &state.filter {
                            custom(value, filter_query)
                        } else {
                            filter.contains(&(state.label)(value))
                        }
                    })
                    .take(state.limit.get_val().unwrap_or(usize::MAX))
                    .collect();
                if !self.valid(generation) || self.0.epoch.get() != stamp.2 {
                    continue;
                }
                for node in &nodes {
                    let visible = node
                        .value()
                        .is_some_and(|value| filtered.iter().any(|v| (state.equal)(v, &value)));
                    node.0.visible.set_if_changed(visible);
                }
                if !self.valid(generation) || self.0.epoch.get() != stamp.2 {
                    continue;
                }
                self.0.filtered.set_if_changed(filtered);
                self.0.view.text.set_if_changed(selected_text);
                if !self.valid(generation) || self.0.epoch.get() != stamp.2 {
                    continue;
                }
                self.0.filtered_at.set(Some(inputs));
            }
            let nodes = self.members();
            self.0.view.open.set_if_changed(state.open.get_val());
            self.0
                .view
                .disabled
                .set_if_changed(state.disabled.get_val());
            self.0.view.multiple.set_if_changed(selection.multiple());
            self.0.view.grid.set_if_changed(state.grid.get_val());
            self.0.view.has_value.set_if_changed(!selection.is_empty());
            self.0
                .view
                .empty
                .set_if_changed(self.0.filtered.get_ref().is_empty());
            let active = self.0.active.get_val();
            if active.is_some_and(|id| !nodes.iter().any(|n| n.id() == id)) {
                self.set_active(None, ComboboxChangeReason::None, None)?;
            }
            if !state.open.get_val() {
                self.0.pending_navigation.set(None);
                self.0.pending_enter.set(None);
                self.set_active(None, ComboboxChangeReason::None, None)?;
            } else if let Some(last) = self.0.pending_navigation.take() {
                let target = if last { nodes.last() } else { nodes.first() };
                if let Some(target) = target {
                    self.set_active(Some(target.id()), ComboboxChangeReason::Keyboard, None)?;
                    if let Some(pending) = self.0.pending_enter.take()
                        && self.valid(pending.generation)
                        && state.open.get_val()
                        && state.open.revision() == pending.open
                        && state.value.revision() == pending.selection
                        && state.input_value.revision() == pending.query
                        && self.0.active.get_val() == Some(target.id())
                    {
                        target.choose(ctx, Some(pending.source))?;
                    }
                } else {
                    self.0.pending_navigation.set(Some(last));
                }
            } else {
                let opening = self.0.opening.replace(false);
                let changed = self.0.query_changed.replace(false);
                let initial = if opening {
                    nodes
                        .iter()
                        .find(|n| n.value().is_some_and(|v| state.selected(&v)))
                } else {
                    None
                };
                if let Some(node) = initial {
                    self.set_active(Some(node.id()), ComboboxChangeReason::None, None)?;
                } else if (opening && state.auto_highlight.get_val() == AutoHighlight::Always)
                    || (changed && state.auto_highlight.get_val() != AutoHighlight::Never)
                {
                    self.set_active(
                        nodes.first().map(Node::id),
                        ComboboxChangeReason::None,
                        None,
                    )?;
                }
                // The native list can register before its queued children. Keep opening
                // intent until rows arrive; checking only for a list ID lost initial selection.
                if opening && nodes.is_empty() {
                    self.0.opening.set(true);
                }
            }
            for node in &nodes {
                node.publish(state, self.0.active.get_val());
            }
            if self.valid(generation) && self.0.epoch.get() == stamp.2 {
                self.0.prepared.set(Some(stamp));
                return Ok(());
            }
        }
        anyhow::bail!("Combobox state did not stabilize")
    }
}
