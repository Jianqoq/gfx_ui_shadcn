//! Label-owned association and focus state; native controls keep their own event policy.
use super::order::Order;
use gfx_ui::{ids::ElementId, var::StateCell};
use std::cell::RefCell;
#[derive(Default)]
pub(super) struct Model {
    pub label: StateCell<Option<ElementId>>,
    pub target: StateCell<Option<ElementId>>,
    explicit_target: StateCell<bool>,
    requested_target: StateCell<Option<ElementId>>,
    implicit_allowed: StateCell<bool>,
    pub order: RefCell<Order>,
    focused_control: StateCell<Option<(ElementId, bool)>>,
    pub focus_visible: StateCell<bool>,
    pub active: StateCell<bool>,
}
impl Model {
    pub fn rebind(&self, target: Option<ElementId>, implicit_control: bool) {
        self.active.set(true);
        self.explicit_target.set(target.is_some());
        self.requested_target.set(target);
        self.implicit_allowed.set(implicit_control);
        self.refresh_target();
    }
    pub(super) fn has_explicit_target(&self) -> bool {
        self.explicit_target.get_val()
    }
    pub fn refresh_target(&self) {
        let target = if !self.active.get_val() {
            None
        } else if self.explicit_target.get_val() {
            self.requested_target.get_val()
        } else if self.implicit_allowed.get_val() {
            self.order.borrow().descendants.first().copied()
        } else {
            None
        };
        self.target.set_if_changed(target);
        self.refresh_focus();
    }
    fn refresh_focus(&self) {
        self.focus_visible.set_if_changed(
            self.active.get_val()
                && self.focused_control.get_val().is_some_and(|(id, visible)| {
                    visible && self.order.borrow().descendants.contains(&id)
                }),
        );
    }
    pub fn focused(&self, id: ElementId, visible: bool, text_input: bool) {
        if self.active.get_val() {
            self.focused_control
                .set_if_changed(Some((id, visible || text_input)));
            self.refresh_focus();
        }
    }
    pub fn blurred(&self, id: ElementId) {
        if self
            .focused_control
            .get_val()
            .is_some_and(|(owner, _)| owner == id)
        {
            self.focused_control.set(None);
        }
        self.refresh_focus();
    }
    pub fn remove_control(&self, id: ElementId) {
        self.order.borrow_mut().remove(id);
        if self.requested_target.get_val() == Some(id) {
            self.requested_target.set(None);
        }
        self.blurred(id);
        self.refresh_target();
    }
    pub fn retire(&self) {
        self.active.set(false);
        self.order.borrow_mut().retire();
        self.target.set(None);
        self.focused_control.set(None);
        self.focus_visible.set(false);
    }
}
