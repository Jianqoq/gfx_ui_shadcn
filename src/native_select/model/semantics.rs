//! Expose the native logical option tree through weak real-part references, without extra rows.
use super::*;
use gfx_ui::semantics::SemanticChildren;
impl Model {
    pub fn accessibility_active_descendant(&self) -> gfx_ui::semantics::SemanticTarget {
        let context = self.context();
        gfx_ui::semantics::SemanticTarget::computed(move || {
            let inner = context.0.upgrade().filter(|inner| inner.alive.get())?;
            if !inner.view.multiple.get_val() {
                return inner.popup.active.get_val();
            }
            if !inner.view.focused.get_val() {
                return None;
            }
            inner.listbox.cursor.get().or_else(|| {
                let selection = inner.selection.borrow();
                selection.index().map(|i| selection.options[i].key)
            })
        })
    }
    pub fn logical_children(&self, parent: Option<ElementId>) -> SemanticChildren {
        let context = self.context();
        SemanticChildren::computed(move || {
            let Ok(model) = context.model() else {
                return Vec::new();
            };
            let order = model.0.logical_order.borrow();
            let Some(children) = order.get(&parent) else {
                return Vec::new();
            };
            let nodes = model.0.nodes.borrow();
            let groups = model.0.groups.borrow();
            let multiple = model.0.view.multiple.get_val();
            children
                .iter()
                .filter_map(|id| {
                    if let Some(node) = nodes.get(id).and_then(Weak::upgrade) {
                        (node.alive.get() && (!multiple || !node.hidden.get_val()))
                            .then(|| node.semantic.clone())
                    } else {
                        groups
                            .get(id)
                            .and_then(Weak::upgrade)
                            .filter(|group| group.alive.get())
                            .map(|group| group.semantic.clone())
                    }
                })
                .collect()
        })
    }
}
