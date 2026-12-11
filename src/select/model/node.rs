//! Window/reconfiguration leases prevent old members from erasing replacement registrations.
use super::*;
use gfx_ui::{build::InteractionHandle, layout::LayoutTree, semantics::SemanticsHandle};
pub(super) struct Entry<T: Clone + PartialEq + 'static> {
    pub alive: Cell<bool>,
    visible: Cell<bool>,
    text: Cell<Option<(ElementId, crate::anchored::AnchorRect)>>,
    context: SelectContext<T>,
    id: ElementId,
    value: RefCell<Option<T>>,
    label: RefCell<String>,
    disabled: StateCell<bool>,
    pub selected: StateCell<bool>,
    pub focused: StateCell<bool>,
    highlighted: StateCell<bool>,
    handle: InteractionHandle,
    semantics: SemanticsHandle,
    bindings: Bindings,
}
pub(in crate::select) struct Node<T: Clone + PartialEq + 'static>(pub(super) Rc<Entry<T>>);
impl<T: Clone + PartialEq + 'static> Clone for Node<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
struct Lease<T: Clone + PartialEq + 'static>(Weak<Entry<T>>);
impl<T: Clone + PartialEq + 'static> Drop for Lease<T> {
    fn drop(&mut self) {
        if let Some(entry) = self.0.upgrade() {
            Node(entry).retire()
        }
    }
}
impl<T: Clone + PartialEq + 'static> Node<T> {
    pub fn new(
        ctx: &mut BuildContext,
        root: &mut impl Widget,
        model: &Model<T>,
        value: T,
        label: String,
        disabled: StateCell<bool>,
    ) -> anyhow::Result<Self> {
        model.validate(ctx)?;
        let node = Self(Rc::new(Entry {
            alive: Cell::new(true),
            visible: Cell::new(true),
            text: Cell::new(None),
            context: model.context(),
            id: root.id(),
            value: RefCell::new(Some(value)),
            label: RefCell::new(label),
            disabled,
            selected: StateCell::new(false),
            focused: StateCell::new(ctx.scene.is_focused(root.id())),
            highlighted: StateCell::new(false),
            handle: root.interaction_handle(),
            semantics: root.semantics_handle(),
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
        let weak = Rc::downgrade(&node.0);
        node.0.bindings.watch(&node.0.disabled, move |_| {
            if let Some(n) = weak.upgrade()
                && let Ok(m) = n.context.model()
            {
                m.invalidate()
            }
        });
        node.0.semantics.set_selected(&node.0.selected);
        node.0.semantics.set_disabled(&node.0.disabled);
        model.invalidate();
        Ok(node)
    }
    pub fn id(&self) -> ElementId {
        self.0.id
    }
    pub fn set_visibility(&self, visible: bool) {
        self.0.visible.set(visible);
    }
    pub fn visible(&self, tree: &LayoutTree) -> bool {
        self.0.visible.get() && has_layout(tree, self.id())
    }
    pub fn set_tab_stop(&self, visible: bool) {
        self.0.handle.set_tab_stop(visible);
    }
    pub fn text_measured(&self, label: ElementId, painted_bounds: crate::anchored::AnchorRect) {
        self.0.text.set(Some((label, painted_bounds)));
    }
    pub fn text(&self) -> Option<(ElementId, crate::anchored::AnchorRect)> {
        self.0.text.get()
    }
    pub fn alive(&self) -> bool {
        self.0.alive.get()
    }
    pub fn disabled(&self) -> bool {
        self.0.disabled.get_val()
    }
    pub fn disabled_state(&self) -> StateCell<bool> {
        self.0.disabled.clone()
    }
    pub fn value(&self) -> Option<T> {
        self.0.value.borrow().clone()
    }
    pub fn label(&self) -> String {
        self.0.label.borrow().clone()
    }
    pub fn matches(&self, value: &T, state: &SelectState<T>) -> bool {
        self.0
            .value
            .borrow()
            .as_ref()
            .is_some_and(|item| state.matches_value(item, value))
    }
    pub fn model(&self) -> anyhow::Result<Model<T>> {
        self.0.context.model()
    }
    pub fn selected(&self) -> StateCell<bool> {
        self.0.selected.clone()
    }
    pub fn focused(&self) -> StateCell<bool> {
        self.0.focused.clone()
    }
    pub fn highlighted(&self) -> StateCell<bool> {
        self.0.highlighted.clone()
    }
    pub fn publish(&self, state: &SelectState<T>, active: Option<ElementId>, retained: bool) {
        if !self.alive() {
            return;
        }
        let selected = self.value().is_some_and(|v| state.selected(&v));
        self.0.selected.set_if_changed(selected);
        let open = state.open.get_val();
        let highlighted = (open || retained) && active == Some(self.id());
        self.0.highlighted.set_if_changed(highlighted);
        self.0.handle.set_tab_stop(open && highlighted);
    }
    pub fn retire(&self) {
        if !self.0.alive.replace(false) {
            return;
        }
        self.0.bindings.clear();
        self.0.value.take();
        self.0.label.borrow_mut().clear();
        self.0.handle.set_tab_stop(false);
        self.0.selected.set(false);
        self.0.focused.set(false);
        self.0.highlighted.set(false);
        if let Ok(model) = self.model() {
            let key = Rc::downgrade(&self.0);
            let current = model
                .0
                .nodes
                .borrow()
                .get(&self.id())
                .is_some_and(|n| n.ptr_eq(&key));
            if current {
                model.cancel_item_pointer(self);
                model.0.nodes.borrow_mut().remove(&self.id());
                model
                    .0
                    .membership
                    .set(model.0.membership.get().wrapping_add(1));
                model.invalidate();
            }
        }
    }
}
