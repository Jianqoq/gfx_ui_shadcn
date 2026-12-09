//! Pending removal of a popup takes ownership of all native hosts in its logical subtree.
use gfx_ui::{build::BuildContext, elements::DynMutationTicket, ids::ElementId};
use std::{
    cell::RefCell,
    collections::HashSet,
    rc::{Rc, Weak},
};

#[derive(Default)]
pub(crate) struct PopupRetirements(RefCell<HashSet<ElementId>>);

impl PopupRetirements {
    pub fn contains_ancestor(&self, ctx: &BuildContext, owner: ElementId) -> bool {
        let pending = self.0.borrow();
        !pending.is_empty()
            && ctx.tree.node(owner).is_ok_and(|node| {
                node.ancestors()
                    .skip(1)
                    .any(|ancestor| pending.contains(&ancestor.id()))
            })
    }

    pub fn track(self: &Rc<Self>, surface: ElementId, ticket: &DynMutationTicket) {
        let inserted = self.0.borrow_mut().insert(surface);
        if inserted {
            let retirement = Retirement {
                surface,
                registry: Rc::downgrade(self),
            };
            ticket.on_complete(move |_| drop(retirement));
        }
    }
}

struct Retirement {
    surface: ElementId,
    registry: Weak<PopupRetirements>,
}

impl Drop for Retirement {
    fn drop(&mut self) {
        if let Some(registry) = self.registry.upgrade() {
            registry.0.borrow_mut().remove(&self.surface);
        }
    }
}
