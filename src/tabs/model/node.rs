//! A registration owns no widget or root; its native owner and replacement lease retire it.
use super::*;
use gfx_ui::{build::InteractionHandle, semantics::SemanticsHandle, var::StateCell};
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::tabs) enum Kind {
    Tab,
    Panel,
}
pub(super) struct Inner<T: Clone + PartialEq + 'static> {
    pub alive: Cell<bool>,
    model: TabsContext<T>,
    id: ElementId,
    kind: Kind,
    list: Option<ElementId>,
    value: RefCell<Option<T>>,
    disabled: StateCell<bool>,
    pub selected: StateCell<bool>,
    handle: InteractionHandle,
    semantics: SemanticsHandle,
    position: Cell<Option<(f32, f32)>>,
    bindings: Bindings,
}
pub(in crate::tabs) struct Node<T: Clone + PartialEq + 'static>(pub(super) Rc<Inner<T>>);
impl<T: Clone + PartialEq + 'static> Clone for Node<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
struct Lease<T: Clone + PartialEq + 'static>(Weak<Inner<T>>);
impl<T: Clone + PartialEq + 'static> Drop for Lease<T> {
    fn drop(&mut self) {
        if let Some(n) = self.0.upgrade() {
            Node(n).retire();
        }
    }
}
impl<T: Clone + PartialEq + 'static> Node<T> {
    pub fn new(
        ctx: &mut BuildContext,
        root: &mut impl Widget,
        model: &Model<T>,
        kind: Kind,
        list: Option<ElementId>,
        value: T,
        disabled: StateCell<bool>,
    ) -> anyhow::Result<Self> {
        model.validate(ctx)?;
        anyhow::ensure!(ctx.tree.has_node(root.id()), "Tabs member has retired");
        // Seed the actual value before style bindings observe it. Otherwise an explicit default
        // falsely enters as an inactive-to-active transition on the very first native frame.
        let current = model.state()?.value.get_ref().clone();
        let selected = current.as_ref() == Some(&value);
        let node = Self(Rc::new(Inner {
            alive: Cell::new(true),
            model: model.context(),
            id: root.id(),
            kind,
            list,
            value: RefCell::new(Some(value)),
            disabled,
            selected: StateCell::new(selected),
            handle: root.interaction_handle(),
            semantics: root.semantics_handle(),
            position: Cell::new(None),
            bindings: Bindings::default(),
        }));
        let lease = Lease(Rc::downgrade(&node.0));
        ctx.on_unmount(root.id(), move |_| {
            drop(lease);
            Ok(())
        })?;
        model
            .0
            .nodes
            .borrow_mut()
            .insert(node.id(), Rc::downgrade(&node.0));
        model
            .0
            .membership
            .set(model.0.membership.get().wrapping_add(1));
        model.invalidate();
        let weak = Rc::downgrade(&node.0);
        node.0.bindings.watch(&node.0.disabled, move |_| {
            if let Some(node) = weak.upgrade()
                && let Ok(model) = node.model.model()
            {
                model.invalidate();
            }
        });
        Ok(node)
    }
    pub fn on_retire(&self, callback: impl FnOnce() + 'static) {
        if self.alive() {
            self.0.bindings.on_retire(callback);
        } else {
            callback();
        }
    }
    pub fn id(&self) -> ElementId {
        self.0.id
    }
    pub fn kind(&self) -> Kind {
        self.0.kind
    }
    pub fn list(&self) -> Option<ElementId> {
        self.0.list
    }
    pub fn alive(&self) -> bool {
        self.0.alive.get()
    }
    pub fn disabled(&self) -> bool {
        self.0.disabled.get_val()
    }
    pub fn value(&self) -> Option<T> {
        self.0.value.borrow().clone()
    }
    pub fn matches(&self, value: Option<&T>) -> bool {
        self.0
            .value
            .borrow()
            .as_ref()
            .is_some_and(|v| Some(v) == value)
    }
    pub fn selected(&self) -> StateCell<bool> {
        self.0.selected.clone()
    }
    pub fn position(&self) -> Option<(f32, f32)> {
        self.0.position.get()
    }
    pub fn set_position(&self, p: (f32, f32)) {
        self.0.position.set(Some(p));
    }
    pub fn model(&self) -> anyhow::Result<Model<T>> {
        self.0.model.model()
    }
    pub fn publish(&self, selected: bool, tab_stop: bool, other: Option<ElementId>) {
        if !self.alive() {
            return;
        }
        self.0.selected.set_if_changed(selected);
        if !self.alive() {
            return;
        }
        self.0.handle.set_tab_stop(if self.kind() == Kind::Tab {
            tab_stop
        } else {
            selected
        });
        if self.kind() == Kind::Panel {
            self.0.handle.set_focus_target(selected);
            self.0
                .semantics
                .set_labelled_by(other.into_iter().collect::<Vec<_>>());
        } else {
            self.0
                .semantics
                .set_controls(other.into_iter().collect::<Vec<_>>());
        }
    }
    pub fn retire(&self) {
        if !self.0.alive.replace(false) {
            return;
        }
        self.0.bindings.clear();
        self.0.handle.set_tab_stop(false);
        self.0.selected.set(false);
        let value = self.0.value.take();
        drop(value);
        if let Ok(model) = self.model() {
            if model.0.focused.get() == Some(self.id()) {
                model.0.focused.set(None);
            }
            let mut nodes = model.0.nodes.borrow_mut();
            if nodes
                .get(&self.id())
                .is_some_and(|n| n.ptr_eq(&Rc::downgrade(&self.0)))
            {
                nodes.remove(&self.id());
                model
                    .0
                    .membership
                    .set(model.0.membership.get().wrapping_add(1));
                drop(nodes);
                model.invalidate();
            }
        }
    }
}
