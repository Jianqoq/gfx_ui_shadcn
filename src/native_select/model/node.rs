//! Weak part leases cover Rust drop, native removal, reconfiguration and whole-window teardown.
use super::super::{
    NativeSelectOptGroupProps, NativeSelectOptionProps,
    selection::{OptionData, normalize},
};
use super::*;
pub(super) struct Entry {
    pub alive: Cell<bool>,
    pub data: RefCell<OptionData<ElementId>>,
    pub disabled: StateCell<bool>,
    pub hidden: StateCell<bool>,
    pub selected: StateCell<bool>,
    pub effective_disabled: StateCell<bool>,
    context: NativeSelectContext,
    bindings: Bindings,
}
#[derive(Clone)]
pub(in crate::native_select) struct Node(Rc<Entry>);
struct OptionLease(Weak<Entry>);
impl Drop for OptionLease {
    fn drop(&mut self) {
        if let Some(e) = self.0.upgrade() {
            Node(e).retire();
        }
    }
}
impl Node {
    pub fn new(
        ctx: &mut BuildContext,
        root: &impl Widget,
        model: &Model,
        props: NativeSelectOptionProps<'_>,
    ) -> anyhow::Result<Self> {
        model.validate(ctx)?;
        let text = normalize(props.text);
        let value = props.value.unwrap_or(&text).to_owned();
        let disabled = props.disabled.cloned().unwrap_or_default();
        let hidden = props.hidden.cloned().unwrap_or_default();
        let node = Self(Rc::new(Entry {
            alive: Cell::new(true),
            data: RefCell::new(OptionData {
                key: root.id(),
                value,
                text,
                label: props.label.map(str::to_owned),
                grouped: false,
                group_disabled: false,
                disabled: disabled.get_val(),
                hidden: hidden.get_val(),
                selected: props
                    .selected
                    .unwrap_or(props.default_selected.unwrap_or(false)),
                default_selected: props.default_selected.unwrap_or(false),
                // An equal selected-property assignment is a native no-op. Marking it dirty
                // here incorrectly blocked later defaultSelected attribute synchronization.
                dirty: props
                    .selected
                    .is_some_and(|selected| selected != props.default_selected.unwrap_or(false)),
            }),
            disabled,
            hidden,
            selected: StateCell::new(false),
            effective_disabled: StateCell::new(false),
            context: model.context(),
            bindings: Bindings::default(),
        }));
        let lease = OptionLease(Rc::downgrade(&node.0));
        ctx.on_unmount(root.id(), move |_| {
            drop(lease);
            Ok(())
        })?;
        model
            .0
            .nodes
            .borrow_mut()
            .insert(root.id(), Rc::downgrade(&node.0));
        for source in [&node.0.disabled, &node.0.hidden] {
            let weak = Rc::downgrade(&node.0);
            node.0.bindings.watch(source, move |_| {
                if let Some(e) = weak.upgrade()
                    && let Ok(m) = e.context.model()
                {
                    m.invalidate();
                }
            });
        }
        model.invalidate();
        Ok(node)
    }
    pub fn id(&self) -> ElementId {
        self.0.data.borrow().key
    }
    pub fn selected(&self) -> StateCell<bool> {
        self.0.selected.clone()
    }
    pub fn disabled(&self) -> StateCell<bool> {
        self.0.effective_disabled.clone()
    }
    pub fn hidden(&self) -> StateCell<bool> {
        self.0.hidden.clone()
    }
    pub fn model(&self) -> anyhow::Result<Model> {
        anyhow::ensure!(self.0.alive.get(), "Native option has retired");
        self.0.context.model()
    }
    pub fn set_selected(&self, value: bool) -> anyhow::Result<()> {
        anyhow::ensure!(self.0.alive.get(), "Native option has retired");
        let model = self.model()?;
        let index = model
            .0
            .selection
            .borrow()
            .options
            .iter()
            .position(|o| o.key == self.id());
        if let Some(index) = index {
            model.edit(|s| s.set_selected(index, value));
        } else {
            let mut d = self.0.data.borrow_mut();
            d.selected = value;
            d.dirty = true;
        }
        Ok(())
    }
    pub fn set_default(&self, value: bool) -> anyhow::Result<()> {
        anyhow::ensure!(self.0.alive.get(), "Native option has retired");
        let model = self.model()?;
        let index = model
            .0
            .selection
            .borrow()
            .options
            .iter()
            .position(|o| o.key == self.id());
        if let Some(index) = index {
            model.edit(|s| s.set_default(index, value));
        } else {
            let mut d = self.0.data.borrow_mut();
            d.default_selected = value;
            if !d.dirty {
                d.selected = value;
            }
        }
        Ok(())
    }
    pub fn retire(&self) {
        if self.0.alive.replace(false) {
            self.0.bindings.clear();
            if let Ok(m) = self.0.context.model() {
                let id = self.id();
                if m.0
                    .nodes
                    .borrow()
                    .get(&id)
                    .is_some_and(|w| w.ptr_eq(&Rc::downgrade(&self.0)))
                {
                    m.0.nodes.borrow_mut().remove(&id);
                    m.invalidate();
                }
            }
        }
    }
}
pub(super) struct GroupEntry {
    pub alive: Cell<bool>,
    pub label: RefCell<String>,
    pub disabled: StateCell<bool>,
    context: NativeSelectContext,
    id: ElementId,
    bindings: Bindings,
}
pub(in crate::native_select) struct Group(Rc<GroupEntry>);
struct GroupLease(Weak<GroupEntry>);
impl Drop for GroupLease {
    fn drop(&mut self) {
        if let Some(e) = self.0.upgrade() {
            Group(e).retire();
        }
    }
}
impl Group {
    pub fn new(
        ctx: &mut BuildContext,
        root: &impl Widget,
        model: &Model,
        props: NativeSelectOptGroupProps<'_>,
    ) -> anyhow::Result<Self> {
        model.validate(ctx)?;
        let g = Self(Rc::new(GroupEntry {
            alive: Cell::new(true),
            label: RefCell::new(props.label.to_owned()),
            disabled: props.disabled.cloned().unwrap_or_default(),
            context: model.context(),
            id: root.id(),
            bindings: Bindings::default(),
        }));
        let lease = GroupLease(Rc::downgrade(&g.0));
        ctx.on_unmount(root.id(), move |_| {
            drop(lease);
            Ok(())
        })?;
        model
            .0
            .groups
            .borrow_mut()
            .insert(root.id(), Rc::downgrade(&g.0));
        let weak = Rc::downgrade(&g.0);
        g.0.bindings.watch(&g.0.disabled, move |_| {
            if let Some(g) = weak.upgrade()
                && let Ok(m) = g.context.model()
            {
                m.invalidate();
            }
        });
        model.invalidate();
        Ok(g)
    }
    pub fn disabled(&self) -> StateCell<bool> {
        self.0.disabled.clone()
    }
    pub fn retire(&self) {
        if self.0.alive.replace(false) {
            self.0.bindings.clear();
            if let Ok(m) = self.0.context.model() {
                let current =
                    m.0.groups
                        .borrow()
                        .get(&self.0.id)
                        .is_some_and(|w| w.ptr_eq(&Rc::downgrade(&self.0)));
                if current {
                    m.0.groups.borrow_mut().remove(&self.0.id);
                    m.invalidate();
                }
            }
        }
    }
}
