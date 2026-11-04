use super::*;
impl<T: Clone + PartialEq + 'static> Model<T> {
    pub(in crate::select) fn members(&self) -> Vec<Node<T>> {
        let nodes = self.0.nodes.borrow();
        self.0
            .order
            .borrow()
            .iter()
            .filter_map(|id| nodes.get(id)?.upgrade())
            .filter(|n| n.alive.get())
            .map(Node)
            .collect()
    }
    pub fn prepare(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        self.validate(ctx)?;
        self.0.fieldset.prepare(ctx)?;
        let mut registered = false;
        for _ in 0..64 {
            let Ok(state) = self.state() else {
                return Ok(());
            };
            let stamp = (
                ctx.tree.structure_generation(),
                self.0.membership.get(),
                self.0.epoch.get(),
            );
            if self.0.prepared.get() == Some(stamp) {
                return Ok(());
            }
            let generation = self.0.generation.get();
            let key = (stamp.0, stamp.1);
            let structure_changed = self.0.structure.get() != Some(key);
            registered |= structure_changed;
            if structure_changed {
                let mut order = Vec::new();
                let mut stack = vec![self.0.owner];
                while let Some(id) = stack.pop() {
                    if self
                        .0
                        .nodes
                        .borrow()
                        .get(&id)
                        .and_then(Weak::upgrade)
                        .is_some_and(|n| n.alive.get())
                    {
                        order.push(id)
                    }
                    stack.extend(ctx.tree.children(id)?.into_iter().rev());
                }
                self.0.order.replace(order);
                self.0.structure.set(Some(key));
            }
            let nodes = self.members();
            self.reconcile_members(&nodes)?;
            if !self.0.alive.get() {
                return Ok(());
            }
            if self.0.generation.get() != generation || self.0.epoch.get() != stamp.2 {
                continue;
            }
            self.sync_navigation(&nodes, &state, registered);
            self.sync_typing(&state);
            let selected = state.value.get_ref().clone();
            self.0.view.multiple.set_if_changed(selected.multiple());
            let text = selected
                .values()
                .iter()
                .map(|v| {
                    if state.custom_label {
                        (state.label)(v)
                    } else {
                        nodes
                            .iter()
                            .find(|n| n.matches(v, &state))
                            .map(|n| n.label())
                            .unwrap_or_else(|| (state.label)(v))
                    }
                })
                .collect::<Vec<_>>()
                .join(", ");
            let empty = match &selected {
                SelectSelection::Single(value) => value
                    .as_ref()
                    .is_none_or(|v| (state.submission)(v).is_empty()),
                SelectSelection::Multiple(values) => values.is_empty(),
            };
            self.0.view.empty.set_if_changed(empty);
            self.0.view.text.set_if_changed(text);
            let open = state.open.get_val();
            if open {
                if !self.0.previous_open.replace(true) {
                    self.0.needs_initial.set(true);
                }
                // Lazy portal children can commit after open=true was first prepared. Resolve
                // entry once a real item exists; intentional later highlight clearing stays clear.
                if self.0.needs_initial.get()
                    && let Some(id) = self.initial_target(self.0.opening_last.get())
                {
                    self.activate(id, false);
                    self.0.needs_initial.set(false);
                }
            } else {
                self.0.active_slot.set(None);
                self.0.active.set_if_changed(None);
                self.0.previous_open.set(false);
                self.0.needs_initial.set(false);
            }
            for node in nodes {
                node.publish(&state, self.0.active.get_val());
            }
            if !self.0.alive.get() {
                return Ok(());
            }
            if self.0.generation.get() == generation && self.0.epoch.get() == stamp.2 {
                self.0.prepared.set(Some(stamp));
                return Ok(());
            }
        }
        anyhow::bail!("Select state did not stabilize")
    }
}

impl<T: Clone + PartialEq + 'static> Model<T> {
    pub fn alignment_node(&self) -> Option<Node<T>> {
        let nodes = self.members();
        let state = self.state().ok()?;
        match state.value.get_ref().values().last() {
            Some(v) => nodes.into_iter().find(|n| n.matches(v, &state)),
            None => nodes.into_iter().next(),
        }
    }
}
