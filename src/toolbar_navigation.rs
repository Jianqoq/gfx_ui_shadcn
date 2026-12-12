//! A toolbar projects registered parts through committed authored order after dynamic mutation.
use crate::{bindings::Bindings, direction::Direction, separator::Orientation};
use gfx_ui::{
    build::{BuildContext, EventHandler, InteractionHandle, Widget},
    ids::ElementId,
    input::{ElementState, Key, ModifiersState, NamedKey},
    interaction::keyboard::input::KeyInput,
    layout::{LayoutTree, StyleExt},
    scene::event_ctx::EventCtx,
    var::StateCell,
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
};

#[derive(Clone)]
pub struct ToolbarState {
    pub orientation: StateCell<Orientation>,
    pub loop_focus: StateCell<bool>,
    pub disabled: StateCell<bool>,
}

impl Default for ToolbarState {
    fn default() -> Self {
        Self {
            orientation: StateCell::default(),
            loop_focus: StateCell::new(true),
            disabled: StateCell::default(),
        }
    }
}

#[derive(Default)]
struct Registry {
    scopes: RefCell<HashMap<ElementId, Weak<Composite>>>,
    groups: RefCell<HashMap<ElementId, Rc<Availability>>>,
    members: RefCell<HashMap<ElementId, Weak<Entry>>>,
    revision: Cell<u64>,
    prepared: Cell<Option<(u64, u64)>>,
}

impl Registry {
    fn invalidate(&self) {
        self.revision.set(self.revision.get().wrapping_add(1));
    }

    fn reconcile(&self, tree: &LayoutTree) -> anyhow::Result<bool> {
        let key = (tree.structure_generation(), self.revision.get());
        if self.prepared.get() == Some(key) {
            return Ok(false);
        }
        let scopes = self.scopes.borrow();
        let groups = self.groups.borrow();
        let members = self.members.borrow();
        let mut assignments = HashMap::new();
        let mut orders = Vec::with_capacity(scopes.len());
        for (&root, scope) in scopes.iter() {
            let Some(scope) = scope.upgrade().filter(|_| tree.has_node(root)) else {
                continue;
            };
            let mut order = Vec::new();
            // Toolbar.Root replaces composite order but does not reset a surviving outer
            // Toolbar.Group context. A nested group can override that inherited context.
            let inherited_group = tree
                .node(root)?
                .ancestors()
                .skip(1)
                .find_map(|node| groups.get(&node.id()).map(|group| (node, group)));
            let group_disabled = inherited_group.is_some_and(|(node, group)| {
                group.disabled.get()
                    || node
                        .ancestors()
                        .find_map(|ancestor| scopes.get(&ancestor.id()).and_then(Weak::upgrade))
                        .is_some_and(|parent| parent.availability.disabled.get())
            });
            let mut stack = vec![(root, group_disabled)];
            while let Some((id, group_disabled)) = stack.pop() {
                if id != root && scopes.contains_key(&id) {
                    continue;
                }
                let group_disabled = groups
                    .get(&id)
                    .map_or(group_disabled, |group| group.disabled.get());
                if let Some(entry) = members.get(&id).and_then(Weak::upgrade) {
                    assignments.insert(
                        id,
                        (
                            Rc::downgrade(&scope),
                            scope.availability.disabled.get() || group_disabled,
                        ),
                    );
                    order.push(Item(entry));
                }
                let start = stack.len();
                stack.extend(tree.node(id)?.child_ids().map(|id| (id, group_disabled)));
                stack[start..].reverse();
            }
            orders.push((scope, order));
        }
        let items: Vec<_> = members.values().filter_map(Weak::upgrade).collect();
        drop((scopes, groups, members));

        // Inheritance can deliver reactive callbacks. Publish without registry borrows.
        self.prepared.set(Some(key));
        let mut changed = false;
        for entry in items {
            let (scope, disabled) = assignments.remove(&entry.id).unwrap_or_default();
            changed |= Item(entry).assign(scope, disabled);
        }
        for (scope, order) in orders {
            scope.commit(order);
        }
        Ok(changed || self.revision.get() != key.1)
    }
}

fn registry(ctx: &mut BuildContext) -> Rc<Registry> {
    ctx.window_shared(Registry::default)
        .upgrade()
        .expect("the layout scene owns the toolbar registry")
}

struct Availability {
    disabled: Cell<bool>,
    registry: Weak<Registry>,
    redraw: Weak<Cell<bool>>,
}

impl Availability {
    fn bind(self: &Rc<Self>, disabled: &StateCell<bool>, bindings: &Bindings) {
        let value = Rc::downgrade(self);
        bindings.watch(disabled, move |disabled| {
            let Some(value) = value.upgrade() else { return };
            if value.disabled.replace(disabled) != disabled {
                if let Some(registry) = value.registry.upgrade() {
                    registry.invalidate();
                }
                if let Some(redraw) = value.redraw.upgrade() {
                    redraw.set(true);
                }
            }
        });
    }
}

pub(super) struct Group(Rc<Availability>);

impl Group {
    pub(super) fn new(ctx: &mut BuildContext, owner: &impl Widget) -> gfx_ui::errors::Result<Self> {
        ctx.validate_widget_owner(owner)?;
        let registry = registry(ctx);
        let id = owner.id();
        let weak = Rc::downgrade(&registry);
        ctx.on_unmount(id, move |_| {
            if let Some(registry) = weak.upgrade() {
                registry.groups.borrow_mut().remove(&id);
                registry.invalidate();
            }
            Ok(())
        })?;
        let value = Rc::new(Availability {
            disabled: Cell::default(),
            registry: Rc::downgrade(&registry),
            redraw: Rc::downgrade(&owner.get_base().get_redraw_signal()),
        });
        registry.groups.borrow_mut().insert(id, value.clone());
        registry.invalidate();
        Ok(Self(value))
    }

    pub(super) fn bind(&self, disabled: &StateCell<bool>, bindings: &Bindings) {
        self.0.bind(disabled, bindings);
    }
}

pub(super) struct Scope(Rc<Composite>);

impl Scope {
    pub(super) fn new(
        ctx: &mut BuildContext,
        owner: &impl Widget,
        direction: StateCell<Direction>,
    ) -> gfx_ui::errors::Result<Self> {
        ctx.validate_widget_owner(owner)?;
        let id = owner.id();
        let registry = registry(ctx);
        let scope = Rc::new(Composite {
            availability: Rc::new(Availability {
                disabled: Cell::default(),
                registry: Rc::downgrade(&registry),
                redraw: Rc::downgrade(&owner.get_base().get_redraw_signal()),
            }),
            direction,
            state: RefCell::default(),
            order: RefCell::default(),
            highlight: Cell::default(),
        });
        let weak = Rc::downgrade(&registry);
        ctx.on_layout_inputs_prepared(id, move |ctx| {
            weak.upgrade()
                .map_or(Ok(false), |registry| registry.reconcile(ctx.tree))
        })?;
        let weak = Rc::downgrade(&registry);
        let owned = Rc::downgrade(&scope);
        ctx.on_unmount(id, move |_| {
            if let Some(registry) = weak.upgrade() {
                registry.scopes.borrow_mut().remove(&id);
                registry.invalidate();
            }
            if let Some(scope) = owned.upgrade() {
                let retired = scope.order.take();
                for item in retired {
                    if Weak::ptr_eq(&item.0.scope.borrow(), &owned) {
                        item.assign(Weak::new(), false);
                    }
                }
            }
            Ok(())
        })?;
        registry
            .scopes
            .borrow_mut()
            .insert(id, Rc::downgrade(&scope));
        registry.invalidate();
        Ok(Self(scope))
    }

    pub(super) fn configure(&self, state: &ToolbarState, bindings: &Bindings) {
        self.0.state.replace(state.clone());
        self.0.availability.bind(&state.disabled, bindings);
    }
}

struct Composite {
    availability: Rc<Availability>,
    direction: StateCell<Direction>,
    state: RefCell<ToolbarState>,
    order: RefCell<Vec<Item>>,
    // Match Base Composite's retained position when members are reordered or become unavailable.
    highlight: Cell<Option<usize>>,
}

impl Composite {
    fn commit(&self, order: Vec<Item>) {
        if self.highlight.get().is_none() && !order.is_empty() {
            self.highlight
                .set(Some(order.iter().position(Item::is_available).unwrap_or(0)));
        }
        for (index, item) in order.iter().enumerate() {
            item.0
                .handle
                .set_tab_stop(self.highlight.get() == Some(index));
        }
        self.order.replace(order);
    }

    fn focus(&self, id: ElementId) {
        let order = self.order.borrow();
        let Some(index) = order.iter().position(|item| item.0.id == id) else {
            return;
        };
        if let Some(previous) = self
            .highlight
            .replace(Some(index))
            .filter(|&old| old != index)
            && let Some(item) = order.get(previous)
        {
            item.0.handle.set_tab_stop(false);
        }
        order[index].0.handle.set_tab_stop(true);
    }

    fn target(&self, current: ElementId, key: NamedKey) -> Option<ElementId> {
        let state = self.state.borrow();
        let next = match (state.orientation.get_val(), key) {
            (Orientation::Horizontal, NamedKey::ArrowRight) => {
                self.direction.get_val() != Direction::Rtl
            }
            (Orientation::Horizontal, NamedKey::ArrowLeft) => {
                self.direction.get_val() == Direction::Rtl
            }
            (Orientation::Vertical, NamedKey::ArrowDown) => true,
            (Orientation::Vertical, NamedKey::ArrowUp) => false,
            _ => return None,
        };
        let order = self.order.borrow();
        let index = order.iter().position(|item| item.0.id == current)?;
        let (before, from_current) = order.split_at(index);
        let after = &from_current[1..];
        let loop_focus = state.loop_focus.get_val();
        let target = if next {
            after.iter().find(|item| item.is_available()).or_else(|| {
                loop_focus
                    .then(|| before.iter().find(|item| item.is_available()))
                    .flatten()
            })
        } else {
            before
                .iter()
                .rev()
                .find(|item| item.is_available())
                .or_else(|| {
                    loop_focus
                        .then(|| after.iter().rev().find(|item| item.is_available()))
                        .flatten()
                })
        }?;
        Some(target.0.id)
    }
}

struct Entry {
    id: ElementId,
    handle: InteractionHandle,
    visible: Box<dyn Fn() -> bool>,
    active: Cell<bool>,
    local_tab_stop: Cell<bool>,
    scope: RefCell<Weak<Composite>>,
    inherited_disabled: StateCell<bool>,
}

#[derive(Clone)]
pub(crate) struct Item(Rc<Entry>);

impl Item {
    pub(crate) fn new(
        ctx: &mut BuildContext,
        owner: &impl StyleExt,
    ) -> gfx_ui::errors::Result<Self> {
        ctx.validate_widget_owner(owner)?;
        let registry = registry(ctx);
        let id = owner.id();
        let handle = owner.interaction_handle();
        let local_tab_stop = Cell::new(handle.is_tab_stop());
        let entry = Rc::new(Entry {
            id,
            handle,
            visible: {
                let visible = owner.get_visible();
                Box::new(move || visible.is_visible())
            },
            active: Cell::new(true),
            local_tab_stop,
            scope: RefCell::default(),
            inherited_disabled: StateCell::default(),
        });
        let registered = Rc::downgrade(&entry);
        let window = Rc::downgrade(&registry);
        ctx.on_unmount(id, move |_| {
            if let Some(entry) = registered.upgrade() {
                entry.active.set(false);
            }
            if let Some(registry) = window.upgrade() {
                registry.members.borrow_mut().remove(&id);
                registry.invalidate();
            }
            Ok(())
        })?;
        registry
            .members
            .borrow_mut()
            .insert(id, Rc::downgrade(&entry));
        registry.invalidate();
        Ok(Self(entry))
    }

    pub(crate) fn install_focus(&self, ctx: &mut impl EventHandler, widget: &mut impl Widget) {
        let item = self.clone();
        widget.on_focused(ctx, move |_| {
            if let Some(scope) = item.0.scope.borrow().upgrade() {
                scope.focus(item.0.id);
            }
            Ok(())
        });
    }

    fn assign(&self, scope: Weak<Composite>, disabled: bool) -> bool {
        let owned = scope.strong_count() != 0;
        self.0.scope.replace(scope);
        if !owned {
            self.0.handle.set_tab_stop(self.0.local_tab_stop.get());
        }
        let changed = self.0.inherited_disabled.get_val() != disabled;
        self.0.inherited_disabled.set_if_changed(disabled);
        changed
    }

    pub(crate) fn disabled(&self) -> StateCell<bool> {
        self.0.inherited_disabled.clone()
    }

    pub(crate) fn has_toolbar(&self) -> bool {
        self.0.scope.borrow().strong_count() != 0
    }

    pub(crate) fn set_local_tab_stop(&self, enabled: bool) {
        self.0.local_tab_stop.set(enabled);
        if !self.has_toolbar() {
            self.0.handle.set_tab_stop(enabled);
        }
    }

    pub(crate) fn is_visible(&self) -> bool {
        (self.0.visible)()
    }

    fn is_available(&self) -> bool {
        self.0.active.get()
            && self.0.handle.is_enabled()
            && self.0.handle.focus_policy() != gfx_ui::interaction::FocusPolicy::ProgrammaticOnly
            && self.is_visible()
    }

    pub(crate) fn target(
        &self,
        event: &EventCtx<KeyInput>,
        modifiers: ModifiersState,
    ) -> Option<ElementId> {
        let Key::Named(key) = event.event.logical_key else {
            return None;
        };
        if event.event.state != ElementState::Pressed || !modifiers.is_empty() {
            return None;
        }
        self.0.scope.borrow().upgrade()?.target(self.0.id, key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gfx_ui::{elements::Rect, testing::with_build_context};

    #[test]
    fn committed_author_order_and_scope_reparenting_preserve_each_composite_tab_entry() {
        with_build_context(|ctx| {
            let root = Rect::build(ctx).unwrap();
            let nested = Rect::build(ctx).unwrap();
            let group = Rect::build(ctx).unwrap();
            let sibling = Rect::build(ctx).unwrap();
            let controls: [_; 4] = std::array::from_fn(|_| Rect::build(ctx).unwrap());
            let [a, b, c, d] = controls.each_ref().map(|item| item.id());
            let [ia, ib, ic, id] = controls
                .each_ref()
                .map(|owner| Item::new(ctx, owner.as_ref()).unwrap());
            let outer = Scope::new(ctx, root.as_ref(), StateCell::default()).unwrap();
            let inner = Scope::new(ctx, nested.as_ref(), StateCell::default()).unwrap();
            let group_scope = Group::new(ctx, group.as_ref()).unwrap();
            let scope_bindings = Bindings::default();
            let group_disabled = StateCell::new(true);
            group_scope.bind(&group_disabled, &scope_bindings);
            let shared = registry(ctx);

            ctx.tree
                .set_children(root.id(), &[a, group.id(), c])
                .unwrap();
            ctx.tree
                .set_children(group.id(), &[nested.id(), b])
                .unwrap();
            ctx.tree.set_children(nested.id(), &[d]).unwrap();
            shared.reconcile(ctx.tree).unwrap();

            let ids = |scope: &Scope| {
                scope
                    .0
                    .order
                    .borrow()
                    .iter()
                    .map(|item| item.0.id)
                    .collect::<Vec<_>>()
            };
            assert_eq!(ids(&outer), [a, b, c]);
            assert_eq!(ids(&inner), [d]);
            assert!(!ia.disabled().get_val() && !ic.disabled().get_val());
            assert!(ib.disabled().get_val() && id.disabled().get_val());
            group_disabled.set(false);
            shared.reconcile(ctx.tree).unwrap();
            assert!(!ib.disabled().get_val() && !id.disabled().get_val());

            outer.0.focus(b);
            assert!(ib.0.handle.is_tab_stop() && !ia.0.handle.is_tab_stop());
            ib.set_local_tab_stop(false);
            // Reparent the live member and leave a retained sibling in its original slot.
            ctx.tree.set_children(sibling.id(), &[b]).unwrap();
            ctx.tree
                .set_children(root.id(), &[a, c, group.id()])
                .unwrap();
            shared.reconcile(ctx.tree).unwrap();
            assert_eq!(ids(&outer), [a, c]);
            assert_eq!(ids(&inner), [d]);
            assert!(ic.0.handle.is_tab_stop() && !ia.0.handle.is_tab_stop());
            assert!(!ib.has_toolbar());
            assert!(
                !ib.0.handle.is_tab_stop(),
                "reparenting must restore the component's local policy"
            );
            assert!(id.0.handle.is_tab_stop());
        });
    }

    #[test]
    fn unowned_buttons_and_key_availability_do_not_enter_another_scopes_navigation() {
        with_build_context(|ctx| {
            let root = Rect::build(ctx).unwrap();
            let first = Rect::build(ctx).unwrap();
            let ignored = Rect::build(ctx).unwrap();
            let unavailable = Rect::build(ctx).unwrap();
            let last = Rect::build(ctx).unwrap();
            let _items = [first.as_ref(), unavailable.as_ref(), last.as_ref()]
                .map(|widget| Item::new(ctx, widget).unwrap());
            unavailable.interaction_handle().set_enabled(false);
            let direction = StateCell::new(Direction::Rtl);
            let scope = Scope::new(ctx, root.as_ref(), direction).unwrap();
            ctx.tree
                .set_children(
                    root.id(),
                    &[first.id(), ignored.id(), unavailable.id(), last.id()],
                )
                .unwrap();
            registry(ctx).reconcile(ctx.tree).unwrap();

            assert_eq!(
                scope.0.target(first.id(), NamedKey::ArrowLeft),
                Some(last.id())
            );
            assert_eq!(
                scope.0.target(last.id(), NamedKey::ArrowLeft),
                Some(first.id())
            );
            assert_eq!(scope.0.target(first.id(), NamedKey::ArrowDown), None);
            assert_eq!(scope.0.target(first.id(), NamedKey::Home), None);
            assert_eq!(scope.0.target(ignored.id(), NamedKey::ArrowLeft), None);
        });
    }
}
