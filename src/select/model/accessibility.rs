//! The Trigger controls the currently mounted List, independently of Popup placement and focus.
use super::*;
use gfx_ui::semantics::SemanticTargets;
impl<T: Clone + PartialEq + 'static> Model<T> {
    pub fn controlled_list(&self) -> SemanticTargets {
        let owner = self.context();
        SemanticTargets::computed(move || {
            let Ok(model) = owner.model() else {
                return Vec::new();
            };
            if model.view().open.get_val() {
                model.0.list.get().into_iter().collect()
            } else {
                Vec::new()
            }
        })
    }
}
