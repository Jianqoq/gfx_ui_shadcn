//! Project native form disability into authored Field groups for source styling.
use super::{Index, Reading, source::NamedGroup};
use crate::bindings::Bindings;
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    var::StateCell,
};
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    rc::{Rc, Weak},
};

type Revision = (u64, u64, u64);

#[derive(Default)]
pub(super) struct DisabledFields {
    active: RefCell<HashMap<ElementId, usize>>,
    fields: RefCell<HashSet<ElementId>>,
    revision: Cell<u64>,
    prepared: Cell<Option<Revision>>,
}
impl DisabledFields {
    pub fn invalidate(&self) {
        self.revision.set(self.revision.get().wrapping_add(1));
    }

    fn revision(&self, ctx: &BuildContext, index: &Index) -> Revision {
        (
            ctx.tree.structure_generation(),
            index.presence_revision.get(),
            self.revision.get(),
        )
    }

    fn publish(&self, index: &Index, owner: ElementId, disabled: bool) {
        let mut active = self.active.borrow_mut();
        let changed = if disabled {
            let count = active.entry(owner).or_default();
            *count += 1;
            *count == 1
        } else {
            let count = active
                .get_mut(&owner)
                .expect("retiring a disabled contribution");
            *count -= 1;
            *count == 0
        };
        if changed {
            if !disabled {
                active.remove(&owner);
            }
            self.invalidate();
            if let Some(redraw) = index.redraw.upgrade() {
                redraw.set(true);
            }
        }
    }

    fn refresh(
        &self,
        ctx: &BuildContext,
        data: &Reading,
        index: &Index,
        revision: Revision,
    ) -> gfx_ui::errors::Result<()> {
        if self.prepared.get() == Some(revision) {
            return Ok(());
        }
        let mut groups = self.fields.borrow_mut();
        groups.clear();
        for &owner in self.active.borrow().keys() {
            if !index.mounted(ctx, owner) {
                continue;
            }
            for ancestor in data.source_ancestors(ctx, owner)?.skip(1) {
                if data.has_named_group(ctx, ancestor, NamedGroup::Field) {
                    groups.insert(ancestor);
                }
            }
        }
        self.prepared.set(Some(revision));
        Ok(())
    }
}

/// A native input/button's availability declaration. An owner may have both an authored
/// control and a virtual form input, so each binding contributes independently.
pub(crate) struct NativeDisabledControl {
    data: Reading,
    owner: ElementId,
}
impl NativeDisabledControl {
    pub fn new(ctx: &mut BuildContext, owner: &impl Widget) -> Self {
        Self {
            data: Reading::new(ctx, Rc::downgrade(&owner.get_base().get_redraw_signal())),
            owner: owner.id(),
        }
    }

    pub fn bind(&self, bindings: &Bindings, source: &StateCell<bool>) {
        let member = Rc::new(Contribution {
            index: self.data.0.clone(),
            owner: self.owner,
            disabled: Cell::new(false),
        });
        let retired = member.clone();
        bindings.on_retire(move || retired.update(false));
        bindings.watch(source, move |disabled| member.update(disabled));
    }
}

struct Contribution {
    index: Weak<Index>,
    owner: ElementId,
    disabled: Cell<bool>,
}
impl Contribution {
    fn update(&self, disabled: bool) {
        if self.disabled.replace(disabled) != disabled
            && let Some(index) = self.index.upgrade()
        {
            index.disabled_fields.publish(&index, self.owner, disabled);
        }
    }
}

/// Consumer for the pinned group-has-disabled/field rule. The source set is
/// rebuilt at most once per structural or effective disability change.
pub(crate) struct FieldOpacity {
    data: Reading,
    owner: ElementId,
    prepared: Cell<Option<Revision>>,
    opacity: StateCell<f32>,
}
impl FieldOpacity {
    pub fn new(ctx: &mut BuildContext, owner: &impl Widget) -> Self {
        Self {
            data: Reading::new(ctx, Rc::downgrade(&owner.get_base().get_redraw_signal())),
            owner: owner.id(),
            prepared: Cell::new(None),
            opacity: StateCell::new(1.0),
        }
    }

    pub fn opacity(&self) -> &StateCell<f32> {
        &self.opacity
    }

    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        let Some(index) = self.data.0.upgrade() else {
            return Ok(());
        };
        let revision = index.disabled_fields.revision(ctx, &index);
        if self.prepared.get() == Some(revision) {
            return Ok(());
        }
        index
            .disabled_fields
            .refresh(ctx, &self.data, &index, revision)?;
        let disabled = index.mounted(ctx, self.owner) && {
            let groups = index.disabled_fields.fields.borrow();
            !groups.is_empty()
                && self
                    .data
                    .source_ancestors(ctx, self.owner)?
                    .skip(1)
                    .any(|ancestor| groups.contains(&ancestor))
        };
        self.prepared.set(Some(revision));
        self.opacity
            .set_if_changed(if disabled { 0.5 } else { 1.0 });
        Ok(())
    }
}

#[cfg(test)]
mod tests;
