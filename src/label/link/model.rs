//! Label-owned association and focus state; native controls keep their own event policy.
use super::{LabelTarget, order::Order};
use gfx_ui::{ids::ElementId, var::StateCell};
use std::cell::RefCell;
#[derive(Default)]
pub(super) struct Model {
    pub label: StateCell<Option<ElementId>>,
    pub target: StateCell<Option<ElementId>>,
    explicit_target: StateCell<bool>,
    requested_target: StateCell<Option<ElementId>>,
    scope_target: StateCell<Option<LabelTarget>>,
    implicit_allowed: StateCell<bool>,
    pub order: RefCell<Order>,
    focused_control: StateCell<Option<(ElementId, bool)>>,
    pub focus_visible: StateCell<bool>,
    pub active: StateCell<bool>,
}
impl Model {
    pub fn rebind(&self, target: Option<ElementId>, implicit_control: bool) {
        self.configure_target(target.is_some(), target, implicit_control);
    }

    pub fn defer_native_target(&self) {
        self.configure_target(true, None, false);
    }

    pub fn resolve_native_target(&self, target: Option<ElementId>) {
        self.requested_target.set_if_changed(target);
        self.refresh_target();
    }

    fn configure_target(&self, explicit: bool, target: Option<ElementId>, implicit_control: bool) {
        self.active.set(true);
        self.explicit_target.set(explicit);
        self.requested_target.set(target);
        self.implicit_allowed.set(implicit_control);
        self.refresh_target();
    }
    pub fn set_scope_target(&self, target: Option<LabelTarget>) {
        self.scope_target.set_if_changed(target);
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
        } else if let Some(control) = self.scope_target.get_val() {
            (!control.disabled).then_some(control.id)
        } else if self.implicit_allowed.get_val() {
            self.order.borrow().descendants.first().copied()
        } else {
            None
        };
        self.target.set_if_changed(target);
        self.refresh_focus();
    }
    pub fn focus_only_target(&self) -> Option<(ElementId, bool)> {
        let target = self.target.get_val()?;
        match self
            .scope_target
            .get_val()
            .filter(|control| control.id == target)
        {
            Some(control) => (!control.disabled).then_some((target, control.force_focus_visible)),
            None => Some((target, true)),
        }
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

#[cfg(test)]
mod tests {
    use super::*;
    use gfx_ui::{build::Widget, elements::Rect, testing::with_build_context};

    #[test]
    fn a_native_label_keeps_its_explicit_target_when_the_field_context_changes() {
        with_build_context(|ctx| {
            let explicit = Rect::build(ctx).unwrap();
            let scoped = Rect::build(ctx).unwrap();
            let model = Model::default();
            model.rebind(Some(explicit.id()), false);
            model.set_scope_target(Some(LabelTarget {
                id: scoped.id(),
                disabled: false,
                force_focus_visible: false,
            }));
            assert_eq!(model.target.get_val(), Some(explicit.id()));
            model.rebind(None, false);
            assert_eq!(model.target.get_val(), Some(scoped.id()));
            assert_eq!(model.focus_only_target(), Some((scoped.id(), false)));
            model.order.borrow_mut().descendants.push(explicit.id());
            model.rebind(None, true);
            model.set_scope_target(Some(LabelTarget {
                id: scoped.id(),
                disabled: true,
                force_focus_visible: true,
            }));
            assert_eq!(model.target.get_val(), None);
            model.rebind(Some(scoped.id()), true);
            assert_eq!(
                model.focus_only_target(),
                None,
                "A disabled registered input remains unavailable with an explicit target"
            );
            model.set_scope_target(Some(LabelTarget {
                id: scoped.id(),
                disabled: false,
                force_focus_visible: true,
            }));
            assert_eq!(model.focus_only_target(), Some((scoped.id(), true)));
            model.rebind(None, true);
            model.order.borrow_mut().descendants.clear();
            model.set_scope_target(None);
            assert_eq!(model.target.get_val(), None);
        });
    }
}
