//! Part registrations are weak and cannot erase a newer registration for the same native ID.
use super::*;
use crate::combobox::row::RowOwner;
pub(super) struct Entry<T: Clone + PartialEq + 'static> {
    pub alive: Cell<bool>,
    id: ElementId,
    value: RefCell<Option<T>>,
    text: RefCell<State<String>>,
    disabled: StateCell<bool>,
    row: StateCell<Option<RowOwner>>,
    pub visible: StateCell<bool>,
    pub selected: StateCell<bool>,
    pub highlighted: StateCell<bool>,
    context: ComboboxContext<T>,
    bindings: Bindings,
}
pub(in crate::combobox) struct Node<T: Clone + PartialEq + 'static>(pub(super) Rc<Entry<T>>);
impl<T: Clone + PartialEq + 'static> Clone for Node<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
struct Lease<T: Clone + PartialEq + 'static>(Weak<Entry<T>>);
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
        root: &impl Widget,
        model: &Model<T>,
        value: T,
        label: &str,
        disabled: StateCell<bool>,
    ) -> anyhow::Result<Self> {
        model.validate(ctx)?;
        let node = Self(Rc::new(Entry {
            alive: Cell::new(true),
            id: root.id(),
            value: RefCell::new(Some(value)),
            text: RefCell::new(State::new(label.to_owned())),
            disabled,
            row: StateCell::default(),
            visible: StateCell::new(true),
            selected: StateCell::new(false),
            highlighted: StateCell::new(false),
            context: model.context(),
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
            .insert(root.id(), Rc::downgrade(&node.0));
        model
            .0
            .membership
            .set(model.0.membership.get().wrapping_add(1));
        let c = model.context();
        node.0.bindings.watch(&node.0.disabled, move |_| {
            if let Ok(m) = c.model() {
                m.invalidate();
            }
        });
        model.invalidate();
        Ok(node)
    }
    pub fn bind_value(&self, source: &State<T>) {
        let weak = Rc::downgrade(&self.0);
        let value = source.clone();
        let watch = source.watch(move || {
            if let Some(node) = weak.upgrade().filter(|n| n.alive.get()) {
                node.value.replace(Some(value.get_ref().clone()));
                if let Ok(model) = node.context.model() {
                    model.invalidate();
                }
            }
        });
        self.0.bindings.on_retire(move || drop(watch));
    }
    pub fn bind_row(&self, source: &StateCell<Option<RowOwner>>) {
        let row = self.0.row.clone();
        self.0
            .bindings
            .watch(source, move |owner| row.set_if_changed(owner));
    }

    pub(super) fn row(&self) -> Option<ElementId> {
        self.0.row.get_val().map(|owner| owner.0)
    }

    pub fn bind_text(&self, label: &State<String>) {
        self.0.text.replace(label.clone());
    }
    pub(super) fn matches_text(&self, needle: &str) -> bool {
        let source = self.0.text.borrow().clone();
        source.get_ref().to_lowercase() == needle
    }
    pub fn id(&self) -> ElementId {
        self.0.id
    }
    pub fn value(&self) -> Option<T> {
        self.0.value.borrow().clone()
    }
    pub(super) fn matches_value(&self, value: &Option<T>) -> bool {
        *self.0.value.borrow() == *value
    }
    pub fn disabled(&self) -> bool {
        self.0.disabled.get_val()
    }
    pub fn disabled_state(&self) -> StateCell<bool> {
        self.0.disabled.clone()
    }
    pub fn visible(&self) -> StateCell<bool> {
        self.0.visible.clone()
    }
    pub fn selected(&self) -> StateCell<bool> {
        self.0.selected.clone()
    }
    pub fn highlighted(&self) -> StateCell<bool> {
        self.0.highlighted.clone()
    }
    pub fn choose(
        &self,
        ctx: &BuildContext,
        source: Option<gfx_ui::interaction::component_event::ActivationSource>,
    ) -> anyhow::Result<bool> {
        if !self.0.alive.get() || self.disabled() {
            return Ok(false);
        }
        let Some(value) = self.value() else {
            return Ok(false);
        };
        let Ok(model) = self.0.context.model() else {
            return Ok(false);
        };
        model.choose(ctx, value, source)
    }
    pub fn accessibility_focus(&self) -> anyhow::Result<Option<ElementId>> {
        if !self.0.alive.get() || self.disabled() || !self.0.visible.get_val() {
            return Ok(None);
        }
        let Ok(model) = self.0.context.model() else {
            return Ok(None);
        };
        if !model.config()?.state.available() || !model.0.view.open.get_val() {
            return Ok(None);
        }
        model.set_active(
            Some(self.id()),
            ComboboxChangeReason::None,
            Some(gfx_ui::interaction::component_event::ActivationSource::Accessibility),
        )?;
        Ok(model.0.input.get())
    }
    pub fn hover(&self, hovered: bool) -> anyhow::Result<()> {
        let Ok(m) = self.0.context.model() else {
            return Ok(());
        };
        let state = m.config()?.state;
        if !m.0.view.open.get_val()
            || self.disabled()
            || !state.available()
            || !state.highlight_item_on_hover.get_val()
        {
            return Ok(());
        }
        if hovered {
            m.set_active(Some(self.id()), ComboboxChangeReason::Pointer, None)?;
        } else if !state.keep_highlight.get_val() && m.0.active.get_val() == Some(self.id()) {
            m.set_active(None, ComboboxChangeReason::Pointer, None)?;
        }
        Ok(())
    }
    pub fn publish(&self, state: &ComboboxState<T>, active: Option<ElementId>) {
        if !self.0.alive.get() {
            return;
        }
        let value = self.value();
        self.0
            .selected
            .set_if_changed(value.as_ref().is_some_and(|v| state.selected(v)));
        self.0.highlighted.set_if_changed(active == Some(self.id()));
    }
    pub fn retire(&self) {
        if !self.0.alive.replace(false) {
            return;
        }
        self.0.bindings.clear();
        self.0.value.take();
        if let Ok(m) = self.0.context.model() {
            let current =
                m.0.nodes
                    .borrow()
                    .get(&self.id())
                    .is_some_and(|n| n.ptr_eq(&Rc::downgrade(&self.0)));
            if current {
                m.0.nodes.borrow_mut().remove(&self.id());
                m.0.membership.set(m.0.membership.get().wrapping_add(1));
                m.invalidate();
            }
        }
    }
}
