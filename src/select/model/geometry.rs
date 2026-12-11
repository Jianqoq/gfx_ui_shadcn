//! Trigger/value leases and measured geometry stay within their native window.
use super::*;
impl<T: Clone + PartialEq + 'static> Model<T> {
    pub fn register_trigger(
        &self,
        ctx: &mut BuildContext,
        id: ElementId,
        geometry: &StateCell<Option<crate::anchored::AnchorRect>>,
        bindings: &Bindings,
    ) -> anyhow::Result<()> {
        self.validate(ctx)?;
        self.register_pointer(ctx, id)?;
        self.0.trigger.set(Some(id));
        let weak = self.context();
        bindings.watch(geometry, move |bounds| {
            if let Ok(m) = weak.model()
                && m.0.trigger.get() == Some(id)
                && m.0.anchor.get_val() != bounds
            {
                m.0.anchor.set(bounds);
                m.0.redraw.set(true);
            }
        });
        let weak = self.context();
        bindings.on_retire(move || {
            if let Ok(m) = weak.model()
                && m.0.trigger.get() == Some(id)
            {
                m.observe_pointer_navigation(false);
                m.cancel_pointer();
                m.cancel_opening_release();
                m.0.trigger.set(None);
                m.0.anchor.set(None);
            }
        });
        Ok(())
    }
    pub fn trigger_id(&self) -> Option<ElementId> {
        self.0.trigger.get()
    }
    pub fn anchor(&self) -> Option<crate::anchored::AnchorRect> {
        self.0.anchor.get_val()
    }
    pub fn value_is_measured(&self) -> bool {
        self.0.value_owner.get().is_none() || self.0.value_text.get_val().is_some()
    }
    pub fn value_geometry(&self) -> Option<crate::anchored::AnchorRect> {
        self.0.value_text.get_val()
    }
    pub fn value_state(&self) -> State<crate::select::SelectValueState<T>> {
        if let Some(state) = self.0.value_state.borrow().as_ref() {
            return state.clone();
        }
        let initial = self.state().ok().map(|state| {
            let value = state.value.get_ref().clone();
            crate::select::SelectValueState {
                placeholder: !state.has_selected_value(&value),
                value,
            }
        });
        self.0
            .value_state
            .borrow_mut()
            .get_or_insert_with(|| State::new(initial.unwrap_or_default()))
            .clone()
    }
    pub fn register_value(
        &self,
        ctx: &BuildContext,
        id: ElementId,
        geometry: &StateCell<Option<crate::anchored::AnchorRect>>,
        semantic_value: Option<State<String>>,
        bindings: &Bindings,
    ) -> anyhow::Result<()> {
        self.validate(ctx)?;
        self.0.value_owner.set(Some(id));
        self.0
            .view
            .authored_value
            .set_if_changed(semantic_value.as_ref().map(|value| value.get_ref().clone()));
        if let Some(value) = semantic_value {
            let context = self.context();
            let source = value.clone();
            let active = Rc::new(Cell::new(true));
            let live = active.clone();
            let watch = value.watch(move || {
                if live.get()
                    && let Ok(model) = context.model()
                    && model.0.value_owner.get() == Some(id)
                {
                    model
                        .0
                        .view
                        .authored_value
                        .set_if_changed(Some(source.get_ref().clone()));
                }
            });
            bindings.on_retire(move || {
                active.set(false);
                drop(watch);
            });
        }
        let c = self.context();
        bindings.watch(geometry, move |rect| {
            if let Ok(m) = c.model()
                && m.0.value_owner.get() == Some(id)
                && m.0.value_text.get_val() != rect
            {
                m.0.value_text.set(rect);
                m.0.redraw.set(true);
            }
        });
        let c = self.context();
        bindings.on_retire(move || {
            if let Ok(m) = c.model()
                && m.0.value_owner.get() == Some(id)
            {
                m.0.value_owner.set(None);
                m.0.value_text.set(None);
                m.0.view.authored_value.set_if_changed(None);
            }
        });
        Ok(())
    }
    pub fn popup_aligned(&self) -> bool {
        self.0.popup_aligned.get()
    }
    pub fn set_popup_aligned(&self, aligned: bool) {
        self.0.popup_aligned.set(aligned);
    }
    pub fn register_popup(
        &self,
        id: ElementId,
        list: ElementId,
        aligned: bool,
        bindings: &Bindings,
    ) {
        if self
            .0
            .popup_release
            .get()
            .is_some_and(|release| release.popup() != id)
        {
            self.0.popup_release.set(None);
        }
        if self.0.popup.replace(Some(id)) != Some(id) {
            self.0.view.popup_side.set_if_changed(None);
        }
        self.0.list.set(Some(list));
        self.0.redraw.set(true);
        self.set_popup_aligned(aligned && !self.opened_by_touch() && self.view().open.get_val());
        let c = self.context();
        bindings.on_retire(move || {
            if let Ok(m) = c.model()
                && m.0.popup.get() == Some(id)
            {
                m.0.popup.set(None);
                m.0.list.set(None);
                m.0.view.popup_side.set_if_changed(None);
                m.0.redraw.set(true);
                m.set_popup_aligned(false);
                m.cancel_pointer();
            }
        });
    }
}
