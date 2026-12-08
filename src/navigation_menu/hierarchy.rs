//! Logical ownership is shared across typed roots and their portaled panels.
use super::{NavigationMenuChangeEvent, Orientation, keyboard_scope::KeyboardScope};
use gfx_ui::{build::BuildContext, ids::ElementId, var::StateCell};
use std::{
    cell::RefCell,
    collections::HashMap,
    rc::{Rc, Weak},
};

pub(super) trait Root {
    fn orientation(&self) -> Orientation;
    fn close_link(
        &self,
        ctx: &BuildContext,
        focused: Option<ElementId>,
        change: &mut NavigationMenuChangeEvent,
    ) -> anyhow::Result<bool>;
}

#[derive(Default)]
pub(super) struct Hierarchy {
    roots: RefCell<HashMap<ElementId, Weak<dyn Root>>>,
    groups: RefCell<HashMap<ElementId, Weak<KeyboardScope>>>,
    actions: RefCell<HashMap<ElementId, Weak<StateCell<bool>>>>,
}

impl Hierarchy {
    pub fn register_root(
        &self,
        ctx: &mut BuildContext,
        id: ElementId,
        root: Rc<dyn Root>,
    ) -> gfx_ui::errors::Result<()> {
        let hierarchy = ctx.window_shared(Self::default);
        ctx.on_unmount(id, move |_| {
            if let Some(hierarchy) = hierarchy.upgrade() {
                hierarchy.roots.borrow_mut().remove(&id);
            }
            Ok(())
        })?;
        self.roots.borrow_mut().insert(id, Rc::downgrade(&root));
        Ok(())
    }

    pub fn register_group(
        &self,
        ctx: &mut BuildContext,
        id: ElementId,
        group: &Rc<KeyboardScope>,
    ) -> gfx_ui::errors::Result<()> {
        let hierarchy = ctx.window_shared(Self::default);
        ctx.on_unmount(id, move |_| {
            if let Some(hierarchy) = hierarchy.upgrade() {
                hierarchy.groups.borrow_mut().remove(&id);
            }
            Ok(())
        })?;
        self.groups.borrow_mut().insert(id, Rc::downgrade(group));
        Ok(())
    }

    pub fn register_action(&self, id: ElementId, action: &Rc<StateCell<bool>>) {
        self.actions.borrow_mut().insert(id, Rc::downgrade(action));
    }

    pub fn retire_action(&self, id: ElementId, action: &Weak<StateCell<bool>>) {
        let mut actions = self.actions.borrow_mut();
        if actions
            .get(&id)
            .is_some_and(|current| current.ptr_eq(action))
        {
            actions.remove(&id);
        }
    }

    pub fn parent(&self, ctx: &BuildContext, id: ElementId) -> Option<Rc<dyn Root>> {
        let roots = self.roots.borrow();
        ctx.tree
            .node(id)
            .ok()?
            .ancestors()
            .skip(1)
            .find_map(|node| roots.get(&node.id())?.upgrade())
    }

    pub fn panel(&self, id: ElementId) -> Option<Rc<KeyboardScope>> {
        self.groups.borrow().get(&id)?.upgrade()
    }

    pub fn retiring_ancestor(&self, ctx: &BuildContext, id: ElementId) -> bool {
        let groups = self.groups.borrow();
        ctx.tree.node(id).is_ok_and(|node| {
            node.ancestors().skip(1).any(|ancestor| {
                groups
                    .get(&ancestor.id())
                    .and_then(Weak::upgrade)
                    .is_some_and(|group| group.retiring.get())
            })
        })
    }

    fn list_orientation(&self, ctx: &BuildContext, id: ElementId) -> Option<Orientation> {
        let roots = self.roots.borrow();
        let mut menus = ctx
            .tree
            .node(id)
            .ok()?
            .ancestors()
            .filter_map(|node| roots.get(&node.id())?.upgrade());
        let root = menus.next()?;
        // Base UI's nested List has no independent composite. Its items are part of the
        // nearest enclosing Content (or the outer List for an inline nested root).
        menus.next().is_none().then(|| root.orientation())
    }

    pub fn keyboard_group(
        &self,
        ctx: &BuildContext,
        id: ElementId,
    ) -> Option<(ElementId, crate::direction::Direction, Option<Orientation>)> {
        let groups = self.groups.borrow();
        ctx.tree.node(id).ok()?.ancestors().find_map(|node| {
            let id = node.id();
            let group = groups.get(&id)?.upgrade()?;
            let orientation = if group.is_content {
                None
            } else {
                Some(self.list_orientation(ctx, id)?)
            };
            Some((id, group.direction.source().get_val(), orientation))
        })
    }

    pub fn ordered_actions(
        &self,
        ctx: &BuildContext,
        owner: ElementId,
        from: Option<ElementId>,
    ) -> anyhow::Result<Vec<ElementId>> {
        // Only key navigation and focus entry need order. Walk just the affected composite,
        // pruning independent composites and hidden branches before collecting registered actions.
        let groups = self.groups.borrow();
        let actions = self.actions.borrow();
        let mut order = Vec::new();
        let mut pending = vec![owner];
        while let Some(id) = pending.pop() {
            let node = ctx.tree.node(id)?;
            if !node.is_visible()
                || (id != owner
                    && groups
                        .get(&id)
                        .and_then(Weak::upgrade)
                        .is_some_and(|group| {
                            group.is_content || self.list_orientation(ctx, id).is_some()
                        }))
            {
                continue;
            }
            if actions
                .get(&id)
                .and_then(Weak::upgrade)
                .is_some_and(|disabled| Some(id) == from || !disabled.get_val())
            {
                order.push(id);
            }
            let start = pending.len();
            pending.extend(node.child_ids());
            pending[start..].reverse();
        }
        Ok(order)
    }
}
