use super::*;
impl<T: Clone + PartialEq + 'static> Model<T> {
    pub(super) fn members(&self) -> Vec<Node<T>> {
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
            if self.0.structure.get() != Some(key) {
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
            let selected = state.value.get_ref().clone();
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
            if open && !self.0.previous_open.replace(open) {
                self.0.active.set_if_changed(self.initial_target(false));
            } else if !open {
                self.0.previous_open.set(false);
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
    pub fn register_trigger(
        &self,
        ctx: &BuildContext,
        id: ElementId,
        geometry: &StateCell<Option<crate::anchored::AnchorRect>>,
        bindings: &Bindings,
    ) -> anyhow::Result<()> {
        self.validate(ctx)?;
        self.0.trigger.set(Some(id));
        let weak = self.context();
        bindings.watch(geometry, move |bounds| {
            if let Ok(m) = weak.model()
                && m.0.trigger.get() == Some(id)
            {
                m.0.anchor.set_if_changed(bounds);
            }
        });
        let weak = self.context();
        bindings.on_retire(move || {
            if let Ok(m) = weak.model()
                && m.0.trigger.get() == Some(id)
            {
                m.0.trigger.set(None);
                m.0.anchor.set(None);
            }
        });
        Ok(())
    }
    pub fn active(&self) -> StateCell<Option<ElementId>> {
        self.0.active.clone()
    }
    pub fn highlight(&self, node: &Node<T>) {
        if node.alive() && self.0.view.open.get_val() {
            self.0.active.set_if_changed(Some(node.id()));
            self.invalidate()
        }
    }
}
