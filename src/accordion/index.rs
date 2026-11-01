//! Leased Item membership, ordered by the connected native tree and cached by topology.
use crate::bindings::Bindings;
use gfx_ui::{ids::ElementId, layout::LayoutTree, var::StateCell};
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    rc::Rc,
};
#[derive(Clone)]
struct Member {
    token: u64,
    index: StateCell<isize>,
}
struct Inner {
    alive: Cell<bool>,
    serial: Cell<u64>,
    version: Cell<u64>,
    members: RefCell<HashMap<ElementId, Member>>,
    prepared: Cell<Option<(ElementId, u64, u64)>>,
}
#[derive(Clone)]
pub(super) struct Indices(Rc<Inner>);
impl Default for Indices {
    fn default() -> Self {
        Self(Rc::new(Inner {
            alive: Cell::new(true),
            serial: Cell::new(0),
            version: Cell::new(0),
            members: RefCell::default(),
            prepared: Cell::new(None),
        }))
    }
}
impl Indices {
    pub fn register(&self, id: ElementId, index: &StateCell<isize>, scope: &Bindings) {
        let token = self.0.serial.get().wrapping_add(1);
        self.0.serial.set(token);
        self.0.members.borrow_mut().insert(
            id,
            Member {
                token,
                index: index.clone(),
            },
        );
        self.0.version.set(self.0.version.get().wrapping_add(1));
        let weak = Rc::downgrade(&self.0);
        scope.on_retire(move || {
            if let Some(inner) = weak.upgrade() {
                let previous = {
                    let mut members = inner.members.borrow_mut();
                    if members.get(&id).is_some_and(|member| member.token == token) {
                        members.remove(&id)
                    } else {
                        None
                    }
                };
                if let Some(previous) = previous {
                    inner.version.set(inner.version.get().wrapping_add(1));
                    previous.index.set_if_changed(-1);
                }
            }
        });
    }
    pub fn refresh(&self, tree: &LayoutTree, anchor: ElementId) -> anyhow::Result<()> {
        if !self.0.alive.get() {
            return Ok(());
        }
        let document = tree
            .node(anchor)?
            .ancestors()
            .last()
            .map_or(anchor, |node| node.id());
        let version = (document, tree.structure_generation(), self.0.version.get());
        if self.0.prepared.get() == Some(version) {
            return Ok(());
        }
        let members = self.0.members.borrow().clone();
        let mut branches = HashSet::new();
        for id in members.keys().copied().filter(|id| tree.has_node(*id)) {
            let path = std::iter::once(id)
                .chain(tree.node(id)?.ancestors().map(|node| node.id()))
                .collect::<Vec<_>>();
            if path.last() == Some(&document) {
                branches.extend(path);
            }
        }
        // Only paths to registered Items are traversed. Bodies and unrelated component subtrees
        // are pruned; disabled/hidden Items still participate, and ordinary siblings never count.
        let mut stack = vec![document];
        let mut ordered = HashMap::with_capacity(members.len());
        while let Some(id) = stack.pop() {
            if members.contains_key(&id) {
                ordered.insert(id, ordered.len() as isize);
            }
            let first = stack.len();
            stack.extend(
                tree.node(id)?
                    .child_ids()
                    .filter(|id| branches.contains(id)),
            );
            stack[first..].reverse();
        }
        self.0.prepared.set(Some(version));
        for (id, member) in members {
            // Publications can reenter or retire membership. Never revive a replacement's index
            // from an older sort, and never call application observers under the map borrow.
            let current = self.0.alive.get()
                && self
                    .0
                    .members
                    .borrow()
                    .get(&id)
                    .is_some_and(|m| m.token == member.token);
            if current {
                member
                    .index
                    .set_if_changed(ordered.get(&id).copied().unwrap_or(-1));
            }
        }
        Ok(())
    }
    pub fn retire(&self) {
        self.0.alive.set(false);
        let members = std::mem::take(&mut *self.0.members.borrow_mut());
        for member in members.into_values() {
            member.index.set_if_changed(-1);
        }
    }
}
