//! Window-local group names follow the nearest logical Combobox Group.
use crate::owner::on_native_retire;
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    semantics::SemanticsHandle,
};
use std::{
    cell::RefCell,
    collections::HashMap,
    rc::{Rc, Weak},
};

#[derive(Default)]
struct Groups(RefCell<HashMap<ElementId, Weak<SemanticsHandle>>>);

pub(super) fn register(
    ctx: &mut BuildContext,
    owner: &mut impl Widget,
) -> gfx_ui::errors::Result<()> {
    ctx.validate_widget_owner(owner)?;
    let registry = ctx.window_shared(Groups::default);
    let id = owner.id();
    let target = Rc::new(owner.get_base_mut().semantics_handle());
    let group = Rc::downgrade(&target);
    let cleanup = registry.clone();
    on_native_retire(ctx, owner, move || {
        if let Some(index) = cleanup.upgrade() {
            index.0.borrow_mut().remove(&id);
        }
        drop(target);
    })?;
    registry.upgrade().unwrap().0.borrow_mut().insert(id, group);
    Ok(())
}

pub(super) struct LabelGroup {
    registry: Weak<Groups>,
    bound: Rc<RefCell<Weak<SemanticsHandle>>>,
    topology: Option<u64>,
}

impl LabelGroup {
    pub fn new(ctx: &mut BuildContext, owner: &impl Widget) -> gfx_ui::errors::Result<Self> {
        let registry = ctx.window_shared(Groups::default);
        let bound = Rc::new(RefCell::new(Weak::<SemanticsHandle>::new()));
        let cleanup = bound.clone();
        on_native_retire(ctx, owner, move || {
            if let Some(group) = cleanup.take().upgrade() {
                group.set_labelled_by([]);
            }
        })?;
        Ok(Self {
            registry,
            bound,
            topology: None,
        })
    }

    pub fn prepare(&mut self, ctx: &BuildContext, label: ElementId) -> gfx_ui::errors::Result<()> {
        let topology = ctx.tree.structure_generation();
        if self.topology == Some(topology) {
            return Ok(());
        }
        let Some(registry) = self.registry.upgrade() else {
            return Ok(());
        };
        let nearest = {
            let groups = registry.0.borrow();
            ctx.tree
                .node(label)?
                .ancestors()
                .skip(1)
                .find_map(|node| groups.get(&node.id()).cloned())
                .unwrap_or_default()
        };
        self.topology = Some(topology);
        if self.bound.borrow().ptr_eq(&nearest) {
            return Ok(());
        }
        // Release the old scope before publishing to the new one, matching Base UI's
        // effect cleanup when a label leaves its group.
        let previous = self.bound.replace(nearest.clone());
        if let Some(group) = previous.upgrade() {
            group.set_labelled_by([]);
        }
        if let Some(group) = nearest.upgrade() {
            group.set_labelled_by([label]);
        }
        Ok(())
    }
}
