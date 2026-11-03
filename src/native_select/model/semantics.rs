//! Expose the native logical option tree through weak real-part references, without extra rows.
use super::*;
use gfx_ui::semantics::SemanticChildren;
impl Model {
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
