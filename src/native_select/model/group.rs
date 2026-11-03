//! Optgroup membership and inherited disabled state have an independent weak lease.
use super::*;
use crate::native_select::NativeSelectOptGroupProps;
pub(super) struct Entry {
    pub alive: Cell<bool>,
    pub semantic: gfx_ui::semantics::SemanticNodeRef,
    pub label: RefCell<String>,
    pub disabled: StateCell<bool>,
    context: NativeSelectContext,
    pub id: ElementId,
    bindings: Bindings,
}
pub(in crate::native_select) struct Group(Rc<Entry>);
struct GroupLease(Weak<Entry>);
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
        root: &mut impl Widget,
        model: &Model,
        props: NativeSelectOptGroupProps<'_>,
    ) -> anyhow::Result<Self> {
        model.validate(ctx)?;
        let g = Self(Rc::new(Entry {
            alive: Cell::new(true),
            semantic: root.semantic_node_ref(),
            label: RefCell::new(crate::native_select::selection::normalize(props.label)),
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
                m.availability_changed();
            }
        });
        model.clear_notification_selection();
        model.availability_changed();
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
                    m.clear_notification_selection();
                    m.availability_changed();
                }
            }
        }
    }
}
