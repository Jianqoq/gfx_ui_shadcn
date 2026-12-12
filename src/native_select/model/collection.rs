//! Reconcile committed real tree order only when membership, structure or attributes change.
use super::*;
impl Model {
    pub fn prepare(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        self.validate(ctx)?;
        self.0.fieldset.prepare(ctx)?;
        if self.0.configuration.borrow().is_none() {
            return Ok(());
        }
        // Disabling a native open select triggers blur/cancel and applies its cached preview.
        // Run the fallible notification at the normal prepare barrier, never inside a State watcher.
        if self.0.view.disabled.get_val() && self.0.view.open.get_val() {
            self.dismiss_popup()?;
        }
        let stamp = (ctx.tree.structure_generation(), self.0.epoch.get());
        if self.0.prepared.get() == Some(stamp) && self.0.initialized.get() {
            return Ok(());
        }
        let live: HashMap<_, _> = self
            .0
            .nodes
            .borrow()
            .iter()
            .filter_map(|(id, w)| w.upgrade().filter(|n| n.alive.get()).map(|n| (*id, n)))
            .collect();
        let groups: HashMap<_, _> = self
            .0
            .groups
            .borrow()
            .iter()
            .filter_map(|(id, w)| w.upgrade().filter(|g| g.alive.get()).map(|g| (*id, g)))
            .collect();
        let mut next = Vec::new();
        let mut list_indices = HashMap::new();
        let mut list_order = Vec::new();
        let mut logical_order: HashMap<Option<ElementId>, Vec<ElementId>> = HashMap::new();
        let mut stack = vec![(self.0.owner, None)];
        let mut measurement = Vec::new();
        let mut popup_measurement = None;
        let mut group_measurement = Vec::new();
        let mut grouped_measurement = Vec::new();
        while let Some((id, parent_group)) = stack.pop() {
            if groups.contains_key(&id) || live.contains_key(&id) {
                logical_order
                    .entry(parent_group.as_ref().map(|g: &Rc<group::Entry>| g.id))
                    .or_default()
                    .push(id);
                list_indices.insert(id, list_indices.len());
                list_order.push(id);
            }
            let group = groups.get(&id).cloned().or(parent_group);
            if let Some(g) = groups.get(&id) {
                group_measurement.push(g.label.borrow().clone());
            }
            if let Some(node) = live.get(&id) {
                node.group_id.set_if_changed(group.as_ref().map(|g| g.id));
                let mut data = node.data.borrow().clone();
                data.grouped = group.is_some();
                data.group_disabled = group.as_ref().is_some_and(|g| g.disabled.get_val());
                data.disabled = node.disabled.get_val();
                data.hidden = node.hidden.get_val();
                next.push(data);
            }
            stack.extend(
                ctx.tree
                    .children(id)?
                    .into_iter()
                    .rev()
                    .map(|id| (id, group.clone())),
            );
        }
        {
            let mut selection = self.0.selection.borrow_mut();
            // Structural changes retain every surviving option's dirty/default/selected flags.
            // A stable value publication never re-enters this membership reconciliation.
            for i in (0..selection.options.len()).rev() {
                if !next.iter().any(|n| n.key == selection.options[i].key) {
                    selection.remove(i);
                }
            }
            for (i, mut data) in next.into_iter().enumerate() {
                if let Some(position) = selection.options.iter().position(|o| o.key == data.key) {
                    let old = selection.options.remove(position);
                    data.selected = old.selected;
                    data.default_selected = old.default_selected;
                    data.dirty = old.dirty;
                    selection.options.insert(i, data);
                } else {
                    selection.insert(i, data);
                }
            }
            if !self.0.initialized.get() && !ctx.has_pending_widget_mutations() {
                selection.initialize();
                let c = self.configuration()?;
                if let Some(initial) = &c.state.initial {
                    selection.apply_property(initial.values(), !c.state.controlled);
                }
                self.0.initialized.set(true);
            }
            if !selection.multiple
                && selection
                    .options
                    .iter()
                    .any(|option| option.hidden || option.grouped)
            {
                popup_measurement = Some(Vec::new());
            }
            for option in &selection.options {
                // A hidden option keeps its selection and form identity but contributes no
                // inline box. The single-select caption has its own measurement contract.
                if selection.multiple && option.hidden {
                    continue;
                }
                if option.grouped && !option.hidden {
                    grouped_measurement.push(option.display());
                }
                if !option.grouped || !selection.multiple {
                    measurement.push(format!(
                        "{}{}",
                        if option.grouped { "    " } else { "" },
                        option.display()
                    ));
                }
                if !option.hidden
                    && !option.grouped
                    && let Some(popup) = &mut popup_measurement
                {
                    popup.push(option.display());
                }
            }
        }
        self.0.list_indices.replace(list_indices);
        if *self.0.list_order.borrow() != list_order {
            self.clear_notification_selection();
        }
        self.0.list_order.replace(list_order);
        self.0.logical_order.replace(logical_order);
        self.refresh_popup_candidate();
        self.0.view.has_groups.set_if_changed(!groups.is_empty());
        self.0
            .view
            .has_grouped
            .set_if_changed(!grouped_measurement.is_empty());
        self.0.view.measure.set_if_changed(measurement.join("\n"));
        self.0
            .view
            .popup_measure
            .set_if_changed(popup_measurement.map(|options| options.join("\n")));
        self.0
            .view
            .group_measure
            .set_if_changed(group_measurement.join("\n"));
        self.0
            .view
            .grouped_measure
            .set_if_changed(grouped_measurement.join("\n"));
        self.0.availability_dirty.set(true);
        self.publish(self.0.initialized.get());
        self.0.prepared.set(Some(stamp));
        Ok(())
    }
}

impl Model {
    pub(super) fn withdraw_option(&self, id: ElementId) {
        self.clear_notification_selection();
        self.0.listbox.withdraw(id);
        self.0.nodes.borrow_mut().remove(&id);
        let index = self
            .0
            .selection
            .borrow()
            .options
            .iter()
            .position(|o| o.key == id);
        if let Some(index) = index {
            self.0.selection.borrow_mut().remove(index);
        }
        self.availability_changed();
        self.refresh_popup_candidate();
        self.publish(self.0.initialized.get());
    }
}
