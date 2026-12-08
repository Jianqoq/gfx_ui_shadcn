//! Automatic MenuGroupLabel ownership follows the nearest committed group.
use crate::owner::on_native_retire;
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    semantics::SemanticTargets,
    var::StateCell,
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
};

#[derive(Default)]
struct Names(RefCell<HashMap<ElementId, StateCell<Option<ElementId>>>>);

impl Names {
    fn target(&self, group: ElementId) -> Option<StateCell<Option<ElementId>>> {
        self.0.borrow().get(&group).cloned()
    }

    fn clear(&self, group: Option<ElementId>, label: ElementId) {
        if let Some(target) = group.and_then(|id| self.target(id))
            && target.get_val() == Some(label)
        {
            target.set_if_changed(None);
        }
    }
}

pub(super) fn bind_group(
    ctx: &mut BuildContext,
    group: &mut impl Widget,
) -> gfx_ui::errors::Result<()> {
    let names = ctx.window_shared(Names::default);
    let id = group.id();
    let lifetime = names.clone();
    on_native_retire(ctx, group, move || {
        if let Some(names) = lifetime.upgrade() {
            names.0.borrow_mut().remove(&id);
        }
    })?;
    let target = StateCell::new(None);
    names
        .upgrade()
        .ok_or_else(|| anyhow::anyhow!("Menu label window has retired"))?
        .0
        .borrow_mut()
        .insert(id, target.clone());
    group.semantic_labelled_by(SemanticTargets::computed(move || {
        target.get_val().into_iter().collect()
    }));
    Ok(())
}

pub(super) struct LabelAssociation {
    id: ElementId,
    group: Rc<Cell<Option<ElementId>>>,
    names: Weak<Names>,
    topology: Option<u64>,
}

impl LabelAssociation {
    pub(super) fn new(ctx: &mut BuildContext, label: &impl Widget) -> gfx_ui::errors::Result<Self> {
        let id = label.id();
        let group = Rc::new(Cell::new(None));
        let names = ctx.window_shared(Names::default);
        let previous = group.clone();
        let lifetime = names.clone();
        on_native_retire(ctx, label, move || {
            if let Some(names) = lifetime.upgrade() {
                names.clear(previous.take(), id);
            }
        })?;
        Ok(Self {
            id,
            group,
            names,
            topology: None,
        })
    }

    pub(super) fn prepare(&mut self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        let topology = ctx.tree.structure_generation();
        if self.topology == Some(topology) {
            return Ok(());
        }
        if let Some(names) = self.names.upgrade() {
            let next = {
                let groups = names.0.borrow();
                ctx.tree
                    .node(self.id)?
                    .ancestors()
                    .map(|node| node.id())
                    .find(|id| groups.contains_key(id))
            };
            let previous = self.group.replace(next);
            if previous != next {
                names.clear(previous, self.id);
                if let Some(target) = next.and_then(|id| names.target(id)) {
                    target.set_if_changed(Some(self.id));
                }
            }
        }
        self.topology = Some(topology);
        Ok(())
    }
}
