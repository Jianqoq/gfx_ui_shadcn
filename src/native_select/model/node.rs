//! Weak part leases cover Rust drop, native removal, reconfiguration and whole-window teardown.
use super::super::{
    NativeSelectOptionProps,
    selection::{OptionData, normalize},
};
use super::*;
pub(super) struct Entry {
    pub alive: Cell<bool>,
    pub semantic: gfx_ui::semantics::SemanticNodeRef,
    version: Cell<u64>,
    pub data: RefCell<OptionData<ElementId>>,
    pub disabled: StateCell<bool>,
    pub hidden: StateCell<bool>,
    pub group_id: StateCell<Option<ElementId>>,
    pub selected: StateCell<bool>,
    pub highlighted: StateCell<bool>,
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
        root: &mut impl Widget,
        model: &Model,
        props: NativeSelectOptionProps<'_>,
    ) -> anyhow::Result<Self> {
        model.validate(ctx)?;
        let text = normalize(props.text);
        let value = props.value.unwrap_or(&text).to_owned();
        let disabled = StateCell::new(props.disabled.is_some_and(StateCell::get_val));
        let hidden = StateCell::new(props.hidden.is_some_and(StateCell::get_val));
        let node = Self(Rc::new(Entry {
            alive: Cell::new(true),
            semantic: root.semantic_node_ref(),
            version: Cell::new(0),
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
                // Initial properties apply before native option construction connects. Unlike
                // an owned option's equal setter, this explicitly dirties even an equal value.
                dirty: props.selected.is_some(),
            }),
            disabled,
            hidden,
            group_id: StateCell::new(None),
            selected: StateCell::new(false),
            highlighted: StateCell::new(false),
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
        model.clear_notification_selection();
        node.bind_sources(props);
        model.availability_changed();
        Ok(node)
    }
    pub fn reconfigure(
        &self,
        model: &Model,
        props: NativeSelectOptionProps<'_>,
    ) -> anyhow::Result<bool> {
        if !self.0.alive.get() || !self.0.context.0.ptr_eq(&model.context().0) {
            return Ok(false);
        }
        self.0.version.set(self.0.version.get().wrapping_add(1));
        self.0.bindings.clear();
        {
            let mut data = self.0.data.borrow_mut();
            data.text = normalize(props.text);
            data.value = props.value.unwrap_or(&data.text).to_owned();
            data.label = props.label.map(str::to_owned);
            data.disabled = props.disabled.is_some_and(StateCell::get_val);
            data.hidden = props.hidden.is_some_and(StateCell::get_val);
        }
        self.bind_sources(props);
        let index = model
            .0
            .selection
            .borrow()
            .options
            .iter()
            .position(|o| o.key == self.id());
        if let Some(index) = index {
            {
                let mut selection = model.0.selection.borrow_mut();
                selection.options[index] = self.0.data.borrow().clone();
                selection.set_default(index, props.default_selected.unwrap_or(false));
                if let Some(selected) = props.selected {
                    selection.set_selected(index, selected);
                }
            }
            // Reuse live option identity; retiring/re-registering it let collection reconciliation
            // overwrite new properties with its cached selected/default flags.
            model.publish(model.0.initialized.get());
        } else {
            self.set_default(props.default_selected.unwrap_or(false))?;
            if let Some(selected) = props.selected {
                self.set_selected(selected)?;
            }
        }
        model.availability_changed();
        Ok(true)
    }
    fn bind_sources(&self, props: NativeSelectOptionProps<'_>) {
        for (source, target) in [
            (props.disabled, &self.0.disabled),
            (props.hidden, &self.0.hidden),
        ] {
            target.set_if_changed(source.is_some_and(StateCell::get_val));
            if let Some(source) = source {
                let weak = Rc::downgrade(&self.0);
                let target = target.clone();
                self.0.bindings.watch(source, move |value| {
                    if let Some(entry) = weak.upgrade().filter(|e| e.alive.get()) {
                        target.set_if_changed(value);
                        if let Ok(model) = entry.context.model() {
                            model.availability_changed();
                        }
                    }
                });
            }
        }
    }
    pub fn version(&self) -> u64 {
        self.0.version.get()
    }
    pub fn activation_model(&self, version: u64) -> Option<Model> {
        (version == self.0.version.get())
            .then(|| self.model().ok())
            .flatten()
    }
    pub fn id(&self) -> ElementId {
        self.0.data.borrow().key
    }
    pub fn highlighted(&self) -> StateCell<bool> {
        self.0.highlighted.clone()
    }
    pub fn selected(&self) -> StateCell<bool> {
        self.0.selected.clone()
    }
    pub fn group_id(&self) -> StateCell<Option<ElementId>> {
        self.0.group_id.clone()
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
            // Context-bound option setters are already owned, even before its first layout
            // collection pass. Cache absence must not turn an equal write into a dirty one.
            if d.selected != value {
                d.selected = value;
                d.dirty = true;
                model.invalidate();
            }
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
            if d.default_selected == value {
                return Ok(());
            }
            d.default_selected = value;
            if !d.dirty {
                d.selected = value;
            }
            model.invalidate();
        }
        Ok(())
    }
    pub fn retire(&self) {
        if self.0.alive.replace(false) {
            self.0.highlighted.set_if_changed(false);
            self.0.bindings.clear();
            if let Ok(m) = self.0.context.model() {
                let id = self.id();
                if m.0
                    .nodes
                    .borrow()
                    .get(&id)
                    .is_some_and(|w| w.ptr_eq(&Rc::downgrade(&self.0)))
                {
                    // Withdraw actual identity immediately; the popup's separately serialized
                    // list index may now resolve to the following live option.
                    m.withdraw_option(id);
                }
            }
        }
    }
}
